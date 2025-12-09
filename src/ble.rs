use btleplug::api::BDAddr;
use std::time::Duration;
use tokio::time;

use btleplug::api::{Central, Manager as _, Peripheral, ScanFilter, bleuuid::uuid_from_u16};
use btleplug::platform::Manager;
use uuid::Uuid;

use crate::peripheral_manger::PERIPHERAL_MANAGER;
use crate::sensor::DiscoveredSensor;

const CADENCE_SERVICE_UUID: Uuid = uuid_from_u16(0x1816);

// scan_for_sensors scans for sensors and returns a vector of DiscoveredSensors.
// it uses the btleplug library to scan for sensors and filters out any peripherals that don't have the CADENCE_SERVICE_UUID.
// it then creates a DiscoveredSensor for each peripheral and adds it to the discovered_sensors vector.
// it returns the discovered_sensors vector.
pub async fn scan_for_sensors() -> anyhow::Result<Vec<DiscoveredSensor>> {
    log::info!("Scanning for sensors...");
    let mut discovered_sensors: Vec<DiscoveredSensor> = Vec::new();

    let manager = Manager::new().await?;
    let adapter_list = manager.adapters().await?;
    if adapter_list.is_empty() {
        eprintln!("No Bluetooth adapters found");
    }
    // Filter for cadence peripherals
    for adapter in adapter_list.iter() {
        log::info!("Starting scan on {}...", adapter.adapter_info().await?);
        adapter
            .start_scan(ScanFilter {
                services: Some(vec![CADENCE_SERVICE_UUID]).unwrap(),
            })
            .await
            .expect("Can't scan BLE adapter for connected devices...");
        time::sleep(Duration::from_secs(3)).await;
        adapter.stop_scan().await?;
        time::sleep(Duration::from_secs(3)).await;
        let peripherals = adapter.peripherals().await?;
        if peripherals.is_empty() {
            log::error!("->>> BLE peripheral devices were not found, sorry. Exiting...");
        } else {
            for peripheral in peripherals {
                // Make sue we can access the peripheral properties
                let properties = peripheral.properties().await?.unwrap();
                let address = properties.address;
                let name = properties.local_name.unwrap();
                let services = properties.services;

                // Make sure the peripheral has the CADENCE_SERVICE_UUID
                // If not, skip it
                if !services.contains(&CADENCE_SERVICE_UUID) {
                    continue;
                }

                log::info!("Peripheral {:?} - {:?} added", name, address);

                discovered_sensors.push(DiscoveredSensor {
                    address: address.to_string(),
                    name: name,
                });
            }
        }
    }
    log::info!("Scan complete");

    Ok(discovered_sensors)
}

// utility function to get a peripheral by its address and avoid all the boilerplate code.
pub async fn get_peripheral_by_address(
    address: &str,
) -> anyhow::Result<btleplug::platform::Peripheral> {
    let manager = Manager::new().await?;
    let adapter_list = manager.adapters().await?;

    for adapter in adapter_list.iter() {
        let sensor_address = BDAddr::from_str_delim(address).unwrap();
        log::info!("Connecting to {:?}", sensor_address);
        let peripherals = adapter.peripherals().await?;
        for peripheral in peripherals {
            let address = peripheral.properties().await?.unwrap().address;
            if address.eq(&sensor_address) {
                return Ok(peripheral);
            }
        }
    }

    Err(anyhow::anyhow!("Peripheral not found"))
}

// connect_to_sensor connects to a sensor and returns a Peripheral.
pub async fn connect_to_sensor(
    sensor: &DiscoveredSensor,
) -> anyhow::Result<btleplug::platform::Peripheral> {
    log::info!("Connecting to {:?}", sensor.address);
    let address = &sensor.address;
    for i in 0..10 {
        let peripheral = get_peripheral_by_address(address).await?;
        match peripheral.connect().await {
            Ok(_) => {
                log::info!("Connected to {:?} successfully", sensor.address);
                return Ok(peripheral);
            }
            Err(err) => {
                log::error!("Connection attempt {} failed: {}", i + 1, err);
                time::sleep(Duration::from_millis(500)).await;
                continue;
            }
        }
    }
    log::error!("Peripheral not found");
    Err(anyhow::anyhow!("Peripheral not found"))
}

// disconnect_from_sensor disconnects from a sensor and returns a boolean indicating whether the disconnection was successful.
// disconnects from the sensor and removes it from the PERIPHERAL_MANAGER.
pub async fn disconnect_from_sensor(sensor: &DiscoveredSensor) -> anyhow::Result<bool> {
    log::info!("Disconnecting from {:?}", sensor.address);
    let address = &sensor.address;
    let Some(peripheral) = PERIPHERAL_MANAGER.get(address).await else {
        log::error!("Peripheral not found");
        return Err(anyhow::anyhow!("Peripheral not found"));
    };
    for i in 0..10 {
        match peripheral.disconnect().await {
            Ok(_) => {
                log::info!("Disconnected from {:?} successfully", address);
                return Ok(true);
            }
            Err(err) => {
                log::error!("Disconnection attempt {} failed: {}", i + 1, err);
                time::sleep(Duration::from_millis(500)).await;
                continue;
            }
        }
    }
    log::error!("Peripheral not found");
    Err(anyhow::anyhow!("Peripheral not found"))
}
