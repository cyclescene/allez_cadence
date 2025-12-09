use tonic::{Request, Response, Status, transport::Server};

use crate::sensor::sensor_server::{Sensor, SensorServer};
use crate::sensor::{
    SensorConnectRequest, SensorConnectResponse, SensorScanRequest, SensorScanResponse,
};

use crate::ble;
use crate::peripheral_manger::PERIPHERAL_MANAGER;

pub mod sensor {
    tonic::include_proto!("sensor");
}

#[derive(Debug, Default)]
pub struct SensorService {}

#[tonic::async_trait]
impl Sensor for SensorService {
    async fn start_scan(
        &self,
        _: Request<SensorScanRequest>,
    ) -> Result<Response<SensorScanResponse>, Status> {
        log::info!("Scanning for sensors...");
        let discovered_sensors = match ble::scan_for_sensors().await {
            Ok(discovered_sensors) => discovered_sensors,
            Err(e) => {
                log::error!("Scan failed: {:?}", e);
                return Err(Status::internal("Scan failed"));
            }
        };
        let response = SensorScanResponse {
            sensor: discovered_sensors,
        };
        Ok(Response::new(response))
    }

    async fn sensor_connect(
        &self,
        request: Request<SensorConnectRequest>,
    ) -> Result<Response<SensorConnectResponse>, Status> {
        let request = request.into_inner();
        log::info!(
            "Connecting to sensor {:?}",
            request.sensor.clone().unwrap().address
        );
        match ble::connect_to_sensor(request.sensor.clone().unwrap()).await {
            Ok(p) => {
                log::info!(
                    "Connected to sensor {:?}",
                    request.clone().sensor.unwrap().address
                );
                PERIPHERAL_MANAGER.store(p).await;
                let response = SensorConnectResponse { success: true };
                Ok(Response::new(response))
            }
            Err(e) => {
                log::error!("Connection failed: {:?}", e);
                Err(Status::internal("Connection failed"))
            }
        }
    }

    async fn sensor_disconnect(
        &self,
        request: Request<SensorConnectRequest>,
    ) -> Result<Response<SensorConnectResponse>, Status> {
        let request = request.into_inner();
        log::info!(
            "Disconnecting from sensor {:?}",
            request.sensor.clone().unwrap().address
        );
        match ble::disconnect_from_sensor(request.sensor.clone().unwrap()).await {
            Ok(_) => {
                log::info!(
                    "Disconnected from sensor {:?}",
                    request.clone().sensor.unwrap().address
                );
                PERIPHERAL_MANAGER
                    .remove(request.clone().sensor.unwrap().address)
                    .await;
                let response = SensorConnectResponse { success: true };
                Ok(Response::new(response))
            }
            Err(e) => {
                log::error!("Disconnection failed: {:?}", e);
                Err(Status::internal("Disconnection failed"))
            }
        }
    }
}

pub async fn start_server() -> Result<(), anyhow::Error> {
    log::info!("Starting server...");
    let addr = "[::1]:50051".parse()?;
    let sensor_service = SensorService::default();

    Server::builder()
        .add_service(SensorServer::new(sensor_service))
        .serve(addr)
        .await?;
    Ok(())
}
