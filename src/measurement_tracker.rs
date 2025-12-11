use crate::{config::write_config_file, sensor::SpeedAndDistanceEvent};
use btleplug::api::ValueNotification;
use std::collections::HashMap;
use tokio::sync::Mutex;

const FALLBACK_CIRCUMFERENCE: f64 = 2.1;

#[derive(Default)]
pub struct LastEvent {
    cumulative_wheel_revolutions: u32,
    last_wheel_event_time: u16,
}

#[derive(Default)]
pub struct SensorMeasurement {
    pub last_event: LastEvent,
    pub speed: f64,
    pub circumference: f64,
    pub cumulative_distance: f64,
    pub is_first_event: bool,
}

pub struct MeasurementTracker {
    measurements: Mutex<HashMap<String, SensorMeasurement>>,
}

impl MeasurementTracker {
    pub fn new() -> Self {
        Self {
            measurements: Mutex::new(HashMap::new()),
        }
    }

    pub async fn store(&self, address: &str) {
        let mut measurements = self.measurements.lock().await;
        measurements.insert(
            address.to_string(),
            SensorMeasurement {
                last_event: LastEvent::default(),
                speed: 0.0,
                circumference: FALLBACK_CIRCUMFERENCE,
                cumulative_distance: 0.0,
                is_first_event: true,
            },
        );
    }

    pub async fn update_circumference(&self, address: &str, circumference: f64) {
        let mut measurements = self.measurements.lock().await;
        if let Some(data) = measurements.get_mut(address) {
            data.circumference = circumference;
        }
        let _ = write_config_file(address, circumference).await;
    }

    pub async fn update(&self, address: &str, latest_measurement: SensorMeasurement) {
        let mut measurements = self.measurements.lock().await;
        measurements.insert(address.to_string(), latest_measurement);
    }

    pub async fn calculate_speed_and_update(
        &self,
        address: &str,
        data: &ValueNotification,
    ) -> Option<f64> {
        let map = self.measurements.lock().await;
        let last_measurement = map.get(address)?;
        let circumference = last_measurement.circumference;
        let last_distance = last_measurement.cumulative_distance;
        let is_first_event = last_measurement.is_first_event;
        let last_event = LastEvent {
            cumulative_wheel_revolutions: last_measurement.last_event.cumulative_wheel_revolutions,
            last_wheel_event_time: last_measurement.last_event.last_wheel_event_time,
        };

        drop(map);

        // If it's the first event, we need to update the measurement
        if is_first_event {
            self.update(
                address,
                SensorMeasurement {
                    last_event: LastEvent {
                        cumulative_wheel_revolutions: last_event.cumulative_wheel_revolutions,
                        last_wheel_event_time: last_event.last_wheel_event_time,
                    },
                    speed: 0.0,
                    circumference,
                    cumulative_distance: 0.0,
                    is_first_event: false,
                },
            )
            .await;
            return Some(0.0);
        }

        let wheel_speed_mode = data.value[0] == 1;
        if !wheel_speed_mode {
            log::error!("Wrong mode");
            return None;
        }

        let is_seven_bytes = data.value.len() == 7;
        if !is_seven_bytes {
            log::error!("Invalid data length");
            return None;
        }

        let cumulative_wheel_revolutions = u32::from_le_bytes(data.value[1..5].try_into().unwrap());
        let last_wheel_event_time = u16::from_le_bytes(data.value[5..7].try_into().unwrap());

        let revoultion_delta =
            cumulative_wheel_revolutions - last_event.cumulative_wheel_revolutions;

        let mut time_delta = last_wheel_event_time as i32 - last_event.last_wheel_event_time as i32;
        if time_delta < 0 {
            time_delta += 65536;
        }

        let distance_meters = revoultion_delta as f64 * circumference;
        let cumulative_distance = last_distance + distance_meters;

        let time_delta = time_delta as f64 / 1024.0;

        if time_delta == 0.0 {
            self.update(
                address,
                SensorMeasurement {
                    last_event: LastEvent {
                        cumulative_wheel_revolutions,
                        last_wheel_event_time,
                    },
                    speed: 0.0,
                    circumference,
                    cumulative_distance,
                    is_first_event: false,
                },
            )
            .await;
            return Some(0.0);
        }

        let distance_meters = revoultion_delta as f64 * circumference;
        let speed_mps = distance_meters / time_delta;
        let speed_kmh = speed_mps * 3.6;

        self.update(
            address,
            SensorMeasurement {
                last_event: LastEvent {
                    cumulative_wheel_revolutions,
                    last_wheel_event_time,
                },
                speed: speed_kmh,
                circumference,
                cumulative_distance,
                is_first_event: false,
            },
        )
        .await;

        Some(speed_kmh)
    }

    pub async fn clear_sensor_measurement(&self, address: &str) {
        let mut measurements = self.measurements.lock().await;
        if let Some(measurement) = measurements.get(address) {
            let circumference = measurement.circumference;
            log::info!("Clearing measurement for {:?}", address);
            measurements.insert(
                address.to_string(),
                SensorMeasurement {
                    last_event: LastEvent::default(),
                    speed: 0.0,
                    circumference,
                    cumulative_distance: 0.0,
                    is_first_event: true,
                },
            );
            log::info!("Measurement cleared for {:?}", address);
        } else {
            log::error!("Measurement not found for {:?}", address);
        }
    }

    pub async fn get_speeds_and_distances(&self) -> Vec<SpeedAndDistanceEvent> {
        let measurements = self.measurements.lock().await;
        measurements
            .iter()
            .map(|(a, m)| SpeedAndDistanceEvent {
                address: a.clone(),
                speed: m.speed,
                distance: m.cumulative_distance,
            })
            .collect()
    }

    pub async fn clear_all(&self) {
        let mut measurements = self.measurements.lock().await;
        measurements.clear()
    }
}

pub static MEASUREMENT_TRACKER: once_cell::sync::Lazy<MeasurementTracker> =
    once_cell::sync::Lazy::new(|| MeasurementTracker::new());
