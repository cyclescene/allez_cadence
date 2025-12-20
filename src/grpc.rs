use lazy_static::lazy_static;
use tonic::{Request, Response, Status, transport::Server};

use crate::measurement_tracker::MEASUREMENT_TRACKER;
use crate::sensor::allez_cadence_server::{AllezCadence, AllezCadenceServer};
use crate::sensor::{
    EventSubscriptionRequest, EventSubscriptionResponse, RaceRequest, RaceResponse, Sensor,
    SensorConnectRequest, SensorConnectResponse, SensorScanRequest, SensorScanResponse,
    SetCircumferenceRequest, SetCircumferenceResponse, SetSensorNameRequest, SetSensorNameResponse,
    StopSubscriptionRequest, StopSubscriptionResponse,
};

use std::pin::Pin;
use tokio::sync::{broadcast, mpsc};
use tokio_stream::{Stream, wrappers::ReceiverStream};

use crate::ble;
use crate::peripheral_manger::PERIPHERAL_MANAGER;

pub mod sensor {
    tonic::include_proto!("sensor");
}

static STOP_SUBSCRIPTION: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static RACE_STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
lazy_static! {
    pub static ref MEASUREMENT_UPDATED: broadcast::Sender<()> = {
        let (tx, _) = broadcast::channel(20);
        tx
    };
}

lazy_static! {
    pub static ref RACE_WINNER: broadcast::Sender<String> = {
        let (tx, _) = broadcast::channel(10);
        tx
    };
}

#[derive(Debug, Default)]
pub struct AllezCadenceService {}

#[tonic::async_trait]
impl AllezCadence for AllezCadenceService {
    type EventSubscriptionStream =
        Pin<Box<dyn Stream<Item = Result<EventSubscriptionResponse, Status>> + Send + 'static>>;
    type WatchRaceStream =
        Pin<Box<dyn Stream<Item = Result<RaceResponse, Status>> + Send + 'static>>;

    // Starts scanning for sensors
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

    // Connects to a sensor
    async fn sensor_connect(
        &self,
        request: Request<SensorConnectRequest>,
    ) -> Result<Response<SensorConnectResponse>, Status> {
        let request = request.into_inner();
        let sensor = request.sensor.unwrap();
        log::info!("Connecting to sensor {:?}", sensor.id);
        match ble::connect_to_sensor(&sensor).await {
            Ok(_) => {
                log::info!("Connected to sensor {:?}", sensor.id);
                let response = SensorConnectResponse { success: true };
                Ok(Response::new(response))
            }
            Err(e) => {
                log::error!("Connection failed: {:?}", e);
                Err(Status::internal("Connection failed"))
            }
        }
    }

    // Disconnects from a sensor
    async fn sensor_disconnect(
        &self,
        request: Request<SensorConnectRequest>,
    ) -> Result<Response<SensorConnectResponse>, Status> {
        let request = request.into_inner();
        let sensor = request.sensor.unwrap();
        log::info!("Disconnecting from sensor {:?}", sensor.id);
        match ble::stop_subscription(&sensor.id).await {
            Ok(_) => {
                log::info!("Stopped subscription for {:?}", sensor.id);
                match ble::disconnect_from_sensor(&sensor).await {
                    Ok(_) => {
                        log::info!("Disconnected from sensor {:?}", sensor.id);
                        PERIPHERAL_MANAGER.remove(&sensor.id).await;
                        Ok(Response::new(SensorConnectResponse { success: true }))
                    }
                    Err(e) => {
                        log::error!("Disconnection failed: {:?}", e);
                        Err(Status::internal("Disconnection failed"))
                    }
                }
            }
            Err(e) => {
                log::error!("Error stopping subscription: {:?} for {:?}", e, sensor.id);
                Ok(Response::new(SensorConnectResponse { success: false }))
            }
        }
    }

    async fn set_sensor_name(
        &self,
        request: Request<SetSensorNameRequest>,
    ) -> Result<Response<SetSensorNameResponse>, Status> {
        let request = request.into_inner();
        let id = request.id;
        let name = request.name;
        log::info!("Setting name for {:?} to {:?}", id, name);
        PERIPHERAL_MANAGER.set_sensor_name(&id, &name).await;
        Ok(Response::new(SetSensorNameResponse { success: true }))
    }

    // Sets the circumference of a sensor
    async fn set_circumference(
        &self,
        request: Request<SetCircumferenceRequest>,
    ) -> Result<Response<SetCircumferenceResponse>, Status> {
        let request = request.into_inner();
        let id = request.id;
        let circumference = request.circumference;
        log::info!(
            "Setting circumference for {:?} to {:.2} meters",
            id,
            circumference
        );
        MEASUREMENT_TRACKER
            .update_circumference(&id, circumference as f64)
            .await;

        Ok(Response::new(SetCircumferenceResponse { success: true }))
    }

    // Subscribes to events from the sensors
    async fn event_subscription(
        &self,
        _request: Request<EventSubscriptionRequest>,
    ) -> Result<Response<Self::EventSubscriptionStream>, Status> {
        STOP_SUBSCRIPTION.store(false, std::sync::atomic::Ordering::SeqCst);

        let (tx, rx) = mpsc::channel(10);
        let stream = ReceiverStream::new(rx);

        let mut mrx = MEASUREMENT_UPDATED.subscribe();
        MEASUREMENT_TRACKER.reset_all_distances().await;

        tokio::spawn(async move {
            loop {
                if std::sync::atomic::AtomicBool::load(
                    &STOP_SUBSCRIPTION,
                    std::sync::atomic::Ordering::SeqCst,
                ) {
                    log::info!("Stopping subscription...");
                    break;
                }
                let _ = mrx.recv().await;

                let events = MEASUREMENT_TRACKER.get_speeds_and_distances().await;
                log::info!("Received measurement update - {:?}", events);
                let response = EventSubscriptionResponse { events };
                let _ = tx.send(Ok(response)).await;
            }
        });
        Ok(Response::new(Box::pin(stream)))
    }

    // Stops subscription to events from the sensors
    async fn stop_subscription(
        &self,
        _request: Request<StopSubscriptionRequest>,
    ) -> Result<Response<StopSubscriptionResponse>, Status> {
        STOP_SUBSCRIPTION.store(true, std::sync::atomic::Ordering::SeqCst);
        Ok(Response::new(StopSubscriptionResponse { success: true }))
    }

    async fn watch_race(
        &self,
        request: Request<RaceRequest>,
    ) -> Result<Response<Self::WatchRaceStream>, Status> {
        let request = request.into_inner();
        let target_distance = request.distance;
        let racers = request.racers;

        let (tx, rx) = mpsc::channel(10);
        let stream = ReceiverStream::new(rx);

        let mut wrx = RACE_WINNER.subscribe();

        // reset the measurement tracker distances
        MEASUREMENT_TRACKER
            .set_target_distance(target_distance as f64)
            .await;

        log::info!("Starting race with target distance {}", target_distance);

        RACE_STARTED.store(true, std::sync::atomic::Ordering::SeqCst);
        MEASUREMENT_TRACKER.reset_all_distances().await;
        tokio::spawn(async move {
            loop {
                // get winning address
                let Ok(winner_id) = wrx.recv().await else {
                    log::error!("Race ended but no winner found");
                    RACE_STARTED.store(false, std::sync::atomic::Ordering::SeqCst);
                    break;
                };
                // check if they are a racer
                if !racers.iter().any(|r| r.id == winner_id) {
                    // if not then continue
                    continue;
                } else {
                    let winner = PERIPHERAL_MANAGER.get(&winner_id).await.unwrap();
                    let _ = tx
                        .send(Ok(RaceResponse {
                            winner: Some(Sensor {
                                id: winner_id,
                                name: winner.name,
                            }),
                        }))
                        .await;
                    RACE_STARTED.store(false, std::sync::atomic::Ordering::SeqCst);
                    break;
                }
            }
        });
        Ok(Response::new(Box::pin(stream)))
    }
}

// start_server starts the server and listens on port 50051.
pub async fn start_server() -> Result<(), anyhow::Error> {
    let port = std::env::var("SERVER_PORT").unwrap_or_else(|_| "50051".to_string());
    let addr = format!("127.0.0.1:{}", port).parse()?;

    log::info!("Starting server on {}...", addr);

    let sensor_service = AllezCadenceService::default();

    Server::builder()
        .add_service(AllezCadenceServer::new(sensor_service))
        .serve(addr)
        .await?;
    Ok(())
}
