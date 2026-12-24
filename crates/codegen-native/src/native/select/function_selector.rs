use super::allocation_cpp::Error;
use super::lowir_program_h::{FunctionBody, Program, Signature};
use super::lowir_types_h::{Type, TypeKind};
use super::mir_h::{EhModel, Function, Operand, RAX, RBX, RCX, RDI, RDX, RSI};
use super::native_asm_binding_h::AssemblyPlan;
use super::native_asm_environment_h::AssemblyEnvironment;
use super::selector_facts_h::{IM_DEAD, IM_REACHABLE};
use super::selector_h::SelectStats;
use super::selector_state_h::SelectorState;
use super::target_h::Target;
use crate::compat::{nullable_owned::NullableOwned, ordered_map::OrderedMap, shared::Shared};
use std::marker::PhantomPinned;

// Private base inheritance becomes composition. Sibling phase implementations
// access this same state_ owner through Selecting<'q>; no temporary/default
// state is substituted.
//
// Environment loan: assembly_environment_ is reached only through
// FunctionSelector::assembly_environment / Selecting::assembly_environment,
// which points the environment at the program of each fetch before returning
// it, bound to that program's borrow.
// select(symbol, extra_preserved_gprs) is implemented in emit_control_cpp;
// the mask is required here, unlike Selector's C++ default of zero.
#[repr(C)]
pub struct FunctionSelector {
    pub(super) state_: SelectorState,
    pub(super) assembly_plans_: OrderedMap<u32, Shared<AssemblyPlan>>,
    pub(super) assembly_environment_: NullableOwned<AssemblyEnvironment>,
    pub(super) assembly_target_: Target,
    pub(super) pin_: PhantomPinned,
}
impl Drop for FunctionSelector {
    fn drop(&mut self) {
        // Derived-class members leave before the composed base state.
        self.assembly_environment_.reset(None);
        drop(std::mem::replace(
            &mut self.assembly_plans_,
            OrderedMap::new(),
        ));
    }
}

/// Active selection view over a persistent FunctionSelector for one demand `'q`.
/// Selector::select is the only producer, through Selecting::select_from / begin:
/// it borrows the selector's reusable buffers alongside the per-demand program,
/// body, signature, statistics and output Function, and ends when the demand
/// returns.
pub struct Selecting<'q> {
    pub(super) state_: &'q mut SelectorState,
    pub(super) assembly_plans_: &'q mut OrderedMap<u32, Shared<AssemblyPlan>>,
    pub(super) assembly_environment_: &'q mut NullableOwned<AssemblyEnvironment>,
    pub(super) assembly_target_: Target,
    /// Set only when this selection split a private pair at level zero.
    pub(super) split_o0_pair_: bool,
    pub(super) program_: &'q Program,
    pub(super) body_: &'q FunctionBody,
    pub(super) signature_: &'q Signature,
    pub(super) stats_: &'q mut SelectStats,
    pub(super) out_: &'q mut Function,
}

impl FunctionSelector {
    pub fn set_eh_model(&mut self, model: EhModel) {
        self.state_.eh_model_ = model;
    }
    pub fn set_position_independent(&mut self, enabled: bool) {
        self.state_.position_independent_ = enabled;
    }
    pub fn set_target(&mut self, target: Target) {
        self.assembly_target_ = target;
    }
    pub fn set_i386_abi(&mut self, regparm: u8, stack_alignment: u8, code16gcc: bool) {
        self.state_.i386_ = true;
        self.state_.code16gcc_ = code16gcc;
        self.state_.regparm_ = regparm;
        self.state_.stack_alignment_ = stack_alignment;
        self.state_.select_scratch_ = RBX;
        self.state_.emit_scratch_ = RDI;
        self.state_.caller_saved_gprs_ = (1 << RAX) | (1 << RCX) | (1 << RDX);
        self.state_.allocatable_gprs_ = self.state_.caller_saved_gprs_ | (1 << RSI);
        self.state_.callee_saved_gprs_ = (1 << RBX) | (1 << RSI) | (1 << RDI);
    }

    pub fn stack_word(&self) -> u32 {
        if self.state_.i386_ { 4 } else { 8 }
    }

    pub fn i386_pair(&self, ty: Type) -> bool {
        self.state_.i386_ && ty.kind() == TypeKind::I64
    }

    pub fn set_sse2(&mut self, enabled: bool) {
        self.state_.sse2_ = enabled;
    }

    pub fn set_jump_tables(&mut self, enabled: bool) {
        self.state_.jump_tables_ = enabled;
    }

    pub fn set_kernel_model(&mut self, enabled: bool) {
        self.state_.kernel_model_ = enabled;
    }

    pub fn set_tls_descriptors(&mut self, enabled: bool) {
        self.state_.tls_descriptors_ = enabled;
    }

    pub fn set_optimization_level(&mut self, level: i32) {
        self.state_.level_ = level;
    }
    pub fn low_read(&self, temp: u32) -> bool {
        (temp as usize) < self.state_.low_read_.len() && self.state_.low_read_[temp as usize] != 0
    }
    pub(super) fn live_mark(mark: u8) -> bool {
        (mark & (IM_DEAD | IM_REACHABLE)) == IM_REACHABLE
    }
}

pub use super::analysis_cpp::for_each_operand;

impl<'q> Selecting<'q> {
    #[inline(always)]
    pub fn stack_word(&self) -> u32 {
        if self.state_.i386_ { 4 } else { 8 }
    }

    #[inline(always)]
    pub fn i386_pair(&self, ty: Type) -> bool {
        self.state_.i386_ && ty.kind() == TypeKind::I64
    }

    #[inline(always)]
    pub fn low_read(&self, temp: u32) -> bool {
        (temp as usize) < self.state_.low_read_.len() && self.state_.low_read_[temp as usize] != 0
    }

    #[inline(always)]
    pub(super) fn live_mark(mark: u8) -> bool {
        (mark & (IM_DEAD | IM_REACHABLE)) == IM_REACHABLE
    }

    pub fn temp_location_default(&mut self, temp: u32) -> Result<Operand, Error> {
        self.temp_location(temp, self.state_.select_scratch_)
    }
}
