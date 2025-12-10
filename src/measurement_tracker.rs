use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::api::ValueNotification;

#[derive(Clone, Debug)]
pub struct MeasurementData {
    pub address: String,
    pub circumference: f64,
    pub last_rotation_count: u32,
    pub speeds: Vec<f64>,
}

impl MeasurementData {
    pub fn new(address: String) -> Self {
        Self {
            address,
            circumference: 2.1,  // Default circumference in meters
            last_rotation_count: 0,
            speeds: Vec::new(),
        }
    }
}

pub struct MeasurementTracker {
    measurements: Arc<RwLock<HashMap<String, MeasurementData>>>,
}

impl MeasurementTracker {
    pub fn new() -> Self {
        Self {
            measurements: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn store(&self, address: &str) {
        let mut measurements = self.measurements.write().await;
        measurements.insert(address.to_string(), MeasurementData::new(address.to_string()));
    }

    pub async fn update_circumference(&self, address: &str, circumference: f64) {
        let mut measurements = self.measurements.write().await;
        if let Some(data) = measurements.get_mut(address) {
            data.circumference = circumference;
        }
    }

    pub async fn calculate_speed_and_update(
        &self,
        address: &str,
        data: &ValueNotification,
    ) -> Option<f64> {
        let mut measurements = self.measurements.write().await;

        if let Some(measurement) = measurements.get_mut(address) {
            // Parse rotation count from notification data
            if data.value.len() >= 2 {
                let rotation_count = u16::from_le_bytes([data.value[0], data.value[1]]) as u32;

                if measurement.last_rotation_count > 0 {
                    let rotation_diff = rotation_count.saturating_sub(measurement.last_rotation_count);

                    if rotation_diff > 0 {
                        let distance = (rotation_diff as f64) * measurement.circumference;
                        // Assuming notifications come roughly every second
                        let speed_mps = distance;  // meters per second
                        let speed_kmh = speed_mps * 3.6;  // Convert to km/h

                        measurement.speeds.push(speed_kmh);
                        // Keep only last 10 speeds for averaging
                        if measurement.speeds.len() > 10 {
                            measurement.speeds.remove(0);
                        }

                        measurement.last_rotation_count = rotation_count;
                        return Some(speed_kmh);
                    }
                } else {
                    measurement.last_rotation_count = rotation_count;
                }
            }
        }

        None
    }

    pub async fn get_speeds(&self) -> Vec<f64> {
        let measurements = self.measurements.read().await;
        let mut all_speeds = Vec::new();

        for measurement in measurements.values() {
            if let Some(&last_speed) = measurement.speeds.last() {
                all_speeds.push(last_speed);
            }
        }

        all_speeds
    }

    pub async fn clear_all(&self) {
        let mut measurements = self.measurements.write().await;
        measurements.clear();
    }
}

impl Default for MeasurementTracker {
    fn default() -> Self {
        Self::new()
    }
}

pub static MEASUREMENT_TRACKER: once_cell::sync::Lazy<MeasurementTracker> =
    once_cell::sync::Lazy::new(|| MeasurementTracker::new());
