//! Translation of dev/src/native/link/routine_builder.cpp.
use super::ir_symbol_model_h::*;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_builder_h::BodyBuilder;
use super::lowir_instruction_h::*;
use super::lowir_literals_h::float_literal;
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::routine_builder_h::{DataWord, Kind, RoutineBuilder, RuntimeProgram, RuntimeRoutine};
use crate::compat::{BadAlloc, long_double::LongDouble, vector};

impl RuntimeProgram<'_> {
    pub fn name(&mut self, spelling: &[u8]) -> Result<NameId, BadAlloc> {
        let length = spelling
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(spelling.len()) as u32;
        self.program_.intern_name(&spelling[..length as usize])
    }
    pub fn defined(&mut self, spelling: &[u8]) -> Result<bool, BadAlloc> {
        let name = crate::compat::cpp_try!(self.name(spelling));
        let program = &*self.program_;
        let symbol = program.find_symbol(name);
        if symbol == kNoId {
            return Ok(false);
        }
        let kind = program.symbols[symbol as usize].kind;
        Ok(kind == SymbolKind::FunctionDefinition || kind == SymbolKind::GlobalDefinition)
    }
    pub fn signature(
        &mut self,
        result: Kind,
        parameters: &[Kind],
    ) -> Result<SignatureId, BadAlloc> {
        let program = &mut *self.program_;
        let signature = Signature {
            first_parameter: program.parameters.len() as u32,
            parameter_count: parameters.len() as u32,
            result: Type::scalar(result),
            boundary: BoundaryMetadata::default(),
        };
        for &kind in parameters {
            let parameter = Parameter {
                name: 0,
                r#type: Type::scalar(kind),
                metadata: ParameterMetadata {
                    pass: PPM_DIRECT,
                    alias: PALM_DEFAULT,
                    object_bytes: 0,
                    ..ParameterMetadata::default()
                },
            };
            crate::compat::cpp_try!(vector::push(&mut program.parameters, parameter));
        }
        program.add_signature(&signature)
    }
    pub fn function(
        &mut self,
        spelling: &[u8],
        signature: SignatureId,
        define: bool,
    ) -> Result<SymbolId, BadAlloc> {
        let name = crate::compat::cpp_try!(self.name(spelling));
        let program = &mut *self.program_;
        let symbol = crate::compat::cpp_try!(program.symbol_for(name));
        if program.symbols[symbol as usize].kind == SymbolKind::Unresolved {
            crate::compat::cpp_try!(program.declare_function(
                symbol,
                if define {
                    SymbolKind::FunctionDefinition
                } else {
                    SymbolKind::FunctionDeclaration
                },
                signature,
            ));
            program.symbols[symbol as usize].metadata.facts.binding = SBM_STRONG;
            program.symbols[symbol as usize].metadata.facts.linkage = LLM_C;
        }
        Ok(symbol)
    }
    pub fn global(&mut self, spelling: &[u8], bytes: u64) -> Result<SymbolId, BadAlloc> {
        let name = crate::compat::cpp_try!(self.name(spelling));
        let program = &mut *self.program_;
        let symbol = crate::compat::cpp_try!(program.symbol_for(name));
        if program.symbols[symbol as usize].kind != SymbolKind::Unresolved {
            return Ok(symbol);
        }
        let mut global = zero_global();
        if bytes == 0 {
            global.init = GlobalInit::None;
            crate::compat::cpp_try!(program.declare_global(
                symbol,
                SymbolKind::GlobalDeclaration,
                &global,
            ));
        } else {
            let mut first = zero_item();
            first.kind = DataItemKind::Scalar;
            first.r#type = Type::scalar(TypeKind::I64);
            first.constant.kind = ValueKind::Integer;
            first.constant.bits = integer_literal(0);
            let mut rest = zero_item();
            rest.kind = DataItemKind::Zero;
            rest.amount = bytes.saturating_sub(8) as i64;
            global.init = GlobalInit::Data;
            global.first_item = program.data_items.len() as u32;
            crate::compat::cpp_try!(vector::push(&mut program.data_items, first));
            global.item_count = 1;
            if rest.amount != 0 {
                crate::compat::cpp_try!(vector::push(&mut program.data_items, rest));
                global.item_count = 2;
            }
            crate::compat::cpp_try!(program.declare_global(
                symbol,
                SymbolKind::GlobalDefinition,
                &global,
            ));
        }
        program.symbols[symbol as usize].metadata.facts.binding = SBM_STRONG;
        Ok(symbol)
    }
    pub fn words(&mut self, spelling: &[u8], items: &[DataWord]) -> Result<SymbolId, BadAlloc> {
        let name = crate::compat::cpp_try!(self.name(spelling));
        let program = &mut *self.program_;
        let symbol = crate::compat::cpp_try!(program.symbol_for(name));
        if program.symbols[symbol as usize].kind != SymbolKind::Unresolved {
            return Ok(symbol);
        }
        let mut global = zero_global();
        global.init = GlobalInit::Data;
        global.first_item = program.data_items.len() as u32;
        global.item_count = items.len() as u32;
        for word in items {
            let mut item = zero_item();
            if word.symbol != kNoId {
                item.kind = DataItemKind::Address;
                item.address = word.symbol;
                item.amount = word.value;
            } else {
                item.kind = DataItemKind::Scalar;
                item.r#type = Type::scalar(TypeKind::I64);
                item.constant.kind = ValueKind::Integer;
                item.constant.bits = integer_literal(word.value);
            }
            crate::compat::cpp_try!(vector::push(&mut program.data_items, item));
        }
        crate::compat::cpp_try!(program.declare_global(
            symbol,
            SymbolKind::GlobalDefinition,
            &global,
        ));
        program.symbols[symbol as usize].metadata.facts.binding = SBM_STRONG;
        program.symbols[symbol as usize].metadata.facts.storage = GSM_READONLY;
        Ok(symbol)
    }
    pub fn string(&mut self, spelling: &[u8], text: &[u8]) -> Result<SymbolId, BadAlloc> {
        let name = crate::compat::cpp_try!(self.name(spelling));
        let program = &mut *self.program_;
        let symbol = crate::compat::cpp_try!(program.symbol_for(name));
        if program.symbols[symbol as usize].kind != SymbolKind::Unresolved {
            return Ok(symbol);
        }
        let mut global = zero_global();
        global.init = GlobalInit::Data;
        global.first_item = program.data_items.len() as u32;
        let length = text.iter().position(|&c| c == 0).unwrap_or(text.len()) + 1;
        global.item_count = length as u32;
        for byte in text[..length - 1].iter().copied().chain(std::iter::once(0)) {
            let mut item = zero_item();
            item.kind = DataItemKind::Scalar;
            item.r#type = Type::scalar(TypeKind::I8);
            item.constant.kind = ValueKind::Integer;
            item.constant.bits = integer_literal(i64::from(byte));
            crate::compat::cpp_try!(vector::push(&mut program.data_items, item));
        }
        crate::compat::cpp_try!(program.declare_global(
            symbol,
            SymbolKind::GlobalDefinition,
            &global,
        ));
        program.symbols[symbol as usize].metadata.facts.binding = SBM_STRONG;
        program.symbols[symbol as usize].metadata.facts.storage = GSM_READONLY;
        Ok(symbol)
    }
    pub fn alias(&mut self, spelling: &[u8], target: SymbolId) -> Result<(), BadAlloc> {
        let object = crate::compat::cpp_try!(self.name(spelling));
        vector::push(&mut self.program_.aliases, ObjectAlias { object, target })
    }
}

impl<'a> RuntimeProgram<'a> {
    pub fn routine(&mut self, function: SymbolId) -> RuntimeRoutine<'_> {
        let definition = self.program_.symbols[function as usize].detail as usize;
        let record = &mut self.program_.functions[definition];
        // C++ dereferences a definition's body unconditionally.
        assert!(
            !record.body.is_null(),
            "routine builder for a function without a body"
        );
        let signature = record.signature;
        let body = std::mem::take(&mut record.body);
        RuntimeRoutine {
            program: &mut *self.program_,
            body,
            definition,
            signature,
        }
    }
}

impl RuntimeRoutine<'_> {
    /// Keep the original body separate from program metadata, so a runtime
    /// declaration may still occur between any two body updates.
    pub fn open(&mut self) -> Result<(RuntimeProgram<'_>, RoutineBuilder<'_>), BadAlloc> {
        let body = self.body.get_mut().expect("routine body loan");
        let builder =
            crate::compat::cpp_try!(BodyBuilder::from_body(body, &*self.program, self.signature));
        let routine = crate::compat::cpp_try!(RoutineBuilder::new(builder));
        Ok((RuntimeProgram::new(&mut *self.program), routine))
    }
}

impl<'a> RoutineBuilder<'a> {
    fn new(builder: BodyBuilder<'a>) -> Result<Self, BadAlloc> {
        // Do not construct Self before enter succeeds: C++ does not invoke
        // ~RoutineBuilder if its constructor body throws.
        let mut result = std::mem::ManuallyDrop::new(Self { builder_: builder });
        let block = crate::compat::cpp_try!(result.block());
        crate::compat::cpp_try!(result.enter(block));
        Ok(std::mem::ManuallyDrop::into_inner(result))
    }
    fn value_of(&mut self, inst: Instruction, result: Kind) -> Result<Value, BadAlloc> {
        Ok(Value::temp(crate::compat::cpp_try!(
            self.builder_.append_value(inst, Type::scalar(result), 0)
        )))
    }
    pub fn at(&mut self, base: Value, offset: i64) -> Result<Value, BadAlloc> {
        if offset == 0 {
            Ok(base)
        } else {
            let offset = crate::compat::cpp_try!(self.integer(offset));
            self.at_value(base, offset)
        }
    }
    pub fn at_value(&mut self, base: Value, offset: Value) -> Result<Value, BadAlloc> {
        let mut inst = make_instruction(Opcode::Index, Type::scalar(Kind::I8));
        inst.ops[0] = base;
        inst.ops[1] = offset;
        self.value_of(inst, Kind::Ptr)
    }
    pub fn load(&mut self, kind: Kind, address: Value, offset: i64) -> Result<Value, BadAlloc> {
        let address = crate::compat::cpp_try!(self.at(address, offset));
        Ok(Value::temp(crate::compat::cpp_try!(self.builder_.load(
            Type::scalar(kind),
            address,
            0
        ))))
    }
    pub fn store(
        &mut self,
        kind: Kind,
        value: Value,
        address: Value,
        offset: i64,
    ) -> Result<(), BadAlloc> {
        let address = crate::compat::cpp_try!(self.at(address, offset));
        self.builder_.store(Type::scalar(kind), value, address)
    }
    pub fn address(&mut self, symbol: SymbolId) -> Result<Value, BadAlloc> {
        let mut inst = make_instruction(Opcode::Addr, Type::scalar(Kind::Ptr));
        inst.ops[0] = Value::symbol(symbol);
        self.value_of(inst, Kind::Ptr)
    }
    pub fn slot_address(&mut self, slot: SlotId) -> Result<Value, BadAlloc> {
        let mut inst = make_instruction(Opcode::Addr, Type::scalar(Kind::Ptr));
        inst.ops[0] = Value::slot(slot);
        self.value_of(inst, Kind::Ptr)
    }
    pub fn binary(
        &mut self,
        op: BinaryOp,
        kind: Kind,
        a: Value,
        b: Value,
    ) -> Result<Value, BadAlloc> {
        Ok(Value::temp(crate::compat::cpp_try!(self.builder_.binary(
            op,
            Type::scalar(kind),
            a,
            b,
            0
        ))))
    }
    pub fn compare(
        &mut self,
        predicate: ComparePredicate,
        kind: Kind,
        a: Value,
        b: Value,
    ) -> Result<Value, BadAlloc> {
        let mut inst = make_instruction(Opcode::Compare, Type::scalar(kind));
        inst.sub = predicate.0;
        inst.ops[0] = a;
        inst.ops[1] = b;
        self.value_of(inst, Kind::I64)
    }
    pub fn convert(
        &mut self,
        op: ConvertOp,
        to: Kind,
        from: Kind,
        value: Value,
    ) -> Result<Value, BadAlloc> {
        let mut inst = make_instruction(Opcode::Convert, Type::scalar(to));
        inst.sub = op.0;
        inst.ops[0] = value;
        set_convert_source_type(&mut inst, Type::scalar(from));
        self.value_of(inst, to)
    }
    pub fn call(
        &mut self,
        result: Kind,
        callee: SymbolId,
        arguments: &[Value],
    ) -> Result<Value, BadAlloc> {
        Ok(Value::temp(crate::compat::cpp_try!(self.builder_.call(
            Type::scalar(result),
            Value::symbol(callee),
            arguments,
            kNoId,
            0,
            0,
        ))))
    }
    pub fn call_indirect(
        &mut self,
        result: Kind,
        callee: Value,
        signature: SignatureId,
        arguments: &[Value],
    ) -> Result<Value, BadAlloc> {
        Ok(Value::temp(crate::compat::cpp_try!(self.builder_.call(
            Type::scalar(result),
            callee,
            arguments,
            signature,
            0,
            0,
        ))))
    }
    pub fn floating(&mut self, kind: Kind, value: LongDouble) -> Result<Value, BadAlloc> {
        self.builder_.literal(
            ValueKind::Float,
            kind,
            crate::compat::cpp_try!(float_literal(kind, value)),
        )
    }
    pub fn local(&mut self, kind: Kind) -> Result<SlotId, BadAlloc> {
        self.builder_
            .add_slot(0, Type::scalar(kind), SlotKind::Plain, 0)
    }
    pub fn read(&mut self, kind: Kind, slot: SlotId) -> Result<Value, BadAlloc> {
        Ok(Value::temp(crate::compat::cpp_try!(self.builder_.load(
            Type::scalar(kind),
            Value::slot(slot),
            0
        ))))
    }
    pub fn write(&mut self, kind: Kind, slot: SlotId, value: Value) -> Result<(), BadAlloc> {
        self.builder_
            .store(Type::scalar(kind), value, Value::slot(slot))
    }
    pub fn block(&mut self) -> Result<BlockId, BadAlloc> {
        self.builder_.add_block(0, BlockKind::Plain)
    }
    pub fn enter(&mut self, block: BlockId) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(self.builder_.place_block(block));
        self.builder_.set_insertion_block(block);
        Ok(())
    }
    pub fn ret(&mut self, kind: Kind, value: Value) -> Result<(), BadAlloc> {
        self.builder_.ret(Type::scalar(kind), value)
    }
    pub fn ret_void(&mut self) -> Result<(), BadAlloc> {
        self.builder_.ret(Type::scalar(Kind::Void), Value::none())
    }
    pub fn unreachable(&mut self) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(self.builder_.append(make_instruction(
            Opcode::Unreachable,
            Type::scalar(Kind::Void),
        )));
        Ok(())
    }
}

// C++ value-initialization of these aggregate integer-only records.
fn zero_item() -> DataItem {
    DataItem {
        kind: DataItemKind(0),
        r#type: Type(0),
        constant: Constant {
            kind: ValueKind(0),
            float_kind: TypeKind(0),
            bits: Literal { low: 0, high: 0 },
        },
        address: 0,
        amount: 0,
    }
}
fn zero_global() -> Global {
    Global {
        typed: false,
        r#type: Type(0),
        init: GlobalInit(0),
        constant: Constant {
            kind: ValueKind(0),
            float_kind: TypeKind(0),
            bits: Literal { low: 0, high: 0 },
        },
        address: 0,
        addend: 0,
        first_item: 0,
        item_count: 0,
    }
}

// Accessors for the runtime support writers' direct program demands
// (C++ `runtime_.program().symbol_for(id)` and `.symbols[base].kind`).
impl RuntimeProgram<'_> {
    pub fn symbol_for(&mut self, name: NameId) -> Result<SymbolId, BadAlloc> {
        self.program_.symbol_for(name)
    }
    pub fn symbol_kind(&self, symbol: SymbolId) -> SymbolKind {
        self.program_.symbols[symbol as usize].kind
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_strings_have_one_terminator() {
        for (input, expected) in [
            (&b""[..], &b"\0"[..]),
            (b"ab", b"ab\0"),
            (b"ab\0unused", b"ab\0"),
        ] {
            let mut program = Program::new().unwrap();
            RuntimeProgram::new(&mut program)
                .string(b"sample", input)
                .unwrap();
            let bytes: Vec<_> = program
                .data_items
                .iter()
                .map(|item| item.constant.bits.low as u8)
                .collect();
            assert_eq!(bytes, expected);
        }
    }
}
