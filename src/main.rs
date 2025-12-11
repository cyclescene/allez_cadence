use crate::config::{setup_config, setup_config_file};
use crate::measurement_tracker::MEASUREMENT_TRACKER;
use crate::peripheral_manger::PERIPHERAL_MANAGER;

mod ble;
mod config;
mod grpc;
mod measurement_tracker;
mod peripheral_manger;

pub mod sensor {
    tonic::include_proto!("sensor");
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Info)
        .init();
    log::info!("Starting...");

    setup_config();
    setup_config_file().await?;

    tokio::select! {
        result = grpc::start_server() => {
            log::info!("Server exited with result: {:?}", result);
            if let Err(e) = result {
                log::error!("Server error: {:?}", e);
                return Err(e);
            }
        }
        // Handle SIGINT signal
        // When SIGINT is received, disconnect all connected sensors and exit the program
        _ = tokio::signal::ctrl_c() => {
            log::info!("Received SIGINT, shutting down...");
            PERIPHERAL_MANAGER.disconnect_all().await;
            MEASUREMENT_TRACKER.clear_all().await;
            log::info!("All sensors disconnected");
        }
    }
    log::info!("Main exiting cleanly");
    return Ok(());
}
