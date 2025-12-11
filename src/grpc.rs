use tonic::{Request, Response, Status, transport::Server};

use crate::measurement_tracker::MEASUREMENT_TRACKER;
use crate::sensor::sensor_server::{Sensor, SensorServer};
use crate::sensor::{
    EventSubscriptionRequest, EventSubscriptionResponse, SensorConnectRequest,
    SensorConnectResponse, SensorScanRequest, SensorScanResponse, SetCircumferenceRequest,
    SetCircumferenceResponse, StopSubscriptionRequest, StopSubscriptionResponse,
};

use std::pin::Pin;
use tokio::sync::mpsc;
use tokio_stream::{Stream, wrappers::ReceiverStream};

use crate::ble;
use crate::peripheral_manger::PERIPHERAL_MANAGER;

pub mod sensor {
    tonic::include_proto!("sensor");
}

static STOP_SUBSCRIPTION: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[derive(Debug, Default)]
pub struct SensorService {}

#[tonic::async_trait]
impl Sensor for SensorService {
    type EventSubscriptionStream =
        Pin<Box<dyn Stream<Item = Result<EventSubscriptionResponse, Status>> + Send + 'static>>;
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
        let sensor = request.sensor.unwrap();
        log::info!("Connecting to sensor {:?}", sensor.address);
        match ble::connect_to_sensor(&sensor).await {
            Ok(p) => {
                log::info!("Connected to sensor {:?}", sensor.address);
                PERIPHERAL_MANAGER.store(&p).await;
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
        let sensor = request.sensor.unwrap();
        log::info!("Disconnecting from sensor {:?}", sensor.address);
        match ble::disconnect_from_sensor(&sensor).await {
            Ok(_) => {
                log::info!("Disconnected from sensor {:?}", sensor.address);
                PERIPHERAL_MANAGER.remove(&sensor.address).await;
                let response = SensorConnectResponse { success: true };
                Ok(Response::new(response))
            }
            Err(e) => {
                log::error!("Disconnection failed: {:?}", e);
                Err(Status::internal("Disconnection failed"))
            }
        }
    }

    async fn set_circumference(
        &self,
        request: Request<SetCircumferenceRequest>,
    ) -> Result<Response<SetCircumferenceResponse>, Status> {
        let request = request.into_inner();
        let address = request.address;
        let circumference = request.circumference;
        log::info!(
            "Setting circumference for {:?} to {:.2} meters",
            address,
            circumference
        );
        MEASUREMENT_TRACKER
            .update_circumference(&address, circumference as f64)
            .await;

        Ok(Response::new(SetCircumferenceResponse { success: true }))
    }

    async fn event_subscription(
        &self,
        _request: Request<EventSubscriptionRequest>,
    ) -> Result<Response<Self::EventSubscriptionStream>, Status> {
        STOP_SUBSCRIPTION.store(false, std::sync::atomic::Ordering::SeqCst);

        let (tx, rx) = mpsc::channel(10);
        let stream = ReceiverStream::new(rx);

        let addresses = PERIPHERAL_MANAGER.get_all_addresses().await;
        for address in addresses {
            tokio::spawn(async move {
                // Clear distance before starting subscription
                MEASUREMENT_TRACKER.clear_sensor_measurement(&address).await;
                log::info!("Cleared measurement for {:?}", address);
                match ble::start_subscription(&address).await {
                    Ok(_) => {
                        log::info!("Started subscription for {:?}", address);
                    }
                    Err(e) => {
                        log::error!("Error starting subscription: {:?} for {:?}", e, address);
                    }
                }
            });
        }

        tokio::time::sleep(std::time::Duration::from_millis(5000)).await;

        tokio::spawn(async move {
            loop {
                if std::sync::atomic::AtomicBool::load(
                    &STOP_SUBSCRIPTION,
                    std::sync::atomic::Ordering::SeqCst,
                ) {
                    log::info!("Stopping subscription...");
                    break;
                }

                let events = MEASUREMENT_TRACKER.get_speeds_and_distances().await;
                log::info!("Events: {:?}", events);
                let response = EventSubscriptionResponse { events };
                let _ = tx.send(Ok(response)).await;
            }
        });
        Ok(Response::new(Box::pin(stream)))
    }

    async fn stop_subscription(
        &self,
        _request: Request<StopSubscriptionRequest>,
    ) -> Result<Response<StopSubscriptionResponse>, Status> {
        STOP_SUBSCRIPTION.store(true, std::sync::atomic::Ordering::SeqCst);
        let addresses = PERIPHERAL_MANAGER.get_all_addresses().await;
        let handles = addresses
            .into_iter()
            .map(|address| {
                tokio::spawn(async move {
                    match ble::stop_subscription(&address).await {
                        Ok(_) => {
                            log::info!("Stopped subscription for {:?}", address);
                        }
                        Err(e) => {
                            log::error!("Error stopping subscription: {:?} for {:?}", e, address);
                        }
                    }
                })
            })
            .collect::<Vec<_>>();
        for handle in handles {
            let _ = handle.await;
        }
        Ok(Response::new(StopSubscriptionResponse { success: true }))
    }
}

// start_server starts the server and listens on port 50051.
pub async fn start_server() -> Result<(), anyhow::Error> {
    log::info!("Starting server on 127.0.0.1:50051...");
    let addr = "127.0.0.1:50051".parse()?;

    let sensor_service = SensorService::default();

    Server::builder()
        .add_service(SensorServer::new(sensor_service))
        .serve(addr)
        .await?;
    Ok(())
}
