use crate::compat::{BadAlloc, node::Must as _, owned::Owned};
use crate::*;

/// The C++ `FunctionBuilder(Program&, SymbolId)` binds the program and the
/// selected definition's body together. Here the body allocation leaves its
/// owner slot for the life of this value, so the program and the body are
/// two disjoint exclusive borrows, and dropping this value puts the same
/// allocation back. Moving the owner neither allocates nor frees, and no
/// builder operation reads a function body through the program (its
/// program accesses are the target, signatures, parameters, names and
/// pointer type), so the detachment is not observable.
pub struct DetachedFunctionBody<'p> {
    program: &'p mut lowir_program_h::Program,
    body: Option<Owned<lowir_program_h::FunctionBody>>,
    detail: usize,
    function: lowir_instruction_h::SymbolId,
}

impl<'p> DetachedFunctionBody<'p> {
    #[inline]
    pub fn open(
        program: &'p mut lowir_program_h::Program,
        function: lowir_instruction_h::SymbolId,
    ) -> Self {
        let detail = program.symbols[function as usize].detail as usize;
        let body = program.functions[detail].body.take();
        assert!(body.is_some(), "function definition body");
        Self {
            program,
            body,
            detail,
            function,
        }
    }

    /// The builder of the original constructor, over the detached body.
    #[inline]
    pub fn builder(&mut self) -> Result<lowir_builder_h::FunctionBuilder<'_>, BadAlloc> {
        let body = self.body.as_mut().must().get_mut();
        lowir_builder_h::FunctionBuilder::on_program_and_body(self.program, body, self.function)
    }
}

impl Drop for DetachedFunctionBody<'_> {
    fn drop(&mut self) {
        self.program.functions[self.detail]
            .body
            .reset(self.body.take());
    }
}

use crate::{compat::nullable_owned::NullableOwned, lowir_instruction_h::*, lowir_program_h::*};
/// Call-boundary metadata, disjoint from an exclusively borrowed body.
/// Only immutable table queries are available while the body is on loan.
pub struct CallBoundaryTables<'a>(&'a Program);

impl<'a> CallBoundaryTables<'a> {
    #[inline(always)]
    pub fn call_signature(&self, inst: &Instruction) -> Option<&'a Signature> {
        self.0.call_signature(inst)
    }

    #[inline(always)]
    pub fn indexed_call_signature(&self, inst: &Instruction) -> Option<(usize, &'a Signature)> {
        self.0.indexed_call_signature(inst)
    }

    #[inline(always)]
    pub fn parameters(&self) -> &'a [Parameter] {
        self.0.parameters.as_vec()
    }

    #[inline(always)]
    pub fn signatures(&self) -> &'a [Signature] {
        self.0.signatures.as_vec()
    }
}

impl Program {
    /// Temporarily detach one owned body beside read-only call metadata and
    /// unconditionally restore it on exit or unwind.
    #[inline(always)]
    pub fn with_body_and_call_boundaries<E>(
        &mut self,
        detail: u32,
        f: impl FnOnce(SignatureId, &mut FunctionBody, CallBoundaryTables<'_>) -> Result<(), E>,
    ) -> Result<bool, E> {
        let d = detail as usize;
        if self.functions[d].body.is_null() {
            return Ok(false);
        }
        let signature = self.functions[d].signature;
        struct RestoreBody<'p> {
            program: &'p mut Program,
            detail: usize,
            owner: NullableOwned<FunctionBody>,
        }
        impl Drop for RestoreBody<'_> {
            fn drop(&mut self) {
                self.program.functions[self.detail].body = std::mem::take(&mut self.owner);
            }
        }
        let owner = std::mem::take(&mut self.functions[d].body);
        let mut guard = RestoreBody {
            program: self,
            detail: d,
            owner,
        };
        let body = guard.owner.get_mut().expect("live function body");
        f(signature, body, CallBoundaryTables(guard.program))?;
        Ok(true)
    }
}
