//! Translation of dev/src/machine/switch_plan.h.
pub use super::switch_plan_cpp::{cluster_switch_cases, dense_switch, native_table};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaseCluster {
    pub lo: i64,
    pub hi: i64,
    pub target: u32,
}

pub const kNativeSwitchTargets: u32 = 5;
pub const kNativeSwitchClusters: u32 = 6;
pub const kNativeSearchRuns: u32 = 5;
pub const kNativeSearchGaps: u32 = 2;
