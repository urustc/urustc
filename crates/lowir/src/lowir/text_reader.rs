use super::telemetry_h::{Counter, Milliseconds};

pub struct ReadStatistics {
    pub source_bytes: Counter,
    pub parse_ms: Milliseconds,
    pub validate_ms: Milliseconds,
}

impl Default for ReadStatistics {
    fn default() -> Self {
        Self::new()
    }
}

impl ReadStatistics {
    pub fn new() -> Self {
        Self {
            #[cfg(not(feature = "telemetry-off"))]
            source_bytes: 0,
            #[cfg(feature = "telemetry-off")]
            source_bytes: Counter::from_value(0),
            #[cfg(not(feature = "telemetry-off"))]
            parse_ms: 0.0,
            #[cfg(feature = "telemetry-off")]
            parse_ms: Milliseconds::from_value(0.0),
            #[cfg(not(feature = "telemetry-off"))]
            validate_ms: 0.0,
            #[cfg(feature = "telemetry-off")]
            validate_ms: Milliseconds::from_value(0.0),
        }
    }
}
