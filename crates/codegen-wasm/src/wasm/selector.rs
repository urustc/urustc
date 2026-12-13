//! Translation of dev/src/wasm/selector.h.
use super::{
    function_ir_h::Cfg,
    lowir_instruction_h::{BlockId, InstId, Value},
    lowir_program_h::{FunctionBody, Program, Signature},
    lowir_types_h::Type,
    machine_call_arguments_h::CallPlanCache,
    phi_inputs_h::PhiInputs,
    wasm_abi_h::{Boundary, VariadicPlan},
    wasm_control_h::ControlPlan,
    wasm_exceptions_h::ExceptionPlan,
    wasm_mir_h::Function,
    wasm_module_h::Module,
    wasm_object_places_h::ObjectPlaces,
};

#[derive(Clone, Copy)]
pub(super) struct Place {
    pub(super) base: Value,
    pub(super) local: u32,
    pub(super) offset: u32,
}

pub(super) struct Access {
    pub(super) offset: u32,
    pub(super) symbol: u32,
}

#[derive(Clone, Copy)]
pub(super) struct NonlocalFragment {
    pub(super) id: u32,
    pub(super) block: BlockId,
    pub(super) first: InstId,
    pub(super) past: InstId,
    pub(super) result_call: InstId,
    pub(super) next: u32,
}

#[derive(Clone, Copy)]
pub(super) struct Label {
    pub(super) target: u32,
    pub(super) depth: u32,
    pub(super) r#loop: bool,
}

pub(super) struct CarriedRead {
    pub(super) header: BlockId,
    pub(super) from: BlockId,
    pub(super) at: BlockId,
}

pub struct Selector<'a> {
    pub(super) program_: &'a Program,
    pub(super) module_: &'a Module<'a>,
    pub(super) body_: &'a FunctionBody,
    pub(super) signature_: &'a Signature,
    pub(super) boundary_: &'a Boundary,
    pub(super) out_: &'a mut Function,
    pub(super) exceptions_: Option<&'a ExceptionPlan>,
    pub(super) minimize_size_: bool,
    pub(super) exception_pointer_: u32,
    pub(super) exception_high_: u32,
    pub(super) exception_reference_: u32,
    pub(super) exception_filter_: u32,
    pub(super) exception_selector_: u32,
    pub(super) exception_stack_: u32,
    pub(super) variadic_parameter_: u32,
    pub(super) hidden_result_: u32,
    pub(super) frame_: u32,
    pub(super) saved_stack_: u32,
    pub(super) keeps_stack_: bool,
    pub(super) jump_result_: u32,
    pub(super) jump_payload_: u32,
    pub(super) jump_environment_: u32,
    pub(super) jump_reference_: u32,
    pub(super) wide_low_: u32,
    pub(super) wide_high_: u32,
    pub(super) current_inst_: InstId,
    pub(super) pc_: u32,
    pub(super) nesting_: u32,
    #[allow(dead_code)] // Reserved by the frozen declaration.
    pub(super) dispatch_depth_: u32,
    pub(super) current_block_: BlockId,
    // Rust drops fields in declaration order. Keep C++ teardown order for owners.
    pub(super) region_locals_: Vec<u32>,
    pub(super) dispatch_labels_: Vec<Label>,
    pub(super) labels_: Vec<Label>,
    pub(super) leaving_work_: Vec<BlockId>,
    pub(super) leaving_seen_: Vec<BlockId>,
    pub(super) leaving_: Cfg,
    pub(super) carried_reads_: Vec<CarriedRead>,
    pub(super) escaped_: Vec<u8>,
    pub(super) loop_last_: Vec<u32>,
    pub(super) loop_first_: Vec<u32>,
    pub(super) position_: Vec<u32>,
    pub(super) phi_inputs_: PhiInputs,
    pub(super) control_: ControlPlan,
    pub(super) pc_cases_: Vec<u32>,
    pub(super) nonlocal_sites_: Vec<u32>,
    pub(super) nonlocal_fragments_: Vec<NonlocalFragment>,
    pub(super) variadic_plans_: CallPlanCache<VariadicPlan>,
    pub(super) argument_types_: Vec<Type>,
    pub(super) variadic_copies_: Vec<u32>,
    pub(super) variadic_areas_: Vec<u32>,
    pub(super) call_areas_: Vec<u32>,
    pub(super) incoming_: Vec<u32>,
    pub(super) temp_order_: Vec<u32>,
    pub(super) objects_: Vec<u32>,
    pub(super) wide_locals_: Vec<u32>,
    pub(super) locals_: Vec<u32>,
    pub(super) places_: ObjectPlaces,
    pub(super) slot_locals_: Vec<u32>,
    pub(super) slots_: Vec<u32>,
    pub(super) exception_contexts_: Vec<u32>,
}
