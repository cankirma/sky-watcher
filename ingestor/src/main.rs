mod models;
mod opensky;
mod storage;

use std::env;
use std::time::Duration;
use tokio::time;
use tracing::{info, error, warn};
use crate::opensky::OpenSkyClient;
use crate::storage::RedisStorage;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Load env variables if .env file exists
    let _ = dotenvy::dotenv();

    let redis_url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let stream_key = env::var("REDIS_STREAM_KEY").unwrap_or_else(|_| "flight_data".to_string());

    info!("Starting Flight Tracking Service...");
    info!("Redis URL: {}", redis_url);
    info!("Stream Key: {}", stream_key);

    let storage = match RedisStorage::new(&redis_url).await {
        Ok(s) => s,
        Err(e) => {
            error!("Failed to connect to Redis: {}", e);
            std::process::exit(1);
        }
    };

    let opensky = OpenSkyClient::new();
    
    // Interval 10s
    let mut interval = time::interval(Duration::from_secs(10));

    loop {
        interval.tick().await;

        info!("Fetching flight data...");
        match opensky.fetch_states().await {
            Ok(flights) => {
                let total_flights = flights.len();
                info!("Fetched {} flights. Pushing to Redis...", total_flights);
                
                let mut count = 0;
                for flight in flights {
                    // We push sequentially for now. 
                    // To optimize for high throughput with thousands of flights, 
                    // we could use a pipeline or concurrent tasks.
                    if let Err(e) = storage.push_flight(&stream_key, &flight).await {
                        warn!("Failed to push flight {}: {}", flight.icao24, e);
                    } else {
                        count += 1;
                    }
                }
                info!("Pushed {}/{} flights to Redis stream '{}'", count, total_flights, stream_key);
            }
            Err(e) => {
                error!("Failed to fetch flight data: {}", e);
            }
        }
    }
}
