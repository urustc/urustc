//! Translation of dev/src/abi/itanium/abi_stats.h.
use super::telemetry_h::Counter;

#[derive(Clone, Copy)]
pub struct AbiMangleStats {
    pub source_files: Counter,
    pub source_bytes: Counter,
    pub cases: Counter,
    pub records: Counter,
    pub definitions: Counter,
    pub targets: Counter,
    pub peak_graph_nodes: Counter,
    pub peak_graph_bytes: Counter,
    pub substitution_lookups: Counter,
    pub substitution_hits: Counter,
    pub substitution_entries: Counter,
    pub entity_references: Counter,
    pub output_bytes: Counter,
}
impl Default for AbiMangleStats {
    fn default() -> Self {
        Self {
            source_files: counter_zero(),
            source_bytes: counter_zero(),
            cases: counter_zero(),
            records: counter_zero(),
            definitions: counter_zero(),
            targets: counter_zero(),
            peak_graph_nodes: counter_zero(),
            peak_graph_bytes: counter_zero(),
            substitution_lookups: counter_zero(),
            substitution_hits: counter_zero(),
            substitution_entries: counter_zero(),
            entity_references: counter_zero(),
            output_bytes: counter_zero(),
        }
    }
}

// C++ `Counter = 0` is either scalar initialization or NullCounter(0).
#[cfg(not(feature = "telemetry-off"))]
fn counter_zero() -> Counter {
    0
}
#[cfg(feature = "telemetry-off")]
fn counter_zero() -> Counter {
    Counter::from_value(0)
}
