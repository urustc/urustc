//! Translation of dev/src/native/link/linker.h.
pub use super::linker_cpp::link_executable;
use super::telemetry_h::{Counter, Milliseconds};

pub struct LinkStats {
    pub objects: Counter,
    pub sections: Counter,
    pub discarded_groups: Counter,
    pub symbols: Counter,
    pub relocations: Counter,
    pub got_slots: Counter,
    pub runtime_members: Counter,
    pub text_bytes: Counter,
    pub rodata_bytes: Counter,
    pub data_bytes: Counter,
    pub bss_bytes: Counter,
    pub runtime_ms: Milliseconds,
    pub link_ms: Milliseconds,
}

impl Default for LinkStats {
    fn default() -> Self {
        Self {
            objects: zero_counter(),
            sections: zero_counter(),
            discarded_groups: zero_counter(),
            symbols: zero_counter(),
            relocations: zero_counter(),
            got_slots: zero_counter(),
            runtime_members: zero_counter(),
            text_bytes: zero_counter(),
            rodata_bytes: zero_counter(),
            data_bytes: zero_counter(),
            bss_bytes: zero_counter(),
            runtime_ms: zero_milliseconds(),
            link_ms: zero_milliseconds(),
        }
    }
}
fn zero_counter() -> Counter {
    #[cfg(not(feature = "telemetry-off"))]
    {
        0
    }
    #[cfg(feature = "telemetry-off")]
    {
        Counter::from_value(0)
    }
}
fn zero_milliseconds() -> Milliseconds {
    #[cfg(not(feature = "telemetry-off"))]
    {
        0.0
    }
    #[cfg(feature = "telemetry-off")]
    {
        Milliseconds::from_value(0.0)
    }
}
