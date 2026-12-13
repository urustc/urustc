//! Translation of dev/src/lowir/text_reader.h.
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

// Non-inline declarations have bodies in the separately mapped text_reader.cpp:
// bool read_program_files(Program&, const std::vector<std::string>&,
//                         std::string&, ReadStatistics* = nullptr);
// bool read_program_text(Program&, const std::string&, const std::string&,
//                        std::string&);
