//! Translation of dev/src/lowir/builder.h.
#![forbid(unsafe_code)]

use super::lowir_builder_cpp::integer_literal;
use super::lowir_instruction_h::*;
use super::lowir_name_table_h::{NameId, NameTable};
use super::lowir_program_h::{FunctionBody, Parameter, Program, Signature};
use super::lowir_types_h::{TypeKind, ValueKind};
use crate::compat::{
    BadAlloc, lent::Lent, node::Must as _, nullable_owned::NullableOwned, owned::Owned, vector,
};
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};

/// Most operations edit only the body. A text parse can use those operations
/// without carrying a Program observer or reaching any Program-only method.
pub type BodyBuilder<'a> = FunctionBuilder<'a, ()>;

/// Detached owner of one `FunctionBody` together with its `Program::functions`
/// detail index, allowing safe body construction while `Program` is borrowed
/// or mutated independently.
pub struct BodyOwner {
    body: NullableOwned<FunctionBody>,
    detail: usize,
}

impl BodyOwner {
    #[inline(always)]
    pub fn new(body: Owned<FunctionBody>, detail: usize) -> Self {
        let mut slot = NullableOwned::default();
        slot.reset(Some(body));
        Self { body: slot, detail }
    }

    #[inline(always)]
    pub fn detail(&self) -> usize {
        self.detail
    }

    #[inline(always)]
    pub fn take(&mut self) -> Owned<FunctionBody> {
        self.body.take().must()
    }

    #[inline(always)]
    pub fn try_take(&mut self) -> Option<Owned<FunctionBody>> {
        self.body.take()
    }

    #[inline(always)]
    pub fn put(&mut self, body: Owned<FunctionBody>) {
        self.body.reset(Some(body));
    }

    #[inline(always)]
    pub fn is_present(&self) -> bool {
        !self.body.is_null()
    }
}

impl Deref for BodyOwner {
    type Target = FunctionBody;

    #[inline(always)]
    fn deref(&self) -> &FunctionBody {
        self.body.get().must()
    }
}

impl DerefMut for BodyOwner {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut FunctionBody {
        self.body.get_mut().must()
    }
}

/// Standalone body builder that temporarily owns a `FunctionBody` detached
/// from `Program::functions[detail].body`.
pub type OwnedBodyBuilder = FunctionBuilder<'static, (), BodyOwner>;

pub struct FunctionBuilder<'a, Context = Lent<'a, Program>, Body = Lent<'a, FunctionBody>> {
    pub(super) construction_error_: &'static std::ffi::CStr,
    // Private: only the typed entry binds a Program and its selected body.
    program_: Context,
    pub(super) body_: Body,
    pub(super) insertion_: BlockId,
    pub(super) current_: DebugLocation,
    pub(super) current_index_: u32,
    _loan: PhantomData<&'a ()>,
}

impl<'a> FunctionBuilder<'a> {
    pub fn on_program_and_body(
        program: &'a mut Program,
        body: &'a mut FunctionBody,
        symbol: super::lowir_instruction_h::SymbolId,
    ) -> Result<Self, BadAlloc> {
        let detail = program.symbols[symbol as usize].detail;
        let signature = program.functions[detail as usize].signature;
        let mut builder = Self::over_body(Lent::from_mut(program), Lent::from_mut(body));
        crate::compat::cpp_try!(Self::prepare_body(
            &mut builder.body_,
            &builder.program_,
            signature,
        ));
        Ok(builder)
    }

    pub fn construction_error(&self) -> &'static std::ffi::CStr {
        self.construction_error_
    }
    // Raw observers preserve the C++ reference identities without keeping a
    // Rust borrow across independent program/body demands.
    pub fn program(&mut self) -> *mut Program {
        self.program_.as_ptr()
    }
    #[inline(always)]
    pub(crate) fn program_ref(&self) -> &Program {
        &self.program_
    }
    /// Intern through the builder without lending the replaceable name owner.
    pub fn intern_name(&mut self, text: &[u8]) -> Result<NameId, BadAlloc> {
        self.program_.names.intern_bytes(text)
    }
    /// Signature construction borrows only these tables, not the body
    /// owner or the enclosing program.
    pub(super) fn signature_tables(
        &mut self,
    ) -> (&mut NameTable, &mut Vec<Parameter>, &mut Vec<Signature>) {
        let program = &mut *self.program_;
        (
            &mut program.names,
            &mut program.parameters,
            &mut program.signatures,
        )
    }
}

impl<'a> BodyBuilder<'a> {
    pub(super) fn on_body(body: &'a mut FunctionBody) -> Self {
        Self::over_body((), Lent::from_mut(body))
    }
}

impl OwnedBodyBuilder {
    /// Empty detached builder holding no `FunctionBody` (`is_attached() == true`).
    #[inline]
    pub fn empty() -> Self {
        Self::over_body(
            (),
            BodyOwner {
                body: NullableOwned::default(),
                detail: 0,
            },
        )
    }

    /// Detach `symbol`'s body from `program` (allocating a default body if
    /// absent, preserving C++ allocation order), prepare it for building, and
    /// return an owning builder. On `prepare_body` allocation failure, restores
    /// the body to `program.functions[detail].body`.
    pub fn open(program: &mut Program, symbol: SymbolId) -> Result<Self, BadAlloc> {
        let detail = program.symbols[symbol as usize].detail as usize;
        let signature = program.functions[detail].signature;
        let mut body = match program.functions[detail].body.take() {
            Some(body) => body,
            None => crate::compat::cpp_try!(Owned::try_new_with(|| Ok::<_, BadAlloc>(
                FunctionBody::default()
            ))),
        };
        if let Err(error) = Self::prepare_body(body.get_mut(), program, signature) {
            std::hint::cold_path();
            program.functions[detail].body.reset(Some(body));
            return Err(error);
        }
        Ok(Self::over_body((), BodyOwner::new(body, detail)))
    }

    #[inline(always)]
    pub fn detail(&self) -> usize {
        self.body_.detail()
    }

    /// Move the owned body back into `program.functions[self.detail()].body`
    /// if currently detached. Idempotent when already attached.
    #[inline]
    pub fn reattach_to(&mut self, program: &mut Program) {
        if let Some(body) = self.body_.try_take() {
            program.functions[self.body_.detail()]
                .body
                .reset(Some(body));
        }
    }

    /// Reclaim the owned body from `program.functions[self.detail()].body`.
    #[inline]
    pub fn detach_from(&mut self, program: &mut Program) {
        let body = program.functions[self.body_.detail()].body.take().must();
        self.body_.put(body);
    }

    /// Transfer ownership of the detached body out of this builder, if present.
    #[inline(always)]
    pub fn take_body(&mut self) -> Option<Owned<FunctionBody>> {
        self.body_.try_take()
    }

    /// Restore ownership of a detached body into this builder.
    #[inline(always)]
    pub fn put_body(&mut self, body: Owned<FunctionBody>) {
        self.body_.put(body);
    }

    /// True when the body is not currently held by this builder (e.g., it has
    /// been reattached to `Program`).
    #[inline(always)]
    pub fn is_attached(&self) -> bool {
        !self.body_.is_present()
    }

    /// Consume the builder and move its body back into `program`, if present.
    #[inline]
    pub fn into_attached(mut self, program: &mut Program) {
        self.reattach_to(program);
    }

    /// Temporarily reattach the body to `program` for `f` (e.g., analyses that
    /// inspect `program.functions[detail].body`), then detach it again if it
    /// was detached before the call.
    #[inline]
    pub fn with_attached<R>(
        &mut self,
        program: &mut Program,
        f: impl FnOnce(&mut Program) -> R,
    ) -> R {
        let was_detached = self.body_.is_present();
        if was_detached {
            self.reattach_to(program);
        }
        let result = f(program);
        if was_detached {
            self.detach_from(program);
        }
        result
    }

    /// Temporarily pair this detached body with an exclusive `program` borrow
    /// as a `&mut FunctionBuilder`, syncing cursor state before and after `f`.
    #[inline]
    pub fn with_program_builder<'b, R>(
        &'b mut self,
        program: &'b mut Program,
        f: impl FnOnce(&mut FunctionBuilder<'b>) -> R,
    ) -> R {
        let mut temp = FunctionBuilder {
            construction_error_: self.construction_error_,
            program_: Lent::from_mut(program),
            body_: Lent::from_mut(&mut *self.body_),
            insertion_: self.insertion_,
            current_: self.current_,
            current_index_: self.current_index_,
            _loan: PhantomData,
        };
        let result = f(&mut temp);
        self.construction_error_ = temp.construction_error_;
        self.insertion_ = temp.insertion_;
        self.current_ = temp.current_;
        self.current_index_ = temp.current_index_;
        result
    }
}

impl<'a, Context> FunctionBuilder<'a, Context, Lent<'a, FunctionBody>> {
    pub fn body(&mut self) -> *mut FunctionBody {
        self.body_.as_ptr()
    }
}

impl<'a, Context, Body> FunctionBuilder<'a, Context, Body> {
    fn over_body(program: Context, body: Body) -> Self {
        Self {
            construction_error_: c"",
            program_: program,
            body_: body,
            insertion_: kNoId,
            current_: DebugLocation {
                file: 0,
                line: 0,
                column: 0,
                scope: 0,
            },
            current_index_: 0,
            _loan: PhantomData,
        }
    }
}

impl<'a, Context, Body: DerefMut<Target = FunctionBody>> FunctionBuilder<'a, Context, Body> {
    /// Lend the body only for this demand. Edits must end this borrow first.
    #[inline(always)]
    pub fn body_ref(&self) -> &FunctionBody {
        &self.body_
    }
    #[inline(always)]
    pub fn body_mut(&mut self) -> &mut FunctionBody {
        &mut self.body_
    }
    pub fn parameter(&self, index: u32) -> TempId {
        index
    }
    pub fn place_block(&mut self, block: BlockId) -> Result<(), BadAlloc> {
        vector::push(&mut self.body_.layout, block)
    }
    pub fn set_insertion_block(&mut self, block: BlockId) {
        self.insertion_ = block;
    }
    pub fn insertion_block(&self) -> BlockId {
        self.insertion_
    }
    pub fn integer(&mut self, value: i64) -> Result<Value, BadAlloc> {
        self.literal(ValueKind::Integer, TypeKind::Void, integer_literal(value))
    }
    pub fn last_instruction(&self, block: BlockId) -> InstId {
        self.body_.blocks[block as usize].last
    }
    pub fn set_current_location(&mut self, location: DebugLocation) {
        if location.file != self.current_.file
            || location.line != self.current_.line
            || location.column != self.current_.column
            || location.scope != self.current_.scope
        {
            self.current_ = location;
            self.current_index_ = 0;
        }
    }
    pub fn current_location(&self) -> DebugLocation {
        self.current_
    }
}

// The inherited virtual BodyConstruction destructor is empty. Borrowed builder
// modes own no body, program or other resource; OwnedBodyBuilder releases its
// detached BodyOwner if dropped before reattaching to Program.

#[cfg(test)]
mod tests {
    use super::{BodyOwner, FunctionBuilder, OwnedBodyBuilder};
    use crate::lowir_builder_cpp::make_instruction;
    use crate::lowir_instruction_h::{DebugLocation, Value, kNoId};
    use crate::lowir_local_kinds_h::{BlockKind, SlotKind};
    use crate::lowir_program_h::{Parameter, Program, Signature, SymbolKind};
    use crate::lowir_types_h::{BinaryOp, Opcode, Type, TypeKind};

    fn make_test_program(with_body: bool) -> (Program, u32) {
        let mut program = Program::new().unwrap();
        let fn_name = program.names.intern_bytes(b"f").unwrap();
        let param_name = program.names.intern_bytes(b"x").unwrap();
        let symbol = program.symbol_for(fn_name).unwrap();
        program.parameters.push(Parameter {
            metadata: Default::default(),
            name: param_name,
            r#type: Type::scalar(TypeKind::I64),
        });
        let sig = Program::append_signature(
            &mut program.signatures,
            &Signature {
                first_parameter: 0,
                parameter_count: 1,
                result: Type::scalar(TypeKind::I64),
                boundary: Default::default(),
            },
        )
        .unwrap();
        program
            .declare_function(symbol, SymbolKind::FunctionDefinition, sig)
            .unwrap();
        if !with_body {
            let detail = program.symbols[symbol as usize].detail as usize;
            program.functions[detail].body.reset(None);
        }
        (program, symbol)
    }

    #[test]
    fn owned_body_builder_size_matches_function_builder() {
        assert_eq!(
            std::mem::size_of::<OwnedBodyBuilder>(),
            std::mem::size_of::<FunctionBuilder<'static>>()
        );
        assert_eq!(std::mem::size_of::<BodyOwner>(), 16);
    }

    #[test]
    fn owned_body_builder_open_edit_and_reattach() {
        for with_body in [true, false] {
            let (mut program, symbol) = make_test_program(with_body);
            let detail = program.symbols[symbol as usize].detail as usize;
            let mut builder = OwnedBodyBuilder::open(&mut program, symbol).unwrap();
            assert_eq!(builder.detail(), detail);
            assert!(!builder.is_attached());
            assert!(program.functions[detail].body.is_null());
            assert_eq!(builder.body_ref().parameter_count, 1);
            assert_eq!(builder.body_ref().temps.len(), 1);

            let entry = builder.add_block(0, BlockKind::Plain).unwrap();
            builder.place_block(entry).unwrap();
            builder.set_insertion_block(entry);
            assert_eq!(builder.insertion_block(), entry);

            let loc = DebugLocation {
                file: 1,
                line: 10,
                column: 2,
                scope: 0,
            };
            builder.set_current_location(loc);
            assert_eq!(builder.current_location().line, 10);

            let slot = builder
                .add_slot(0, Type::scalar(TypeKind::I64), SlotKind::Plain, 0)
                .unwrap();
            let param = Value::temp(builder.parameter(0));
            let one = builder.integer(1).unwrap();
            let sum = builder
                .binary(BinaryOp::Add, Type::scalar(TypeKind::I64), param, one, 0)
                .unwrap();
            builder
                .store(
                    Type::scalar(TypeKind::I64),
                    Value::temp(sum),
                    Value::slot(slot),
                )
                .unwrap();
            let loaded = builder
                .load(Type::scalar(TypeKind::I64), Value::slot(slot), 0)
                .unwrap();
            let last_before_ret = builder.last_instruction(entry);
            let inserted = builder
                .insert_after(
                    entry,
                    last_before_ret,
                    make_instruction(Opcode::EhEnd, Type::scalar(TypeKind::Void)),
                )
                .unwrap();
            builder.set_location(inserted, loc).unwrap();
            builder
                .ret(Type::scalar(TypeKind::I64), Value::temp(loaded))
                .unwrap();

            // Temporarily attach so analyses reading program.functions[detail].body see it.
            let seen_insts = builder.with_attached(&mut program, |p| {
                p.functions[detail].body.get().unwrap().instructions.len()
            });
            assert_eq!(seen_insts, builder.body_ref().instructions.len());
            assert!(!builder.is_attached());
            assert!(program.functions[detail].body.is_null());

            // Temporarily pair with Program via with_program_builder and sync cursor state.
            let next_block = builder.with_program_builder(&mut program, |fb| {
                let name = fb.intern_name(b"exit").unwrap();
                let block = fb.add_block(name, BlockKind::Plain).unwrap();
                fb.set_insertion_block(block);
                block
            });
            assert_eq!(builder.insertion_block(), next_block);

            // Second call verifies borrow ended cleanly.
            let ptr_bytes = builder.with_program_builder(&mut program, |fb| {
                fb.program_ref().pointer_type().pointer_bytes()
            });
            assert_eq!(ptr_bytes, 8);

            // Exercise remaining body-editing methods on OwnedBodyBuilder.
            let cont_block = builder.add_block(0, BlockKind::Plain).unwrap();
            builder.place_block(cont_block).unwrap();
            let call_res = builder
                .call(
                    Type::scalar(TypeKind::I64),
                    Value::symbol(symbol),
                    &[param],
                    kNoId,
                    0,
                    0,
                )
                .unwrap();
            let cond = builder.integer(1).unwrap();
            builder.branch(cond, cont_block, next_block).unwrap();
            builder.set_insertion_block(cont_block);
            let manual_temp = builder.add_temp(0).unwrap();
            let nop_val = builder
                .append(make_instruction(Opcode::Copy, Type::scalar(TypeKind::I64)))
                .unwrap();
            builder.bind(manual_temp, Type::scalar(TypeKind::I64), nop_val);
            let _ = call_res;
            builder.jump(next_block).unwrap();

            // Take / put round-trip.
            let owned = builder.take_body().unwrap();
            assert!(builder.is_attached());
            builder.put_body(owned);
            assert!(!builder.is_attached());

            // Reattach (idempotent), detach, then finish + into_attached.
            builder.reattach_to(&mut program);
            assert!(builder.is_attached());
            assert!(!program.functions[detail].body.is_null());
            builder.reattach_to(&mut program);
            assert!(!program.functions[detail].body.is_null());

            // with_attached when already attached preserves attached state.
            let already =
                builder.with_attached(&mut program, |p| !p.functions[detail].body.is_null());
            assert!(already);
            assert!(builder.is_attached());

            builder.detach_from(&mut program);
            assert!(!builder.is_attached());
            assert!(program.functions[detail].body.is_null());

            builder.finish();
            builder.into_attached(&mut program);
            let final_body = program.functions[detail].body.get().unwrap();
            assert_eq!(final_body.blocks.len(), 3);
            assert_eq!(final_body.slots.len(), 1);
            assert_ne!(final_body.blocks[entry as usize].last, kNoId);
        }
    }
}
