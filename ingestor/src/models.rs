use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct OpenSkyResponse {
    pub time: i64,
    pub states: Option<Vec<FlightState>>,
}

/// Represents a single flight state from OpenSky Network.
/// The API returns this as an array of mixed types, so we use a custom deserialization via a raw tuple struct.
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(from = "FlightStateRaw")]
pub struct FlightState {
    pub icao24: String,
    pub callsign: Option<String>,
    pub origin_country: String,
    pub longitude: f64,
    pub latitude: f64,
    pub velocity: f64,
    pub true_track: f64,
    pub on_ground: bool,
    pub geo_altitude: Option<f64>,
    pub last_contact: i64,
}

impl From<FlightStateRaw> for FlightState {
    fn from(raw: FlightStateRaw) -> Self {
        Self {
            icao24: raw.0,
            callsign: raw.1.map(|s| s.trim().to_string()),
            origin_country: raw.2,
            // OpenSky sends null for position if not available.
            // In a real app we might filter these out earlier or handle them as Options.
            // For this schema, we assume we only want valid positions.
            // We'll default to 0.0 or handle in mapping if nil suitable.
            // NOTE: The raw values are Options.
            longitude: raw.5.unwrap_or(0.0), 
            latitude: raw.6.unwrap_or(0.0),
            velocity: raw.9.unwrap_or(0.0),
            true_track: raw.10.unwrap_or(0.0),
            on_ground: raw.8,
            geo_altitude: raw.13,
            last_contact: raw.4,
        }
    }
}

// Intermediate tuple struct to match the JSON array structure
#[derive(Debug, Deserialize)]
struct FlightStateRaw(
    String,             // 0: icao24
    Option<String>,     // 1: callsign
    String,             // 2: origin_country
    Option<i64>,        // 3: time_position
    i64,                // 4: last_contact
    Option<f64>,        // 5: longitude
    Option<f64>,        // 6: latitude
    Option<f64>,        // 7: baro_altitude
    bool,               // 8: on_ground
    Option<f64>,        // 9: velocity
    Option<f64>,        // 10: true_track
    Option<f64>,        // 11: vertical_rate
    Option<Vec<i32>>,   // 12: sensors
    Option<f64>,        // 13: geo_altitude
    Option<String>,     // 14: squawk
    bool,               // 15: spi
    i32,                // 16: position_source
);
