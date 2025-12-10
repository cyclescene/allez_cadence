use btleplug::api::Peripheral as PeripheralTrait;
use btleplug::platform::Peripheral;
use once_cell::sync::Lazy;
use std::collections::HashMap;
use tokio::sync::Mutex;

// PeripheralManager is a wrapper around a HashMap that stores connected peripherals.
// It provides methods to store, retrieve, and remove peripherals from the HashMap.
// keeps connected peripherals in memory.
pub struct PeripheralManager {
    connected: Mutex<HashMap<String, Peripheral>>,
}

impl PeripheralManager {
    pub fn new() -> Self {
        Self {
            connected: Mutex::new(HashMap::new()),
        }
    }

    pub async fn store(&self, peripheral: &Peripheral) {
        let address = peripheral.address().to_string();
        let mut map = self.connected.lock().await;
        map.insert(address, peripheral.clone());
    }

    pub async fn get(&self, address: &str) -> Option<Peripheral> {
        let map = self.connected.lock().await;
        map.get(address).cloned()
    }

    pub async fn get_all_addresses(&self) -> Vec<String> {
        let map = self.connected.lock().await;
        map.keys().cloned().collect()
    }

    pub async fn remove(&self, address: &str) {
        let mut map = self.connected.lock().await;
        map.remove(address);
    }

    // disconnect_all disconnects all connected peripherals.
    // it iterates over the connected peripherals and disconnects each one.
    pub async fn disconnect_all(&self) {
        let mut map = self.connected.lock().await;
        for (address, peripheral) in map.drain() {
            log::info!("Disconnecting from {:?}", address);
            let _ = peripheral.disconnect().await.unwrap();
        }
    }
}

// PERIPHERAL_MANAGER is a static instance of PeripheralManager that is lazily initialized.
// singleton pattern for PeripheralManager.
pub static PERIPHERAL_MANAGER: Lazy<PeripheralManager> = Lazy::new(|| PeripheralManager::new());
