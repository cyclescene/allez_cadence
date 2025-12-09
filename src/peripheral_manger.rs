use btleplug::api::Peripheral as PeripheralTrait;
use btleplug::platform::Peripheral;
use once_cell::sync::Lazy;
use std::collections::HashMap;
use tokio::sync::Mutex;

pub struct PeripheralManager {
    connected: Mutex<HashMap<String, Peripheral>>,
}

impl PeripheralManager {
    pub fn new() -> Self {
        Self {
            connected: Mutex::new(HashMap::new()),
        }
    }

    pub async fn store(&self, peripheral: Peripheral) {
        let mut map = self.connected.lock().await;
        map.insert(peripheral.address().to_string(), peripheral);
    }

    pub async fn get(&self, address: String) -> Option<Peripheral> {
        let map = self.connected.lock().await;
        map.get(&address).cloned()
    }

    pub async fn remove(&self, address: String) {
        let mut map = self.connected.lock().await;
        map.remove(&address);
    }
}

pub static PERIPHERAL_MANAGER: Lazy<PeripheralManager> = Lazy::new(|| PeripheralManager::new());
