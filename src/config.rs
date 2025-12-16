use std::{env, fs::create_dir_all};

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Default)]
struct Config {
    sensors: HashMap<String, f64>,
}

pub async fn set_circumference(address: &str, circumference: f64) -> anyhow::Result<()> {
    write_config_file(address, circumference).await
}

pub fn setup_config() {
    let config_dir = match env::current_dir() {
        Ok(dir) => dir.join("config"),
        Err(e) => {
            log::error!("Error getting current directory: {:?}", e);
            return;
        }
    };

    match create_dir_all(&config_dir) {
        Ok(_) => {
            log::info!("Config directory ready");
        }
        Err(e) => {
            log::error!("Error creating config directory: {:?}", e);
            return;
        }
    }
}

pub async fn setup_config_file() -> anyhow::Result<()> {
    let config_file_path = env::current_dir()?.join("config").join("config.toml");

    if !config_file_path.exists() {
        let config = Config::default();
        let toml_string = toml::to_string_pretty(&config)?;
        std::fs::write(config_file_path, toml_string)?;
        log::info!("Config file created");
    } else {
        log::info!("Config file already exists");
    }

    Ok(())
}

async fn write_config_file(address: &str, circumference: f64) -> anyhow::Result<()> {
    let config_file_path = env::current_dir()?.join("config").join("config.toml");
    let mut config = if config_file_path.exists() {
        let content = std::fs::read_to_string(&config_file_path)?;
        toml::from_str::<Config>(&content)?
    } else {
        Config::default()
    };

    config.sensors.insert(address.to_string(), circumference);

    let toml_string = toml::to_string_pretty(&config)?;
    std::fs::write(config_file_path, toml_string)?;

    Ok(())
}
