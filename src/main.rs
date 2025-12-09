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
    grpc::start_server().await?;
    Ok(())
}
