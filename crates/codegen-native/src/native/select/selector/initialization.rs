use super::allocation_cpp::Error;
use super::function_selector_h::{FunctionSelector, Selecting};
use super::lowir_program_h::Program;
use super::mir_h::{EhModel, Function};
use super::native_asm_environment_h::AssemblyEnvironment;
use super::selector_h::{SelectStats, Selector};
use super::target_h::Target;
use crate::compat::{BadAlloc, owned::Owned};
use std::{marker::PhantomPinned, mem::MaybeUninit};

impl Selector {
    // The source also binds the program here; select and assembly_environment
    // take it per demand (see FunctionSelector).
    pub fn initialize(storage: &mut MaybeUninit<Self>) -> Result<&mut Self, BadAlloc> {
        Ok(storage.write(Self::create()?))
    }

    pub(super) fn create() -> Result<Self, BadAlloc> {
        let stats = SelectStats::default();
        let state = Owned::try_new_with(|| Ok::<_, BadAlloc>(FunctionSelector::new()))?;
        Ok(Self {
            stats_: stats,
            state_: state,
            pin_: PhantomPinned,
        })
    }
}

impl Selector {
    pub fn select(
        &mut self,
        program: &Program,
        function: u32,
        out: &mut Function,
        extra_preserved_gprs: u32,
    ) -> Result<(), Error> {
        let Self { stats_, state_, .. } = self;
        Selecting::select_from(
            state_.get_mut(),
            program,
            stats_,
            function,
            out,
            extra_preserved_gprs,
        )
    }

    pub fn assembly_environment<'a>(
        &'a mut self,
        program: &Program,
    ) -> Result<&'a mut AssemblyEnvironment, BadAlloc> {
        FunctionSelector::assembly_environment(
            program,
            &mut self.state_.get_mut().assembly_environment_,
        )
    }

    pub fn set_eh_model(&mut self, model: EhModel) {
        self.state_.get_mut().set_eh_model(model);
    }

    pub fn set_position_independent(&mut self, enabled: bool) {
        self.state_.get_mut().set_position_independent(enabled);
    }

    pub fn set_target(&mut self, target: Target) {
        self.state_.get_mut().set_target(target);
    }

    pub fn set_i386_abi(&mut self, regparm: u8, stack_alignment: u8, code16gcc: bool) {
        self.state_
            .get_mut()
            .set_i386_abi(regparm, stack_alignment, code16gcc);
    }

    pub fn set_sse2(&mut self, enabled: bool) {
        self.state_.get_mut().set_sse2(enabled);
    }

    pub fn set_jump_tables(&mut self, enabled: bool) {
        self.state_.get_mut().set_jump_tables(enabled);
    }

    pub fn set_kernel_model(&mut self, enabled: bool) {
        self.state_.get_mut().set_kernel_model(enabled);
    }

    pub fn set_tls_descriptors(&mut self, enabled: bool) {
        self.state_.get_mut().set_tls_descriptors(enabled);
    }

    pub fn set_optimization_level(&mut self, level: i32) {
        self.state_.get_mut().set_optimization_level(level);
    }
}
