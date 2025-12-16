use btleplug::api::{BDAddr, CharPropFlags};
use futures::StreamExt;
use std::time::Duration;
use tokio::time;

use btleplug::api::{Central, Manager as _, Peripheral, ScanFilter, bleuuid::uuid_from_u16};
use btleplug::platform::Manager;
use uuid::Uuid;

use crate::measurement_tracker::MEASUREMENT_TRACKER;
use crate::peripheral_manger::{PERIPHERAL_MANAGER, PeripheralWithName};
use crate::sensor::Sensor;

const CADENCE_SERVICE_UUID: Uuid = uuid_from_u16(0x1816);
const NOTIFY_CHARACTERISTIC_UUID: Uuid = uuid_from_u16(0x2a5b);

// scan_for_sensors scans for sensors and returns a vector of DiscoveredSensors.
// it uses the btleplug library to scan for sensors and filters out any peripherals that don't have the CADENCE_SERVICE_UUID.
// it then creates a DiscoveredSensor for each peripheral and adds it to the discovered_sensors vector.
// it returns the discovered_sensors vector.
pub async fn scan_for_sensors() -> anyhow::Result<Vec<Sensor>> {
    log::info!("Scanning for sensors...");
    let mut discovered_sensors: Vec<Sensor> = Vec::new();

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

                discovered_sensors.push(Sensor {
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

// connect_to_sensor connects to a sensor and returns a Peripheral. It also starts the subscription.
pub async fn connect_to_sensor(sensor: &Sensor) -> anyhow::Result<()> {
    log::info!("Connecting to {:?}", sensor.address);
    let address = &sensor.address;
    let peripheral = get_peripheral_by_address(address).await?;

    for i in 0..10 {
        match peripheral.connect().await {
            Ok(_) => {
                log::info!("Connected to {:?} successfully", sensor.address);
                break;
            }
            Err(err) => {
                log::error!("Connection attempt {} failed: {}", i + 1, err);
                time::sleep(Duration::from_millis(500)).await;
                continue;
            }
        }
    }

    let local_name = peripheral.properties().await?.unwrap().local_name.unwrap();
    PERIPHERAL_MANAGER
        .store(PeripheralWithName {
            peripheral: peripheral,
            name: local_name,
        })
        .await;

    time::sleep(Duration::from_millis(1000)).await;

    let address = address.to_string();
    tokio::spawn(async move {
        match start_subscription(&address).await {
            Ok(_) => {
                log::info!("Started subscription for {:?}", address);
            }
            Err(err) => {
                log::error!("Error starting subscription: {:?} for {:?}", err, address);
            }
        }
    });

    Ok(())
}

// disconnect_from_sensor disconnects from a sensor and returns a boolean indicating whether the disconnection was successful.
// disconnects from the sensor and removes it from the PERIPHERAL_MANAGER.
pub async fn disconnect_from_sensor(sensor: &Sensor) -> anyhow::Result<bool> {
    log::info!("Disconnecting from {:?}", sensor.address);
    let address = &sensor.address;
    let Some(p) = PERIPHERAL_MANAGER.get(address).await else {
        log::error!("Peripheral not found");
        return Err(anyhow::anyhow!("Peripheral not found"));
    };
    for i in 0..10 {
        match p.peripheral.disconnect().await {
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

async fn start_subscription(address: &str) -> anyhow::Result<()> {
    log::info!("Starting subscription for {:?}", address);
    let p = PERIPHERAL_MANAGER.get(address).await.unwrap();

    for i in 0..10 {
        match p.peripheral.discover_services().await {
            Ok(_) => {
                log::info!("Discovered services for {:?} successfully", address);
                time::sleep(Duration::from_millis(500)).await;
                break;
            }
            Err(err) => {
                log::error!("Discovery attempt {} failed: {}", i + 1, err);
                time::sleep(Duration::from_millis(500)).await;
                continue;
            }
        }
    }

    for characteristic in p.peripheral.characteristics() {
        if characteristic.uuid == NOTIFY_CHARACTERISTIC_UUID
            && characteristic.properties.contains(CharPropFlags::NOTIFY)
        {
            log::info!("Subscribing to characteristic {:?}", characteristic.uuid);
            p.peripheral.subscribe(&characteristic).await?;
            log::info!("Subscribed to characteristic {:?}", characteristic.uuid);

            match p.peripheral.notifications().await {
                Ok(notification_stream) => {
                    let mut notification_stream = notification_stream;
                    log::info!("Receiving notifications...");
                    MEASUREMENT_TRACKER.store(&address.to_string()).await;
                    while let Some(data) = notification_stream.next().await {
                        MEASUREMENT_TRACKER
                            .calculate_speed_and_update(address, &data)
                            .await;
                    }
                }
                Err(e) => {
                    log::error!("Error getting notifications: {:?}", e);
                }
            }
        }
    }

    Ok(())
}

// _stop_subscription stops the subscription for a given address.
// good logically but being idle for too long causes a zombie connection.
// instead we will keep the subscription running for as long as possible.
pub async fn stop_subscription(address: &str) -> anyhow::Result<()> {
    log::info!("Stopping subscription for {:?}", address);
    let p = PERIPHERAL_MANAGER
        .get(address)
        .await
        .ok_or_else(|| anyhow::anyhow!("Peripheral not found"))?;
    let is_connected = p.peripheral.is_connected().await?;
    if is_connected {
        for characteristic in p.peripheral.characteristics() {
            if characteristic.uuid == NOTIFY_CHARACTERISTIC_UUID {
                log::info!(
                    "Unsubscribing from characteristic {:?}",
                    characteristic.uuid
                );
                match p.peripheral.unsubscribe(&characteristic).await {
                    Ok(_) => {
                        log::info!("Unsubscribed from characteristic {:?}", characteristic.uuid);
                    }
                    Err(err) => {
                        log::error!(
                            "Error unsubscribing from characteristic {:?}: {:?}",
                            characteristic.uuid,
                            err
                        );
                    }
                }
            }
        }
    } else {
        return Err(anyhow::anyhow!("Peripheral not connected"));
    }
    Ok(())
}

// exploratory function to stream notifications from a peripheral.
pub async fn _stream_notify() -> anyhow::Result<()> {
    let manager = Manager::new().await?;
    let adapter_list = manager.adapters().await?;
    if adapter_list.is_empty() {
        log::error!("No Bluetooth adapters found");
    }
    for adapater in adapter_list {
        log::info!("Starting scan on {}...", adapater.adapter_info().await?);
        adapater
            .start_scan(ScanFilter {
                services: vec![CADENCE_SERVICE_UUID],
            })
            .await
            .expect("Can't scan BLE adapter for connected devices...");
        time::sleep(Duration::from_secs(3)).await;
        adapater.stop_scan().await?;
        time::sleep(Duration::from_secs(3)).await;
        let peripherals = adapater.peripherals().await?;
        if peripherals.is_empty() {
            log::error!("->>> BLE peripheral devices were not found, sorry. Exiting...");
        } else {
            for peripheral in peripherals {
                let props = peripheral.properties().await?.unwrap();
                let address = props.address;
                let name = props.local_name.unwrap();
                let services = props.services;

                if !services.contains(&CADENCE_SERVICE_UUID) {
                    continue;
                }

                log::info!(
                    "Cadence Sensor found: Name {:?} - Address {:?} added",
                    name,
                    address
                );

                // Connect to the peripheral
                for i in 0..10 {
                    match peripheral.connect().await {
                        Ok(_) => {
                            log::info!("Connected to {:?} successfully", address);
                            time::sleep(Duration::from_millis(500)).await;
                            break;
                        }
                        Err(err) => {
                            log::error!("Connection attempt {} failed: {}", i + 1, err);
                            time::sleep(Duration::from_millis(500)).await;
                            continue;
                        }
                    }
                }

                let is_connected = peripheral.is_connected().await?;

                if is_connected {
                    log::info!("Connected to {:?} successfully", address);
                    for i in 0..10 {
                        match peripheral.discover_services().await {
                            Ok(_) => {
                                log::info!("Discovered services for {:?} successfully", address);
                                time::sleep(Duration::from_millis(500)).await;
                                break;
                            }
                            Err(err) => {
                                log::error!("Discovery attempt {} failed: {}", i + 1, err);
                                time::sleep(Duration::from_millis(500)).await;
                                continue;
                            }
                        }
                    }

                    log::info!("Searching for characteristics...");
                    for characteristic in peripheral.characteristics() {
                        if characteristic.uuid == NOTIFY_CHARACTERISTIC_UUID
                            && characteristic.properties.contains(CharPropFlags::NOTIFY)
                        {
                            log::info!("Subscribing to characteristic {:?}", characteristic.uuid);
                            peripheral.subscribe(&characteristic).await?;
                            let mut notification_stream =
                                peripheral.notifications().await?.take(50);

                            log::info!("Receiving notifications...");
                            MEASUREMENT_TRACKER.store(&address.to_string()).await;
                            while let Some(data) = notification_stream.next().await {
                                match MEASUREMENT_TRACKER
                                    .calculate_speed_and_update(&address.to_string(), &data)
                                    .await
                                {
                                    Some(speed_kmh) => {
                                        log::info!("Speed - {:.2} km/h", speed_kmh);
                                    }
                                    None => {
                                        continue;
                                    }
                                }
                            }
                        } else {
                            continue;
                        }
                    }

                    peripheral.disconnect().await?;
                }
            }
        }
    }

    Ok(())
}
