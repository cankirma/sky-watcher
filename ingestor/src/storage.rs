use anyhow::Result;
use redis::AsyncCommands;
use crate::models::FlightState;

#[derive(Clone)]
pub struct RedisStorage {
    con: redis::aio::MultiplexedConnection,
}

impl RedisStorage {
    pub async fn new(url: &str) -> Result<Self> {
        let client = redis::Client::open(url)?;
        let con = client.get_multiplexed_async_connection().await?;
        Ok(Self { con })
    }

    pub async fn push_flight(&self, stream_key: &str, flight: &FlightState) -> Result<()> {
        let mut con = self.con.clone();
        let json = serde_json::to_string(flight)?;
        
        // XADD stream_key * data json
        // returns the ID, but we discard it
        let _: String = con.xadd(stream_key, "*", &[("data", json)]).await?;
        
        Ok(())
    }
}
