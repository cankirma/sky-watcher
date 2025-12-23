use anyhow::Result;
use reqwest::Client;
use std::time::Duration;
use crate::models::{OpenSkyResponse, FlightState};

pub struct OpenSkyClient {
    client: Client,
    base_url: String,
}

impl OpenSkyClient {
    pub fn new() -> Self {
        Self {
            // Set a timeout for requests to avoid hanging indefinitely
            client: Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap_or_else(|_| Client::new()),
            base_url: "https://opensky-network.org/api".to_string(),
        }
    }

    pub async fn fetch_states(&self) -> Result<Vec<FlightState>> {
        let url = format!("{}/states/all", self.base_url);
        // We could add parameters for bounding box if needed, but requirements say 'all'
        let resp = self.client.get(&url).send().await?;
        
        if !resp.status().is_success() {
            anyhow::bail!("OpenSky API returned error: {}", resp.status());
        }

        let opensky_resp: OpenSkyResponse = resp.json().await?;
        
        // OpenSky returns null for states if no flights are found or on error sometimes?
        // But the struct handles Option<Vec>.
        Ok(opensky_resp.states.unwrap_or_default())
    }
}
