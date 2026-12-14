pub use super::linker_cpp::link_executable;
use super::telemetry_h::{Counter, Milliseconds};

#[derive(Default)]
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
