//! Translation of dev/src/machine/exception_layout.h.
use super::{
    lowir_instruction_h::BlockId, machine_exception_analysis_h::ExceptionAnalysis,
    machine_exception_tables_h::ExceptionTables,
};

pub use super::machine_exception_layout_cpp::analyze_exception_layout;

#[derive(Default)]
pub struct ExceptionLayout {
    // Reverse declaration order preserves C++ member teardown.
    pub landing_blocks: Vec<BlockId>,
    pub entry_selectors: Vec<i64>,
    pub handlers: Vec<u32>,
    pub handler_first: Vec<u32>,
    pub preds: Vec<u32>,
    pub pred_first: Vec<u32>,
    pub succs: Vec<u32>,
    pub succ_first: Vec<u32>,
    pub layout_of: Vec<u32>,
    pub tables: ExceptionTables,
    pub analysis: ExceptionAnalysis,
}
