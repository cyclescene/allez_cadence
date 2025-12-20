use crate::{
    config::set_circumference,
    grpc::{MEASUREMENT_UPDATED, RACE_STARTED, RACE_WINNER},
    sensor::SpeedAndDistanceEvent,
};
use btleplug::api::ValueNotification;
use core::f64;
use std::collections::HashMap;
use tokio::sync::Mutex;

const FALLBACK_CIRCUMFERENCE: f64 = 2.1;

#[derive(Default, Clone)]
pub struct LastEvent {
    cumulative_wheel_revolutions: u32,
    last_wheel_event_time: u16,
}

#[derive(Default, Clone)]
pub struct SensorMeasurement {
    pub last_event: LastEvent,
    pub speed: f64,
    pub circumference: f64,
    pub cumulative_distance: f64,
    pub progess: f64,
}

pub struct MeasurementTracker {
    measurements: Mutex<HashMap<String, SensorMeasurement>>,
    target_distance: Mutex<f64>,
}

impl MeasurementTracker {
    pub fn new() -> Self {
        Self {
            measurements: Mutex::new(HashMap::new()),
            target_distance: Mutex::new(0.0),
        }
    }

    pub async fn store(&self, id: &str) {
        let mut measurements = self.measurements.lock().await;
        measurements.insert(
            id.to_string(),
            SensorMeasurement {
                last_event: LastEvent::default(),
                speed: 0.0,
                circumference: FALLBACK_CIRCUMFERENCE,
                cumulative_distance: 0.0,
                progess: 0.0,
            },
        );

        if let Err(e) = set_circumference(id, FALLBACK_CIRCUMFERENCE).await {
            log::error!("Failed to set circumference: {:?}", e);
        }
    }

    pub async fn set_target_distance(&self, distance: f64) {
        let mut target_distance = self.target_distance.lock().await;
        *target_distance = distance;
    }

    pub async fn update_circumference(&self, id: &str, circumference: f64) {
        let mut measurements = self.measurements.lock().await;
        if let Some(data) = measurements.get_mut(id) {
            data.circumference = circumference;
        }

        if let Err(e) = set_circumference(id, FALLBACK_CIRCUMFERENCE).await {
            log::error!("Failed to set circumference: {:?}", e);
        }
    }

    pub async fn update(
        &self,
        id: &str,
        latest_cumulative_wheel_revolutions: u32,
        latest_wheel_time_event: u16,
        latest_speed: f64,
        latest_distance: f64,
    ) {
        let mut measurements = self.measurements.lock().await;
        let target_distance = self.target_distance.lock().await;

        let circumference = measurements.get(id).unwrap().circumference;
        let progess = latest_distance / *target_distance;

        if progess >= 1.0 {
            let _ = RACE_WINNER.send(id.to_string());
        }

        if RACE_STARTED.load(std::sync::atomic::Ordering::SeqCst) {
            measurements.insert(
                id.to_string(),
                SensorMeasurement {
                    last_event: LastEvent {
                        cumulative_wheel_revolutions: latest_cumulative_wheel_revolutions,
                        last_wheel_event_time: latest_wheel_time_event,
                    },
                    speed: latest_speed,
                    circumference,
                    cumulative_distance: latest_distance,
                    progess,
                },
            );
        } else {
            measurements.insert(
                id.to_string(),
                SensorMeasurement {
                    last_event: LastEvent {
                        cumulative_wheel_revolutions: latest_cumulative_wheel_revolutions,
                        last_wheel_event_time: latest_wheel_time_event,
                    },
                    speed: latest_speed,
                    circumference,
                    cumulative_distance: latest_distance,
                    progess: 0.0,
                },
            );
        }
        let _ = MEASUREMENT_UPDATED.send(());
    }

    pub async fn calculate_speed_and_update(
        &self,
        id: &str,
        data: &ValueNotification,
    ) -> Option<f64> {
        let map = self.measurements.lock().await;
        let last_measurement = map.get(id)?;
        let circumference = last_measurement.circumference;
        let last_distance = last_measurement.cumulative_distance;
        let last_event = LastEvent {
            cumulative_wheel_revolutions: last_measurement.last_event.cumulative_wheel_revolutions,
            last_wheel_event_time: last_measurement.last_event.last_wheel_event_time,
        };

        // Check if this is the first event (baseline from initialization)
        let is_first_event = last_measurement.last_event.cumulative_wheel_revolutions == 0
            && last_measurement.last_event.last_wheel_event_time == 0
            && last_distance == 0.0;

        drop(map);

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

        // On first event, just establish the baseline and return
        if is_first_event {
            self.update(
                id,
                cumulative_wheel_revolutions,
                last_wheel_event_time,
                0.0,
                0.0,
            )
            .await;
            return Some(0.0);
        }

        let mut time_delta = last_wheel_event_time as i32 - last_event.last_wheel_event_time as i32;
        if time_delta < 0 {
            time_delta += 65536;
        }

        let revoultion_delta = cumulative_wheel_revolutions as i64 - last_event.cumulative_wheel_revolutions as i64;
        if revoultion_delta < 0 {
            // Counter went backwards, skip this event
            return None;
        }
        let revoultion_delta = revoultion_delta as u32;

        let distance_meters = revoultion_delta as f64 * circumference;
        let cumulative_distance = last_distance + distance_meters;

        let time_delta = time_delta as f64 / 1024.0;

        let speed_kmh = if time_delta > 0.0 {
            let speed_mps = distance_meters / time_delta;
            speed_mps * 3.6
        } else {
            0.0
        };

        self.update(
            id,
            cumulative_wheel_revolutions,
            last_wheel_event_time,
            speed_kmh,
            cumulative_distance,
        )
        .await;

        Some(speed_kmh)
    }

    pub async fn reset_all_distances(&self) {
        let mut measurements = self.measurements.lock().await;
        for (_, measurement) in measurements.iter_mut() {
            measurement.cumulative_distance = 0.0;
        }
    }

    pub async fn get_speeds_and_distances(&self) -> Vec<SpeedAndDistanceEvent> {
        let measurements = self.measurements.lock().await;
        measurements
            .iter()
            .map(|(a, m)| SpeedAndDistanceEvent {
                id: a.clone(),
                speed: m.speed,
                distance: m.cumulative_distance,
                progess: Some(m.progess),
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
