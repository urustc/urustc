//! Translation of dev/src/wasm/validation.cpp.

use super::{
    wasm_mir_h::{
        AtomicForm, CatchKind, Error, Function, Immediate, Instruction, Op, SimdForm, ValueType,
        WasmError, atomic_info, block_type, immediate_form, is_reference, natural_memory_alignment,
        simd_info, spelling_value_type as spelling,
    },
    wasm_module_h::{Module, Signature},
};
use crate::compat::{byte_string::ByteString, vector};

const UNKNOWN: ValueType = ValueType(0);

#[derive(Clone, Copy)]
struct Types<'a> {
    // The C++ member is a pointer to the vector, one word, not a slice.
    many: Option<&'a Vec<ValueType>>,
    single: ValueType,
}

impl<'a> Types<'a> {
    fn new() -> Self {
        Self {
            many: None,
            single: ValueType::Void,
        }
    }

    fn single(ty: ValueType) -> Self {
        Self {
            many: None,
            single: ty,
        }
    }

    fn many(types: &'a Vec<ValueType>) -> Self {
        Self {
            many: Some(types),
            single: ValueType::Void,
        }
    }

    fn size(self) -> usize {
        match self.many {
            Some(many) => many.len(),
            None => usize::from(self.single != ValueType::Void),
        }
    }

    fn at(self, i: usize) -> ValueType {
        match self.many {
            Some(many) => many[i],
            None => self.single,
        }
    }

    fn equals(self, other: Self) -> bool {
        if self.size() != other.size() {
            return false;
        }
        for i in 0..self.size() {
            if self.at(i) != other.at(i) {
                return false;
            }
        }
        true
    }
}

// C layout in declaration order: the C++ 56-byte control stack element.
#[derive(Clone, Copy)]
#[repr(C)]
struct Control<'a> {
    kind: Op,
    height: usize,
    parameters: Types<'a>,
    results: Types<'a>,
    unreachable: bool,
    alternate: bool,
}

impl<'a> Control<'a> {
    fn new(kind: Op, height: usize, parameters: Types<'a>, results: Types<'a>) -> Self {
        Self {
            kind,
            height,
            parameters,
            results,
            unreachable: false,
            alternate: false,
        }
    }
}

struct Validator<'a> {
    controls: Vec<Control<'a>>,
    stack: Vec<ValueType>,
    module: &'a Module<'a>,
    signature: &'a Signature,
    function: &'a Function,
}

impl<'a> Validator<'a> {
    fn new(function: &'a Function, signature: &'a Signature, module: &'a Module<'a>) -> Self {
        Self {
            controls: Vec::new(),
            stack: Vec::new(),
            module,
            signature,
            function,
        }
    }
}

fn operand_count(form: Immediate) -> u32 {
    if form == Immediate::None {
        return 0;
    }
    if form == Immediate::Memory || form == Immediate::Indices {
        return 2;
    }
    if form == Immediate::MemoryLane {
        return 3;
    }
    if form == Immediate::Bytes16 || form == Immediate::Shuffle {
        return 16;
    }
    1
}

impl<'a> Validator<'a> {
    fn pop_any(&mut self) -> Result<ValueType, Error> {
        let control = self.controls.last().unwrap();
        if self.stack.len() == control.height && control.unreachable {
            return Ok(UNKNOWN);
        }
        if self.stack.len() <= control.height {
            return Err(WasmError::from_literal(b"Wasm operand stack underflow")?.into());
        }
        Ok(self.stack.pop().unwrap())
    }

    fn pop(&mut self, expected: ValueType) -> Result<(), Error> {
        let actual = self.pop_any()?;
        if actual != UNKNOWN && actual != expected {
            let mut message =
                ByteString::from_bytes(b"Wasm operand stack type mismatch: expected ")?;
            message.append(spelling(expected))?;
            message.append(b", got ")?;
            message.append(spelling(actual))?;
            return Err(WasmError::new(&message)?.into());
        }
        Ok(())
    }

    fn pop_types(&mut self, types: Types<'a>) -> Result<(), Error> {
        for i in (0..types.size()).rev() {
            self.pop(types.at(i))?;
        }
        Ok(())
    }

    fn push(&mut self, ty: ValueType) -> Result<(), Error> {
        if ty != ValueType::Void {
            vector::push(&mut self.stack, ty)?;
        }
        Ok(())
    }

    fn push_types(&mut self, types: Types<'a>) -> Result<(), Error> {
        for i in 0..types.size() {
            self.push(types.at(i))?;
        }
        Ok(())
    }

    fn open_control(&mut self, op: Op, ty: i64) -> Result<(), Error> {
        let mut parameters = Types::new();
        let results;
        if ty >= 0 {
            if ty as u64 >= self.module.signatures.len() as u64 {
                return Err(WasmError::from_literal(b"invalid Wasm block signature index")?.into());
            }
            let signature = &self.module.signatures[ty as usize];
            parameters = Types::many(&signature.parameters);
            results = Types::many(&signature.results);
        } else {
            if ty < -64 || spelling(ValueType((ty + 128) as u8)).is_empty() {
                return Err(WasmError::from_literal(b"invalid Wasm inline block type")?.into());
            }
            results = Types::single(ValueType((ty + 128) as u8));
        }
        self.pop_types(parameters)?;
        vector::push(
            &mut self.controls,
            Control::new(op, self.stack.len(), parameters, results),
        )?;
        self.push_types(parameters)
    }

    fn tag_type(&self, tag: u64) -> Result<&'a Signature, Error> {
        if tag >= self.module.tag_types.len() as u64
            || self.module.tag_types[tag as usize] as usize >= self.module.signatures.len()
        {
            return Err(WasmError::from_literal(b"invalid Wasm exception tag index")?.into());
        }
        let ty = &self.module.signatures[self.module.tag_types[tag as usize] as usize];
        if !ty.results.is_empty() {
            return Err(WasmError::from_literal(b"Wasm exception tag cannot have results")?.into());
        }
        Ok(ty)
    }

    fn try_table(&mut self, inst: &Instruction) -> Result<(), Error> {
        let mut at = 2;
        {
            let mut take = || -> Result<u64, Error> {
                if at >= inst.operands.count {
                    return Err(WasmError::from_literal(b"truncated Wasm try_table clause")?.into());
                }
                let value = self.operand(inst, at);
                at += 1;
                Ok(value)
            };
            for _ in 0..self.operand(inst, 1) {
                let kind = take()?;
                if kind > u64::from(CatchKind::AllRef.0) {
                    return Err(WasmError::from_literal(b"invalid Wasm catch kind")?.into());
                }
                let tagged = kind <= u64::from(CatchKind::TagRef.0);
                let reference = kind == u64::from(CatchKind::TagRef.0)
                    || kind == u64::from(CatchKind::AllRef.0);
                let payload = if tagged {
                    Types::many(&self.tag_type(take()?)?.parameters)
                } else {
                    Types::new()
                };
                let target = self.branch_types(take()?)?;
                if target.size() != payload.size() + usize::from(reference) {
                    return Err(WasmError::from_literal(
                        b"Wasm catch target tuple arity mismatch",
                    )?
                    .into());
                }
                for j in 0..payload.size() {
                    if target.at(j) != payload.at(j) {
                        return Err(WasmError::from_literal(
                            b"Wasm catch target payload type mismatch",
                        )?
                        .into());
                    }
                }
                if reference && target.at(payload.size()) != ValueType::ExnRef {
                    return Err(WasmError::from_literal(
                        b"Wasm catch target requires an exception reference",
                    )?
                    .into());
                }
            }
        }
        if at != inst.operands.count {
            return Err(WasmError::from_literal(b"excess Wasm try_table operands")?.into());
        }
        self.open_control(Op::TryTable, self.operand(inst, 0) as i64)
    }

    fn unreachable(&mut self) {
        self.stack.truncate(self.controls.last().unwrap().height);
        self.controls.last_mut().unwrap().unreachable = true;
    }

    fn finish_arm(&mut self) -> Result<(), Error> {
        let control = *self.controls.last().unwrap();
        self.pop_types(control.results)?;
        if self.stack.len() != control.height {
            return Err(
                WasmError::from_literal(b"Wasm control region leaves excess operands")?.into(),
            );
        }
        Ok(())
    }

    fn branch_types(&self, depth: u64) -> Result<Types<'a>, Error> {
        if depth >= self.controls.len() as u64 {
            return Err(
                WasmError::from_literal(b"Wasm branch depth exceeds the control stack")?.into(),
            );
        }
        let control = &self.controls[self.controls.len() - 1 - depth as usize];
        Ok(if control.kind == Op::Loop {
            control.parameters
        } else {
            control.results
        })
    }

    fn operand(&self, inst: &Instruction, index: u32) -> u64 {
        self.function.operands[inst.operands.first.wrapping_add(index) as usize]
    }

    fn call(&mut self, signature: &'a Signature) -> Result<(), Error> {
        self.pop_types(Types::many(&signature.parameters))?;
        self.push_types(Types::many(&signature.results))
    }

    fn numeric(&mut self, op: Op) -> Result<bool, Error> {
        let code = op.0;
        let input;
        let output;
        let mut count = 1;
        if (0x45..=0x66).contains(&code) {
            input = if code <= 0x4f {
                ValueType::I32
            } else if code <= 0x5a {
                ValueType::I64
            } else if code <= 0x60 {
                ValueType::F32
            } else {
                ValueType::F64
            };
            output = ValueType::I32;
            count = if code == 0x45 || code == 0x50 { 1 } else { 2 };
        } else if (0x67..=0xa6).contains(&code) {
            input = if code <= 0x78 {
                ValueType::I32
            } else if code <= 0x8a {
                ValueType::I64
            } else if code <= 0x98 {
                ValueType::F32
            } else {
                ValueType::F64
            };
            output = input;
            count = if (0x6a..=0x78).contains(&code)
                || (0x7c..=0x8a).contains(&code)
                || (0x92..=0x98).contains(&code)
                || code >= 0xa0
            {
                2
            } else {
                1
            };
        } else if (0xa8..=0xab).contains(&code) || (0xae..=0xb1).contains(&code) {
            let conversion = code - if code <= 0xab { 0xa8 } else { 0xae };
            input = if conversion < 2 {
                ValueType::F32
            } else {
                ValueType::F64
            };
            output = if code <= 0xab {
                ValueType::I32
            } else {
                ValueType::I64
            };
        } else if (0xfc00..=0xfc07).contains(&code) {
            input = if (code & 2) != 0 {
                ValueType::F64
            } else {
                ValueType::F32
            };
            output = if (code & 4) != 0 {
                ValueType::I64
            } else {
                ValueType::I32
            };
        } else {
            (input, output) = match op {
                Op::I32WrapI64 => (ValueType::I64, ValueType::I32),
                Op::I64ExtendI32S | Op::I64ExtendI32U => (ValueType::I32, ValueType::I64),
                Op::F32ConvertI32S | Op::F32ConvertI32U | Op::F32ReinterpretI32 => {
                    (ValueType::I32, ValueType::F32)
                }
                Op::F32ConvertI64S | Op::F32ConvertI64U => (ValueType::I64, ValueType::F32),
                Op::F64ConvertI32S | Op::F64ConvertI32U => (ValueType::I32, ValueType::F64),
                Op::F64ConvertI64S | Op::F64ConvertI64U | Op::F64ReinterpretI64 => {
                    (ValueType::I64, ValueType::F64)
                }
                Op::F32DemoteF64 => (ValueType::F64, ValueType::F32),
                Op::F64PromoteF32 => (ValueType::F32, ValueType::F64),
                Op::I32ReinterpretF32 => (ValueType::F32, ValueType::I32),
                Op::I64ReinterpretF64 => (ValueType::F64, ValueType::I64),
                Op::I64Extend8S | Op::I64Extend16S | Op::I64Extend32S => {
                    (ValueType::I64, ValueType::I64)
                }
                Op::I32Extend8S | Op::I32Extend16S => (ValueType::I32, ValueType::I32),
                _ => return Ok(false),
            };
        }
        for _ in 0..count {
            self.pop(input)?;
        }
        self.push(output)?;
        Ok(true)
    }

    fn simd(&mut self, inst: &Instruction) -> Result<bool, Error> {
        let info = simd_info(inst.op);
        if info.form == SimdForm::None {
            return Ok(false);
        }
        let immediate = immediate_form(inst.op);
        if (immediate == Immediate::Memory || immediate == Immediate::MemoryLane)
            && (self.module.memory_count != 1
                || self.operand(inst, 0) > u64::from(info.alignment)
                || (!self.module.wide_addresses() && self.operand(inst, 1) > u64::from(u32::MAX)))
        {
            return Err(WasmError::from_literal(b"invalid Wasm SIMD memory alignment")?.into());
        }
        if (immediate == Immediate::Lane || immediate == Immediate::MemoryLane)
            && self.operand(inst, if immediate == Immediate::Lane { 0 } else { 2 })
                >= u64::from(info.lanes)
        {
            return Err(WasmError::from_literal(b"invalid Wasm SIMD lane index")?.into());
        }
        if immediate == Immediate::Shuffle || immediate == Immediate::Bytes16 {
            for i in 0..inst.operands.count {
                if self.operand(inst, i)
                    >= if immediate == Immediate::Shuffle {
                        32
                    } else {
                        256
                    }
                {
                    return Err(
                        WasmError::from_literal(b"invalid Wasm SIMD byte immediate")?.into(),
                    );
                }
            }
        }
        let (scalar, extract, replace, splat) = match info.form {
            SimdForm::ExtractI32 => (ValueType::I32, true, false, false),
            SimdForm::ReplaceI32 => (ValueType::I32, false, true, false),
            SimdForm::SplatI32 => (ValueType::I32, false, false, true),
            SimdForm::ExtractI64 => (ValueType::I64, true, false, false),
            SimdForm::ReplaceI64 => (ValueType::I64, false, true, false),
            SimdForm::SplatI64 => (ValueType::I64, false, false, true),
            SimdForm::ExtractF32 => (ValueType::F32, true, false, false),
            SimdForm::ReplaceF32 => (ValueType::F32, false, true, false),
            SimdForm::SplatF32 => (ValueType::F32, false, false, true),
            SimdForm::ExtractF64 => (ValueType::F64, true, false, false),
            SimdForm::ReplaceF64 => (ValueType::F64, false, true, false),
            SimdForm::SplatF64 => (ValueType::F64, false, false, true),
            _ => (ValueType::Void, false, false, false),
        };
        if extract || replace || splat {
            if !extract {
                self.pop(scalar)?;
            }
            if !splat {
                self.pop(ValueType::V128)?;
            }
            self.push(if extract { scalar } else { ValueType::V128 })?;
            return Ok(true);
        }
        match info.form {
            SimdForm::Load => self.pop(self.module.address_type)?,
            SimdForm::Store | SimdForm::LoadLane => {
                self.pop(ValueType::V128)?;
                self.pop(self.module.address_type)?;
            }
            SimdForm::Shift => {
                self.pop(ValueType::I32)?;
                self.pop(ValueType::V128)?;
            }
            SimdForm::Ternary => {
                self.pop(ValueType::V128)?;
                self.pop(ValueType::V128)?;
                self.pop(ValueType::V128)?;
            }
            SimdForm::Binary => {
                self.pop(ValueType::V128)?;
                self.pop(ValueType::V128)?;
            }
            SimdForm::Unary | SimdForm::ToI32 => self.pop(ValueType::V128)?,
            SimdForm::Constant => {}
            _ => return Err(WasmError::from_literal(b"unknown Wasm SIMD stack form")?.into()),
        }
        if info.form != SimdForm::Store {
            self.push(if info.form == SimdForm::ToI32 {
                ValueType::I32
            } else {
                ValueType::V128
            })?;
        }
        Ok(true)
    }

    fn atomic(&mut self, inst: &Instruction) -> Result<bool, Error> {
        let info = atomic_info(inst.op);
        if info.form == AtomicForm::None {
            return Ok(false);
        }
        if info.form == AtomicForm::Fence {
            if self.operand(inst, 0) != 0 {
                return Err(WasmError::from_literal(b"invalid Wasm atomic fence flags")?.into());
            }
            return Ok(true);
        }
        if self.module.memory_count != 1
            || self.operand(inst, 0) != u64::from(info.alignment)
            || (!self.module.wide_addresses() && self.operand(inst, 1) > u64::from(u32::MAX))
        {
            return Err(WasmError::from_literal(
                b"invalid Wasm atomic memory operand or alignment",
            )?
            .into());
        }
        if info.form != AtomicForm::Load {
            self.pop(info.r#type)?;
        }
        if info.form == AtomicForm::CmpXchg {
            self.pop(info.r#type)?;
        }
        self.pop(self.module.address_type)?;
        if info.form != AtomicForm::Store {
            self.push(info.r#type)?;
        }
        Ok(true)
    }

    fn instruction(&mut self, inst: &Instruction) -> Result<(), Error> {
        if self.simd(inst)? || self.numeric(inst.op)? {
            return Ok(());
        }
        if inst.op.0 >> 8 == 0xfe && self.atomic(inst)? {
            return Ok(());
        }
        match inst.op {
            Op::Nop => return Ok(()),
            Op::MemorySize | Op::MemoryGrow => {
                if self.module.memory_count != 1 || self.operand(inst, 0) != 0 {
                    return Err(WasmError::from_literal(b"invalid Wasm memory index")?.into());
                }
                if inst.op == Op::MemoryGrow {
                    self.pop(self.module.address_type)?;
                }
                return self.push(self.module.address_type);
            }
            Op::Unreachable => {
                self.unreachable();
                return Ok(());
            }
            Op::I32Const => return self.push(ValueType::I32),
            Op::I64Const => return self.push(ValueType::I64),
            Op::F32Const => return self.push(ValueType::F32),
            Op::F64Const => return self.push(ValueType::F64),
            Op::RefNull => {
                if self.operand(inst, 0) != block_type(ValueType::ExnRef)
                    && self.operand(inst, 0) != block_type(ValueType::FuncRef)
                    && self.operand(inst, 0) != block_type(ValueType::ExternRef)
                {
                    return Err(
                        WasmError::from_literal(b"unsupported Wasm null reference type")?.into(),
                    );
                }
                return self.push(ValueType(self.operand(inst, 0).wrapping_add(128) as u8));
            }
            Op::RefIsNull => {
                let ty = self.pop_any()?;
                if ty != UNKNOWN && !is_reference(ty) {
                    return Err(
                        WasmError::from_literal(b"Wasm null test requires a reference")?.into(),
                    );
                }
                return self.push(ValueType::I32);
            }
            Op::RefFunc => {
                if self.operand(inst, 0) >= self.module.definition_types.len() as u64
                    || self.operand(inst, 0) >= self.module.declared_functions.len() as u64
                    || self.module.declared_functions[self.operand(inst, 0) as usize] == 0
                {
                    return Err(WasmError::from_literal(
                        b"Wasm function reference is absent or undeclared",
                    )?
                    .into());
                }
                return self.push(ValueType::FuncRef);
            }
            Op::TableGet
            | Op::TableSet
            | Op::TableGrow
            | Op::TableSize
            | Op::TableFill
            | Op::TableCopy => {
                if self.module.table_count != 1
                    || self.operand(inst, 0) != 0
                    || (inst.op == Op::TableCopy && self.operand(inst, 1) != 0)
                {
                    return Err(WasmError::from_literal(b"invalid Wasm table index")?.into());
                }
                if inst.op == Op::TableFill || inst.op == Op::TableGrow || inst.op == Op::TableCopy
                {
                    self.pop(ValueType::I32)?;
                }
                if inst.op == Op::TableFill || inst.op == Op::TableSet || inst.op == Op::TableGrow {
                    self.pop(ValueType::FuncRef)?;
                }
                if inst.op == Op::TableCopy {
                    self.pop(ValueType::I32)?;
                }
                if inst.op != Op::TableSize && inst.op != Op::TableGrow {
                    self.pop(ValueType::I32)?;
                }
                if inst.op == Op::TableGet {
                    self.push(ValueType::FuncRef)?;
                } else if inst.op == Op::TableSize || inst.op == Op::TableGrow {
                    self.push(ValueType::I32)?;
                }
                return Ok(());
            }
            Op::Throw => {
                self.pop_types(Types::many(
                    &self.tag_type(self.operand(inst, 0))?.parameters,
                ))?;
                self.unreachable();
                return Ok(());
            }
            Op::ThrowRef => {
                self.pop(ValueType::ExnRef)?;
                self.unreachable();
                return Ok(());
            }
            Op::TryTable => return self.try_table(inst),
            Op::LocalGet | Op::LocalSet | Op::LocalTee => {
                let index = self.operand(inst, 0);
                if index >= self.function.locals.len() as u64 {
                    return Err(WasmError::from_literal(b"invalid Wasm local index")?.into());
                }
                if inst.op != Op::LocalGet {
                    self.pop(self.function.locals[index as usize])?;
                }
                if inst.op != Op::LocalSet {
                    self.push(self.function.locals[index as usize])?;
                }
                return Ok(());
            }
            Op::GlobalGet | Op::GlobalSet => {
                let index = self.operand(inst, 0);
                if index >= self.module.global_types.len() as u64
                    || index >= self.module.mutable_globals.len() as u64
                {
                    return Err(WasmError::from_literal(b"invalid Wasm global index")?.into());
                }
                if inst.op == Op::GlobalGet {
                    self.push(self.module.global_types[index as usize])?;
                } else {
                    if !self.module.mutable_globals.get(index as usize) {
                        return Err(
                            WasmError::from_literal(b"Wasm store to an immutable global")?.into(),
                        );
                    }
                    self.pop(self.module.global_types[index as usize])?;
                }
                return Ok(());
            }
            Op::Block | Op::Loop | Op::If => {
                if inst.op == Op::If {
                    self.pop(ValueType::I32)?;
                }
                return self.open_control(inst.op, self.operand(inst, 0) as i64);
            }
            Op::Else => {
                let control = self.controls.last().unwrap();
                if control.kind != Op::If || control.alternate {
                    return Err(WasmError::from_literal(b"unmatched Wasm else")?.into());
                }
                self.finish_arm()?;
                let control = self.controls.last_mut().unwrap();
                control.alternate = true;
                control.unreachable = false;
                let parameters = control.parameters;
                return self.push_types(parameters);
            }
            Op::End => {
                let control = *self.controls.last().unwrap();
                if control.kind == Op::If
                    && !control.alternate
                    && !control.parameters.equals(control.results)
                {
                    return Err(WasmError::from_literal(
                        b"Wasm if without else must preserve its parameter types",
                    )?
                    .into());
                }
                self.finish_arm()?;
                self.controls.pop();
                return self.push_types(control.results);
            }
            Op::Br | Op::BrIf => {
                if inst.op == Op::BrIf {
                    self.pop(ValueType::I32)?;
                }
                let types = self.branch_types(self.operand(inst, 0))?;
                self.pop_types(types)?;
                if inst.op == Op::Br {
                    self.unreachable();
                } else {
                    self.push_types(types)?;
                }
                return Ok(());
            }
            Op::BrTable => {
                self.pop(ValueType::I32)?;
                let types = self.branch_types(self.operand(inst, 0))?;
                for i in 1..inst.operands.count {
                    if !self.branch_types(self.operand(inst, i))?.equals(types) {
                        return Err(
                            WasmError::from_literal(b"Wasm branch table type mismatch")?.into()
                        );
                    }
                }
                self.pop_types(types)?;
                self.unreachable();
                return Ok(());
            }
            Op::Return => {
                self.pop_types(Types::many(&self.signature.results))?;
                self.unreachable();
                return Ok(());
            }
            Op::Call => {
                let index = self.operand(inst, 0);
                if index >= self.module.definition_types.len() as u64 {
                    return Err(WasmError::from_literal(b"invalid Wasm function index")?.into());
                }
                return self.call(
                    &self.module.signatures[self.module.definition_types[index as usize] as usize],
                );
            }
            Op::CallIndirect | Op::ReturnCallIndirect => {
                if self.module.table_count != 1
                    || self.operand(inst, 0) >= self.module.signatures.len() as u64
                    || self.operand(inst, 1) != 0
                {
                    return Err(
                        WasmError::from_literal(b"invalid Wasm indirect call type/table")?.into(),
                    );
                }
                let callee = &self.module.signatures[self.operand(inst, 0) as usize];
                self.pop(self.module.address_type)?;
                self.call(callee)?;
                if inst.op == Op::ReturnCallIndirect {
                    if !Types::many(&callee.results).equals(Types::many(&self.signature.results)) {
                        return Err(WasmError::from_literal(
                            b"Wasm tail call result type mismatch",
                        )?
                        .into());
                    }
                    self.unreachable();
                }
                return Ok(());
            }
            Op::Drop => {
                self.pop_any()?;
                return Ok(());
            }
            Op::Select => {
                self.pop(ValueType::I32)?;
                let second = self.pop_any()?;
                let first = self.pop_any()?;
                if first != UNKNOWN && second != UNKNOWN && first != second {
                    return Err(WasmError::from_literal(b"Wasm select type mismatch")?.into());
                }
                let ty = if first != UNKNOWN { first } else { second };
                if is_reference(ty) {
                    return Err(WasmError::from_literal(
                        b"Wasm reference selection requires a typed select",
                    )?
                    .into());
                }
                return self.push(ty);
            }
            Op::SelectTyped => {
                let code = self.operand(inst, 0);
                let ty = ValueType(code as u8);
                if code > 255 || ty == ValueType::Void || spelling(ty).is_empty() {
                    return Err(WasmError::from_literal(b"invalid Wasm typed select type")?.into());
                }
                self.pop(ValueType::I32)?;
                self.pop(ty)?;
                self.pop(ty)?;
                return self.push(ty);
            }
            Op::MemoryCopy | Op::MemoryFill => {
                if self.module.memory_count != 1 {
                    return Err(
                        WasmError::from_literal(b"Wasm memory operation lacks a memory")?.into(),
                    );
                }
                for i in 0..inst.operands.count {
                    if self.operand(inst, i) != 0 {
                        return Err(WasmError::from_literal(b"invalid Wasm memory index")?.into());
                    }
                }
                self.pop(self.module.address_type)?;
                self.pop(if inst.op == Op::MemoryFill {
                    ValueType::I32
                } else {
                    self.module.address_type
                })?;
                return self.pop(self.module.address_type);
            }
            _ => {}
        }
        let code = inst.op.0;
        if (0x28..=0x3e).contains(&code) {
            let store = code >= 0x36;
            let ty =
                if code == 0x29 || (0x30..=0x35).contains(&code) || code == 0x37 || code >= 0x3c {
                    ValueType::I64
                } else if code == 0x2a || code == 0x38 {
                    ValueType::F32
                } else if code == 0x2b || code == 0x39 {
                    ValueType::F64
                } else {
                    ValueType::I32
                };
            let alignment = u64::from(natural_memory_alignment(inst.op));
            if self.module.memory_count != 1
                || self.operand(inst, 0) > alignment
                || (!self.module.wide_addresses() && self.operand(inst, 1) > u64::from(u32::MAX))
            {
                return Err(WasmError::from_literal(b"invalid Wasm memory immediate")?.into());
            }
            if store {
                self.pop(ty)?;
            }
            self.pop(self.module.address_type)?;
            if !store {
                self.push(ty)?;
            }
            return Ok(());
        }
        Err(WasmError::from_literal(b"unknown Wasm instruction")?.into())
    }

    fn run(&mut self) -> Result<(), Error> {
        let mut end = 0;
        for (i, object) in self.function.frame_objects.iter().enumerate() {
            let storage = &object.storage;
            if storage.identity != i as u32
                || storage.alignment == 0
                || (storage.alignment & (storage.alignment - 1)) != 0
                || object.offset % storage.alignment != 0
                || u64::from(object.offset) < end
                || storage.bytes > u64::from(self.function.frame_bytes)
                || u64::from(object.offset) > u64::from(self.function.frame_bytes) - storage.bytes
            {
                return Err(WasmError::from_literal(b"invalid Wasm frame object layout")?.into());
            }
            end = u64::from(object.offset) + storage.bytes;
        }
        let parameter_count = self.function.parameter_count as usize;
        if parameter_count != self.signature.parameters.len()
            || self.function.locals.len() < parameter_count
        {
            return Err(WasmError::from_literal(b"Wasm parameter count mismatch")?.into());
        }
        for (i, &ty) in self.function.locals.iter().enumerate() {
            if ty == ValueType::Void
                || spelling(ty).is_empty()
                || (i < parameter_count && ty != self.signature.parameters[i])
            {
                return Err(WasmError::from_literal(b"invalid Wasm local/parameter type")?.into());
            }
        }
        vector::push(
            &mut self.controls,
            Control::new(
                Op::Return,
                0,
                Types::new(),
                Types::many(&self.signature.results),
            ),
        )?;
        for inst in &self.function.instructions {
            if self.controls.is_empty() {
                return Err(
                    WasmError::from_literal(b"Wasm instruction after function end")?.into(),
                );
            }
            let form = immediate_form(inst.op);
            if form == Immediate::Invalid
                || u64::from(inst.operands.first) + u64::from(inst.operands.count)
                    > self.function.operands.len() as u64
            {
                return Err(WasmError::from_literal(b"invalid Wasm instruction operands")?.into());
            }
            if if form == Immediate::Table {
                inst.operands.count == 0
            } else if form == Immediate::TryTable {
                inst.operands.count < 2
            } else {
                inst.operands.count != operand_count(form)
            } {
                return Err(WasmError::from_literal(b"invalid Wasm immediate count")?.into());
            }
            self.instruction(inst)?;
        }
        if !self.controls.is_empty() {
            return Err(
                WasmError::from_literal(b"unterminated Wasm function/control region")?.into(),
            );
        }
        Ok(())
    }
}

pub fn validate_function(
    function: &Function,
    signature: &Signature,
    module: &Module,
) -> Result<(), Error> {
    Validator::new(function, signature, module).run()
}
