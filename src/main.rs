use crate::peripheral_manger::PERIPHERAL_MANAGER;

mod ble;
mod grpc;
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

    tokio::select! {
        _ = grpc::start_server() => {
            log::info!("Server started");
        }
        // Handle SIGINT signal
        // When SIGINT is received, disconnect all connected sensors and exit the program
        _ = tokio::signal::ctrl_c() => {
            log::info!("Received SIGINT, shutting down...");
            PERIPHERAL_MANAGER.disconnect_all().await;
            log::info!("All sensors disconnected");
        }
    }
    return Ok(());
}
