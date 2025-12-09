use sensor::SensorScanRequest;
use sensor::sensor_client::SensorClient;

pub mod sensor {
    tonic::include_proto!("sensor");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = SensorClient::connect("http://[::1]:50051").await?;

    let request = tonic::Request::new(SensorScanRequest {});

    let response = client.start_scan(request).await?;

    println!("RESPONSE={:?}", response);

    Ok(())
}
