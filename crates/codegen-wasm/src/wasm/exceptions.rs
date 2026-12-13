//! Translation of dev/src/wasm/exceptions.h.
use super::{
    function_ir_h::Cfg, lowir_instruction_h::kNoId, machine_exception_layout_h::ExceptionLayout,
};

pub use super::wasm_exception_plan_cpp::prepare_exception_plan;
pub use super::wasm_exception_runtime_cpp::prepare_exception_runtime;

pub struct ExceptionPlan {
    pub control: Cfg,
    // Tear down the derived class's CFG before the embedded base.
    pub layout: ExceptionLayout,
    pub lsda_symbol: u32,
    pub active: bool,
}

impl Default for ExceptionPlan {
    fn default() -> Self {
        Self {
            layout: ExceptionLayout::default(),
            control: Cfg::default(),
            lsda_symbol: kNoId,
            active: false,
        }
    }
}
