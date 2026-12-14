use super::telemetry_h::{Counter, Milliseconds};

#[derive(Default)]
pub struct ReadStatistics {
    pub source_bytes: Counter,
    pub parse_ms: Milliseconds,
    pub validate_ms: Milliseconds,
}

impl ReadStatistics {
    pub fn new() -> Self {
        Self::default()
    }
}
