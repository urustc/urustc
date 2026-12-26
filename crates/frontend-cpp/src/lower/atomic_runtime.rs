use super::ast_expressions_h::CallExpr;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{
    AddressPath, AtomicAccess, AtomicLoop, ConversionContext, FunctionLowering, Place, RValue,
};
use super::function_records_h::{Intrinsic, kAtomicRuntimeCall};
use super::fundamental_type_h::FundamentalType;
use super::ir_symbol_model_h::{CUM_NO, LLM_C, SBM_STRONG};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_model_h::{BinaryOp, ComparePredicate, ConvertOp, data_alignment};
use super::lowir_program_h::{Parameter, Signature, SymbolKind};
use super::lowir_types_h::{
    MemoryOrder, Opcode, Type, TypeKind, UnaryOp, ValueKind, integer_bits, storage_bytes,
};
use super::program_lowering_h::{LoweringError, ProgramLowering};
use super::semantic_types_h::{Type as SemanticType, TypeKind as SemanticKind};
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::{is_inline_atomic_size, is_wasm};
use crate::compat::byte_string::ByteString;
use crate::compat::node::{Must as _, Node};
/// The memory order that the name of an atomic builtin implies.
fn sync_order(expr: Node<'_, CallExpr>) -> Option<MemoryOrder> {
    let implied = (expr.get().base_.facts.get().must().value() >> 8) as u8;
    implied.checked_sub(1).map(MemoryOrder)
}

impl ProgramLowering<'_> {
    pub fn atomic_runtime_function(&self, kind: Intrinsic) -> Result<u32, SymbolFailure> {
        let (name, parameters, result): (&[u8], &[u8], TypeKind) = match kind {
            Intrinsic::AtomicLoad => (b"__atomic_load", b"sppi", TypeKind::Void),
            Intrinsic::AtomicStore => (b"__atomic_store", b"sppi", TypeKind::Void),
            Intrinsic::AtomicExchange => (b"__atomic_exchange", b"spppi", TypeKind::Void),
            Intrinsic::AtomicCompareExchange => {
                (b"__atomic_compare_exchange", b"spppii", TypeKind::I1)
            }
            Intrinsic::AtomicIsLockFree => (b"__atomic_is_lock_free", b"sp", TypeKind::U8),
            _ => {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    0,
                    c"an atomic builtin without a generic runtime form",
                ))
                .into());
            }
        };
        let mut spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_generic_"));
        crate::compat::cpp_try!(spelling.append(&name[2..]));
        let object_name = crate::compat::cpp_try!(ByteString::from_bytes(name));
        let symbol = crate::compat::cpp_try!(
            self.external_symbol(object_name.as_bytes(), spelling.as_bytes(),)
        );
        drop(object_name);
        drop(spelling);
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            return Ok(symbol);
        }
        let mut signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: parameters.len() as u32,
            result: Type::scalar(TypeKind::Void),
            boundary: Default::default(),
        };
        for i in 0..signature.parameter_count {
            let argument_name = crate::compat::cpp_try!(self.argument_name(i));
            let parameter = Parameter {
                name: argument_name,
                r#type: if parameters[i as usize] == b'p' {
                    self.program_.pointer_type()
                } else {
                    Type::scalar(
                        if parameters[i as usize] == b's'
                            && self.program_.pointer_type().pointer_bytes() == 8
                        {
                            TypeKind::I64
                        } else {
                            TypeKind::I32
                        },
                    )
                },
                metadata: Default::default(),
            };
            crate::compat::cpp_try!(self.program_.push_parameter(parameter,));
        }
        signature.result = Type::scalar(result);
        signature.boundary.unwind = CUM_NO;
        let id = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        crate::compat::cpp_try!(self.program_.declare_function(
            symbol,
            SymbolKind::FunctionDeclaration,
            id,
        ));
        self.program_.set_symbol_linkage(symbol as usize, LLM_C);
        self.program_
            .set_symbol_binding(symbol as usize, SBM_STRONG);
        let object = crate::compat::cpp_try!(self.intern_bytes(name));
        self.program_.set_symbol_object(symbol as usize, object);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .declarations
                .set(self.counters_.declarations.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.declarations.get();
                counter.pre_increment();
                self.counters_.declarations.set(counter);
            }
        }
        Ok(symbol)
    }
}
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn atomic_runtime_call(
        &self,
        expr: Node<'u, CallExpr>,
        kind: Intrinsic,
    ) -> Result<RValue, EmissionFailure> {
        if !self.lowering_.host_objects()
            && !is_wasm(self.program_.target())
            && !self.lowering_.analyzer().c_source()
        {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                expr.base_.location,
                c"a generic atomic runtime call requires host object mode",
            ))
            .into());
        }
        let compare = kind == Intrinsic::AtomicCompareExchange;
        let operands = expr.get().arguments.as_nodes();
        let pointer = operands[0]
            .must()
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        if kind >= Intrinsic::AtomicAddFetch && kind <= Intrinsic::AtomicFetchNand {
            let elem = pointer.element_type().must();
            let ty = self.lowering_.storage_type(elem)?;
            let target = self
                .operand(operands[0].must(), ConversionContext::Argument)?
                .value;
            let input = self.operand(operands[1].must(), ConversionContext::Argument)?;
            let order = match sync_order(expr) {
                Some(order) => order,
                None => self.memory_order(operands[2].must(), None)?,
            };
            return self.atomic_update(
                kind,
                ty,
                (target, &input),
                order,
                expr.base_.location,
                Some(elem.unqualified_type()),
            );
        }
        let base = self.arguments_.len();
        let size = crate::compat::cpp_try!(
            self.lowering_
                .size_of(pointer.element_type().must(), expr.base_.location)
        );
        let size_type = Type::scalar(if self.program_.pointer_type().pointer_bytes() == 4 {
            TypeKind::I32
        } else {
            TypeKind::I64
        });
        let size = crate::compat::cpp_try!(self.integer(size_type, size));
        crate::compat::cpp_try!(self.arguments_.push(size.value));
        for i in 0..operands.len() {
            if compare && i == 3 {
                crate::compat::cpp_try!(self.discard(operands[i].must()));
            } else if i >= operands.len().wrapping_sub(if compare { 2 } else { 1 }) {
                let order = crate::compat::cpp_try!(self.memory_order(operands[i].must(), None));
                let order = crate::compat::cpp_try!(
                    self.integer(Type::scalar(TypeKind::I32), order.0 as u64)
                );
                crate::compat::cpp_try!(self.arguments_.push(order.value));
            } else {
                let operand = crate::compat::cpp_try!(
                    self.operand(operands[i].must(), ConversionContext::Argument)
                );
                crate::compat::cpp_try!(self.arguments_.push(operand.value));
            }
        }
        let ty = Type::scalar(if compare {
            TypeKind::I1
        } else {
            TypeKind::Void
        });
        let callee = crate::compat::cpp_try!(self.lowering_.atomic_runtime_function(kind));
        Ok(RValue {
            r#type: ty,
            value: crate::compat::cpp_try!(self.emit_call(
                ty,
                Value::symbol(callee),
                base,
                kNoId,
                false,
                false,
            )),
        })
    }

    #[inline(never)]
    pub(super) fn atomic_buffered(
        &self,
        expr: Node<'u, CallExpr>,
        kind: Intrinsic,
    ) -> Result<RValue, EmissionFailure> {
        if let Some(order) = sync_order(expr)
            && !self.initializes_atomic(expr, kind)
        {
            return self.sync_buffered(expr, kind, order);
        }
        let operands = expr.get().arguments.as_nodes();
        let address = |this: &Self, i: usize| {
            this.operand(operands[i].must(), ConversionContext::Argument)
                .map(|operand| operand.value)
        };
        let object_type = operands[0]
            .must()
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .element_type()
            .must();
        let value_type = object_type.unqualified_type();
        let value_storage = self.lowering_.storage_type(value_type)?;
        let atomic_storage = self.lowering_.storage_type(object_type)?;
        let size = storage_bytes(value_storage);
        let width = storage_bytes(atomic_storage);
        let padded = size != width;
        let target = address(self, 0)?;
        let location = expr.base_.location;
        let write_value = |this: &Self, i: usize, destination| {
            let source = operands[i].must();
            if value_type.kind == SemanticKind::Class {
                this.initialize_from(
                    source,
                    source.get().facts.get().must().conversion.borrow(),
                    destination,
                    location,
                )
            } else {
                let mut place: Place = crate::compat::zeroed::zeroed();
                place.storage = destination;
                let value = this.operand(source, ConversionContext::Argument)?;
                this.store(value_storage, &value, &place)
            }
        };
        if self.initializes_atomic(expr, kind) {
            // Clang's atomic_init initializes storage before it is shared.
            write_value(self, 1, target)?;
            self.clear_atomic_padding(target, size, width)?;
            return Ok(crate::compat::zeroed::zeroed());
        }
        let by_value = matches!(
            kind,
            Intrinsic::AtomicLoadN
                | Intrinsic::AtomicStoreN
                | Intrinsic::AtomicExchangeN
                | Intrinsic::AtomicCompareExchangeN
        );
        let reads = matches!(
            kind,
            Intrinsic::AtomicLoadN
                | Intrinsic::AtomicLoad
                | Intrinsic::AtomicExchangeN
                | Intrinsic::AtomicExchange
        );
        let writes = kind != Intrinsic::AtomicLoadN && kind != Intrinsic::AtomicLoad;
        let compare =
            kind == Intrinsic::AtomicCompareExchangeN || kind == Intrinsic::AtomicCompareExchange;
        let expected = if compare {
            address(self, 1)?
        } else {
            Value::none()
        };
        let input_index = if compare { 2 } else { 1 };
        let input = if writes && !by_value {
            address(self, input_index)?
        } else {
            Value::none()
        };
        let desired = if writes {
            let buffer = self.atomic_buffer(SlotKind::AtomicArg, atomic_storage)?;
            self.address_of(&buffer)?
        } else {
            Value::none()
        };
        if writes && by_value {
            write_value(self, input_index, desired)?;
        }
        let output = if reads && !by_value {
            address(self, if writes { 2 } else { 1 })?
        } else {
            Value::none()
        };
        let result = if reads {
            let buffer = self.atomic_buffer(SlotKind::AtomicResult, atomic_storage)?;
            self.address_of(&buffer)?
        } else {
            Value::none()
        };
        let staged_expected = if compare && padded {
            let buffer = self.atomic_buffer(SlotKind::AtomicExpected, atomic_storage)?;
            self.address_of(&buffer)?
        } else {
            expected
        };
        if compare {
            self.discard(operands[3].must())?;
        }
        let runtime = expr.get().base_.facts.get().must().value() & kAtomicRuntimeCall != 0;
        let mut dynamic_order: RValue = crate::compat::zeroed::zeroed();
        let order = self.memory_order(
            operands[operands.len() - if compare { 2 } else { 1 }].must(),
            if !runtime && !reads && !compare {
                Some(&mut dynamic_order)
            } else {
                None
            },
        )?;
        let failure = if compare {
            self.memory_order(operands[operands.len() - 1].must(), None)?
        } else {
            MemoryOrder::Relaxed
        };
        if writes {
            if !by_value {
                self.copy_bytes(input, desired, size, 1)?;
            }
            self.clear_atomic_padding(desired, size, width)?;
        }
        if compare && padded {
            self.copy_bytes(expected, staged_expected, size, 1)?;
            self.clear_atomic_padding(staged_expected, size, width)?;
        }

        let access = AtomicAccess {
            object: target,
            expected: staged_expected,
            desired,
            result,
            order,
            failure,
        };
        let success = self.emit_atomic_access(atomic_storage, &access, &dynamic_order, location)?;
        if compare && padded {
            // Only failure updates the caller's expected object, which has
            // room for the value bytes only.
            let failed = self.new_block(BlockKind::IfElse)?;
            let done = self.new_block(BlockKind::AtomicDone)?;
            self.branch(&success, done, failed)?;
            self.place(failed)?;
            self.copy_bytes(staged_expected, expected, size, 1)?;
            self.jump(done)?;
            self.place(done)?;
        }
        if !reads {
            return Ok(success);
        }
        if by_value {
            let mut view: Place = crate::compat::zeroed::zeroed();
            view.storage = result;
            let value = self.load(value_storage, &view)?;
            return self.normalize_bit_int(&value, value_type);
        }
        self.copy_bytes(result, output, size, 1)?;
        Ok(crate::compat::zeroed::zeroed())
    }

    /// Clang's `atomic_init`: the only store of a value without an order.
    fn initializes_atomic(&self, expr: Node<'u, CallExpr>, kind: Intrinsic) -> bool {
        kind == Intrinsic::AtomicStoreN && expr.get().arguments.len() == 2
    }

    /// A `__sync` builtin on an object that the runtime accesses. It takes
    /// its values by value and has one order for success and failure.
    fn sync_buffered(
        &self,
        expr: Node<'u, CallExpr>,
        kind: Intrinsic,
        order: MemoryOrder,
    ) -> Result<RValue, EmissionFailure> {
        let operands = expr.get().arguments.as_nodes();
        let target = self.operand(operands[0].must(), ConversionContext::Argument)?;
        let pointer = operands[0].must().get().facts.get().must().r#type.get();
        let object = pointer.must().unqualified_type().element_type().must();
        let storage = self.lowering_.storage_type(object)?;
        let compare =
            kind == Intrinsic::SyncBoolCompareSwap || kind == Intrinsic::SyncValCompareSwap;
        let staged = |slot: SlotKind, i: Option<usize>| -> Result<Place, EmissionFailure> {
            let place = self.atomic_buffer(slot, storage)?;
            let value = match i {
                Some(i) => self.operand(operands[i].must(), ConversionContext::Argument)?,
                None => self.integer(storage, 0)?,
            };
            self.store(storage, &value, &place)?;
            Ok(place)
        };
        let expected = if compare {
            Some(staged(SlotKind::AtomicExpected, Some(1))?)
        } else {
            None
        };
        // __sync_lock_release has no value and stores zero.
        let input = (operands.len() > 1).then_some(if compare { 2 } else { 1 });
        let desired = staged(SlotKind::AtomicArg, input)?;
        let result = if kind == Intrinsic::AtomicExchangeN {
            Some(self.atomic_buffer(SlotKind::AtomicResult, storage)?)
        } else {
            None
        };
        let address = |place: &Option<Place>| match place {
            Some(place) => self.address_of(place),
            None => Ok(Value::none()),
        };
        let access = AtomicAccess {
            object: target.value,
            expected: address(&expected)?,
            desired: self.address_of(&desired)?,
            result: address(&result)?,
            order,
            failure: order,
        };
        let none = crate::compat::zeroed::zeroed();
        let success = self.emit_atomic_access(storage, &access, &none, expr.base_.location)?;
        let previous = match kind {
            Intrinsic::SyncValCompareSwap => expected,
            _ => result,
        };
        let Some(previous) = previous else {
            return Ok(success);
        };
        let value = self.load(storage, &previous)?;
        self.normalize_bit_int(&value, object.unqualified_type())
    }

    fn emit_atomic_access(
        &self,
        storage: Type,
        access: &AtomicAccess,
        dynamic_order: &RValue,
        location: u32,
    ) -> Result<RValue, EmissionFailure> {
        let compare = access.expected.kind != ValueKind::None;
        let reads = access.result.kind != ValueKind::None;
        let writes = access.desired.kind != ValueKind::None;
        let width = storage_bytes(storage);
        let mut success: RValue = crate::compat::zeroed::zeroed();
        if !is_inline_atomic_size(width) {
            if !self.lowering_.analyzer().atomics_enabled() {
                return Err(LoweringError::new(
                    location,
                    c"a generic atomic runtime call with atomics disabled by -mno-atomics",
                )?
                .into());
            }
            if !self.lowering_.host_objects()
                && !is_wasm(self.program_.target())
                && !self.lowering_.analyzer().c_source()
            {
                return Err(LoweringError::new(
                    location,
                    c"a generic atomic runtime call requires host object mode",
                )?
                .into());
            }
            let i32 = Type::scalar(TypeKind::I32);
            let size_type = if self.program_.pointer_type().pointer_bytes() == 4 {
                i32
            } else {
                Type::scalar(TypeKind::I64)
            };
            let base = self.arguments_.len();
            let width = self.integer(size_type, width)?;
            self.arguments_.push(width.value)?;
            self.arguments_.push(access.object)?;
            if compare {
                self.arguments_.push(access.expected)?;
            }
            if writes {
                self.arguments_.push(access.desired)?;
            }
            if reads {
                self.arguments_.push(access.result)?;
            }
            let order = self.integer(i32, u64::from(access.order.0))?;
            self.arguments_.push(order.value)?;
            if compare {
                let failure = self.integer(i32, u64::from(access.failure.0))?;
                self.arguments_.push(failure.value)?;
            }
            let operation = if compare {
                Intrinsic::AtomicCompareExchange
            } else if !writes {
                Intrinsic::AtomicLoad
            } else if reads {
                Intrinsic::AtomicExchange
            } else {
                Intrinsic::AtomicStore
            };
            success.r#type = Type::scalar(if compare {
                TypeKind::I1
            } else {
                TypeKind::Void
            });
            let symbol = self.lowering_.atomic_runtime_function(operation)?;
            success.value = self.emit_call(
                success.r#type,
                Value::symbol(symbol),
                base,
                kNoId,
                false,
                false,
            )?;
        } else {
            let mut bits = Type::scalar(TypeKind::Void);
            if !Self::atomic_bits(storage, &mut bits) {
                return Err(LoweringError::new(
                    location,
                    c"an inline atomic object without an integer representation",
                )?
                .into());
            }
            let raw = |address| {
                let mut place: Place = crate::compat::zeroed::zeroed();
                place.storage = address;
                place.untyped = true;
                place
            };
            let value = if writes {
                self.load(bits, &raw(access.desired))?.value
            } else {
                Value::none()
            };
            let op = if compare {
                Opcode::AtomicCompareExchange
            } else if !writes {
                Opcode::AtomicLoad
            } else if reads {
                Opcode::AtomicExchange
            } else {
                Opcode::AtomicStore
            };
            let mut inst = make_instruction(op, bits);
            inst.order = access.order;
            if compare {
                inst.ops[0] = access.object;
                inst.ops[1] = access.expected;
                inst.ops[2] = value;
                inst.sub = access.failure.0;
                success.r#type = Type::scalar(TypeKind::I64);
                success.value = self.emit_value(inst, success.r#type)?;
            } else if reads {
                inst.ops[0] = access.object;
                inst.ops[1] = value;
                let result = RValue {
                    value: self.emit_value(inst, bits)?,
                    r#type: bits,
                };
                self.store(bits, &result, &raw(access.result))?;
            } else {
                inst.ops[0] = value;
                inst.ops[1] = access.object;
                self.emit_ordered(inst, dynamic_order)?;
            }
        }
        Ok(success)
    }

    pub(super) fn uses_atomic_buffer(storage: Type) -> bool {
        storage.is_object() || !is_inline_atomic_size(storage_bytes(storage))
    }

    fn atomic_buffer(&self, kind: SlotKind, storage: Type) -> Result<Place, EmissionFailure> {
        let mut buffer: Place = crate::compat::zeroed::zeroed();
        buffer.storage = Value::slot(self.generated_slot(kind, storage)?);
        buffer.untyped = true;
        Ok(buffer)
    }

    fn clear_atomic_padding(
        &self,
        object: Value,
        size: u64,
        width: u64,
    ) -> Result<(), EmissionFailure> {
        if size < width {
            let padding = self.field_address(object, size)?;
            self.zero_bytes(padding, width - size, 1)?;
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn initialize_c_atomic_padding(
        &self,
        ty: &'u SemanticType,
        path: &AddressPath,
    ) -> Result<(), EmissionFailure> {
        if !self.lowering_.analyzer().c_source() {
            return Ok(());
        }
        let size = storage_bytes(self.lowering_.storage_type(ty.unqualified_type())?);
        let width = storage_bytes(self.lowering_.storage_type(ty)?);
        if size < width {
            let address = self.path_address(path)?;
            self.clear_atomic_padding(address, size, width)?;
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn read_c_atomic_value(
        &self,
        ty: &'u SemanticType,
        storage: Type,
        place: &Place,
        location: u32,
    ) -> Result<RValue, EmissionFailure> {
        let value_storage = self.lowering_.storage_type(ty.unqualified_type())?;
        let mut result: Place = crate::compat::zeroed::zeroed();
        let buffer = self.atomic_buffer(SlotKind::AtomicResult, storage)?;
        result.storage = self.address_of(&buffer)?;
        result.untyped = true;
        let access = AtomicAccess {
            object: self.address_of(place)?,
            result: result.storage,
            ..Default::default()
        };
        self.emit_atomic_access(storage, &access, &crate::compat::zeroed::zeroed(), location)?;
        let value = self.load(value_storage, &result)?;
        self.normalize_bit_int(&value, ty)
    }

    #[inline(never)]
    pub(super) fn write_c_atomic_value(
        &self,
        storage: Type,
        value: &RValue,
        place: &Place,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let mut desired: Place = crate::compat::zeroed::zeroed();
        let buffer = self.atomic_buffer(SlotKind::AtomicArg, storage)?;
        desired.storage = self.address_of(&buffer)?;
        desired.untyped = true;
        self.store(value.r#type, value, &desired)?;
        self.clear_atomic_padding(
            desired.storage,
            storage_bytes(value.r#type),
            storage_bytes(storage),
        )?;
        let access = AtomicAccess {
            object: self.address_of(place)?,
            desired: desired.storage,
            ..Default::default()
        };
        self.emit_atomic_access(storage, &access, &crate::compat::zeroed::zeroed(), location)?;
        Ok(())
    }

    pub(super) fn store_initializer(
        &self,
        ty: Type,
        value: &RValue,
        place: &Place,
    ) -> Result<(), EmissionFailure> {
        if place.is_atomic && ty.kind() == TypeKind::I128 && self.lowering_.analyzer().c_source() {
            let mut initial = *place;
            initial.is_atomic = false;
            return self.store(ty, value, &initial);
        }
        self.store(ty, value, place)
    }

    #[inline(never)]
    pub(super) fn atomic_lock_free(
        &self,
        expr: Node<'u, CallExpr>,
    ) -> Result<RValue, EmissionFailure> {
        use super::target_model_h::{inline_atomic_max_bytes, is_darwin, is_wasm};

        let boolean = Type::scalar(TypeKind::U8);
        let pointer_type = self.program_.pointer_type();
        let args = expr.get().arguments.as_nodes();
        let size = self.operand(args[0].must(), ConversionContext::Argument)?;
        let pointer = if args.len() == 2 {
            self.operand(args[1].must(), ConversionContext::Argument)?
        } else {
            self.integer(pointer_type, 0)?
        };
        if (expr.get().base_.facts.get().must().value() >> 8) != 0 {
            return Ok(self.integer(boolean, 0)?);
        }
        if !is_wasm(self.program_.target()) && !is_darwin(self.program_.target()) {
            let base = self.arguments_.len();
            self.arguments_.push(size.value)?;
            self.arguments_.push(pointer.value)?;
            let symbol = self
                .lowering_
                .atomic_runtime_function(Intrinsic::AtomicIsLockFree)?;
            return Ok(RValue {
                value: self.emit_call(boolean, Value::symbol(symbol), base, kNoId, false, false)?,
                r#type: boolean,
            });
        }
        let ty = size.r#type;
        let one = self.integer(ty, 1)?;
        let mask = self.binary(BinaryOp::Sub, ty, &size, &one, 0)?;
        let limit = self.integer(ty, u64::from(inline_atomic_max_bytes))?;
        let in_range = self.compare(ComparePredicate::Ult, ty, &mask, &limit)?;
        let pointer_bits = self.copy(ty, &pointer)?;
        let alignment_bits = self.binary(BinaryOp::Or, ty, &size, &pointer_bits, 0)?;
        let low_bits = self.binary(BinaryOp::And, ty, &alignment_bits, &mask, 0)?;
        let zero = self.integer(ty, 0)?;
        let aligned_power = self.compare(ComparePredicate::Eq, ty, &low_bits, &zero)?;
        let valid = self.binary(BinaryOp::And, in_range.r#type, &in_range, &aligned_power, 0)?;
        self.convert_op(ConvertOp::Trunc, boolean, &valid)
    }

    pub fn atomic_step(&self, place: &Place, ty: &'u SemanticType, storage: Type) -> bool {
        let value = ty.unqualified_type();
        place.is_atomic
            && storage.is_integer()
            && !(value.kind == SemanticKind::Fundamental
                && value.fundamental == FundamentalType::Bool)
            && (value.kind != SemanticKind::BitInt
                || value.bound == u64::from(integer_bits(storage.kind())))
            && (storage.kind() != TypeKind::I128 || !self.lowering_.analyzer().c_source())
    }

    pub fn atomic_bits(storage: Type, bits: &mut Type) -> bool {
        let size = match storage.kind() {
            TypeKind::F32 => 4,
            TypeKind::F64 => 8,
            TypeKind::Ptr => storage.pointer_bytes().into(),
            TypeKind::F80 => 16,
            TypeKind::Obj => storage.bytes(),
            _ => {
                *bits = storage;
                return storage.is_integer();
            }
        };
        if size != 1 && size != 2 && size != 4 && size != 8 && size != 16 {
            return false;
        }
        *bits = Type::scalar(if size == 1 {
            TypeKind::I8
        } else if size == 2 {
            TypeKind::I16
        } else if size == 4 {
            TypeKind::I32
        } else if size == 8 {
            TypeKind::I64
        } else {
            TypeKind::I128
        });
        true
    }

    pub(super) fn prepare_atomic_loop(&self, storage: Type, state: &mut AtomicLoop) -> bool {
        state.runtime =
            !is_inline_atomic_size(storage_bytes(storage)) && self.lowering_.analyzer().c_source();
        if !state.runtime {
            return Self::atomic_bits(storage, &mut state.bits);
        }
        state.bits = storage;
        true
    }

    #[inline(never)]
    pub(super) fn begin_atomic_loop(
        &self,
        object: &Place,
        storage: Type,
        state: &mut AtomicLoop,
        location: u32,
    ) -> Result<RValue, EmissionFailure> {
        state.expected = self.generated_slot(SlotKind::AtomicExpected, state.bits)?;
        let mut expected: Place = crate::compat::zeroed::zeroed();
        expected.storage = Value::slot(state.expected);
        if state.runtime {
            state.object_address = self.address_of(object)?;
            state.expected_address = self.address_of(&expected)?;
            let buffer = self.atomic_buffer(SlotKind::AtomicArg, storage)?;
            state.desired_address = self.address_of(&buffer)?;
            let access = AtomicAccess {
                object: state.object_address,
                result: state.expected_address,
                order: MemoryOrder::Relaxed,
                ..Default::default()
            };
            self.emit_atomic_access(storage, &access, &crate::compat::zeroed::zeroed(), location)?;
        } else {
            let mut first = make_instruction(Opcode::AtomicLoad, state.bits);
            first.ops[0] = object.storage;
            first.order = MemoryOrder::Relaxed;
            let seen = RValue {
                value: self.emit_value(first, state.bits)?,
                r#type: state.bits,
            };
            self.store(state.bits, &seen, &expected)?;
        }
        state.retry = self.new_block(BlockKind::AtomicRetry)?;
        self.jump(state.retry)?;
        self.place(state.retry)?;
        if storage == state.bits {
            let loaded = self.load(storage, &expected)?;
            return if object.bit_int_width != 0 {
                self.normalize_bit_int_width(
                    &loaded,
                    u32::from(object.bit_int_width),
                    object.bit_int_signed,
                )
            } else {
                Ok(loaded)
            };
        }
        if storage.kind() == TypeKind::Ptr {
            let raw = self.load(state.bits, &expected)?;
            return self.copy(storage, &raw);
        }
        let mut view: Place = crate::compat::zeroed::zeroed();
        view.storage = self.address_of(&expected)?;
        self.load(storage, &view)
    }

    #[inline(never)]
    pub(super) fn end_atomic_loop(
        &self,
        object: &Place,
        storage: Type,
        state: &AtomicLoop,
        updated: &RValue,
        location: u32,
        order: MemoryOrder,
    ) -> Result<(), EmissionFailure> {
        let failure = if order == MemoryOrder::Release {
            MemoryOrder::Relaxed
        } else if order == MemoryOrder::AcqRel {
            MemoryOrder::Acquire
        } else {
            order
        };
        let exchanged = if state.runtime {
            let mut desired: Place = crate::compat::zeroed::zeroed();
            desired.storage = state.desired_address;
            desired.untyped = true;
            if storage.kind() == TypeKind::F80 {
                self.copy_bytes(
                    state.expected_address,
                    desired.storage,
                    storage_bytes(storage),
                    u64::from(data_alignment(storage)),
                )?;
            }
            self.store(storage, updated, &desired)?;
            let access = AtomicAccess {
                object: state.object_address,
                expected: state.expected_address,
                desired: desired.storage,
                order,
                failure,
                ..Default::default()
            };
            self.emit_atomic_access(storage, &access, &crate::compat::zeroed::zeroed(), location)?
        } else {
            let mut expected: Place = crate::compat::zeroed::zeroed();
            expected.storage = Value::slot(state.expected);
            let mut desired = *updated;
            if storage.kind() == TypeKind::Ptr {
                desired = self.copy(state.bits, updated)?;
            } else if storage != state.bits {
                let mut fresh: Place = crate::compat::zeroed::zeroed();
                fresh.storage =
                    Value::slot(self.generated_slot(SlotKind::AtomicExpected, state.bits)?);
                let old = self.load(state.bits, &expected)?;
                self.store(state.bits, &old, &fresh)?;
                let mut view: Place = crate::compat::zeroed::zeroed();
                view.storage = self.address_of(&fresh)?;
                self.store(storage, updated, &view)?;
                desired = self.load(state.bits, &fresh)?;
            }
            let mut exchange = make_instruction(Opcode::AtomicCompareExchange, state.bits);
            exchange.ops[0] = object.storage;
            exchange.ops[1] = self.address_of(&expected)?;
            exchange.ops[2] = desired.value;
            exchange.order = order;
            exchange.sub = failure.0;
            let ty = Type::scalar(TypeKind::I64);
            RValue {
                r#type: ty,
                value: self.emit_value(exchange, ty)?,
            }
        };
        let done = self.new_block(BlockKind::AtomicDone)?;
        self.branch(&exchanged, done, state.retry)?;
        self.place(done)
    }

    #[inline(never)]
    pub(super) fn atomic_update(
        &self,
        kind: Intrinsic,
        ty: Type,
        (target, value): (Value, &RValue),
        order: MemoryOrder,
        location: u32,
        value_type: Option<&'u SemanticType>,
    ) -> Result<RValue, EmissionFailure> {
        let fetch_first = kind >= Intrinsic::AtomicFetchAdd;
        let op = if fetch_first {
            Intrinsic(kind.0 - (Intrinsic::AtomicFetchAdd.0 - Intrinsic::AtomicAddFetch.0))
        } else {
            kind
        };
        let runtime = ty.kind() == TypeKind::I128;
        let partial = value_type.is_some_and(|v| {
            v.kind == SemanticKind::BitInt && v.bound != u64::from(integer_bits(ty.kind()))
        });
        if !runtime
            && !partial
            && (op == Intrinsic::AtomicAddFetch || op == Intrinsic::AtomicSubFetch)
        {
            let delta = if op == Intrinsic::AtomicAddFetch {
                *value
            } else {
                self.unary(UnaryOp::Neg, value)?
            };
            let mut inst = make_instruction(Opcode::AtomicAddFetch, ty);
            inst.ops[0] = target;
            inst.ops[1] = delta.value;
            inst.order = order;
            let updated = RValue {
                value: self.emit_value(inst, ty)?,
                r#type: ty,
            };
            return if fetch_first {
                self.binary(BinaryOp::Sub, ty, &updated, &delta, 0)
            } else {
                Ok(updated)
            };
        }
        let mut object: Place = crate::compat::zeroed::zeroed();
        object.storage = target;
        if partial {
            Self::qualify(&mut object, value_type.must());
        }
        let mut state = AtomicLoop {
            bits: ty,
            expected: 0,
            retry: 0,
            runtime,
            object_address: Value::none(),
            expected_address: Value::none(),
            desired_address: Value::none(),
        };
        let previous = self.begin_atomic_loop(&object, ty, &mut state, location)?;
        let operation = match op {
            Intrinsic::AtomicAddFetch => BinaryOp::Add,
            Intrinsic::AtomicSubFetch => BinaryOp::Sub,
            Intrinsic::AtomicOrFetch => BinaryOp::Or,
            Intrinsic::AtomicXorFetch => BinaryOp::Xor,
            _ => BinaryOp::And,
        };
        let mut updated = self.binary(operation, ty, &previous, value, 0)?;
        if op == Intrinsic::AtomicNandFetch {
            updated = self.unary(UnaryOp::BitNot, &updated)?;
        }
        if partial {
            updated = self.normalize_bit_int(&updated, value_type.must())?;
        }
        self.end_atomic_loop(&object, ty, &state, &updated, location, order)?;
        Ok(if fetch_first { previous } else { updated })
    }
}
