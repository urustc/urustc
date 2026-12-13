//! Translation of dev/src/wasm/assembly_instructions.cpp.

use super::{
    lowir_instruction_h::kNoId,
    pp_token_h::PPTokenKind,
    wasm_assembly_parser_h::{Kind, Line, Parser},
    wasm_mir_h::{
        Error, Immediate, Op, RelocationKind, ValueType, WasmError, block_type, immediate_form,
        natural_memory_alignment, read_operation,
    },
};
use crate::compat::{byte_string::ByteString, long_double};
use std::ffi::CStr;

impl Parser<'_, '_> {
    pub(super) fn instruction(&mut self, name: &[u8], line: &mut Line<'_>) -> Result<(), Error> {
        if self.active == kNoId || !self.functions[self.active as usize].typed {
            return Err(WasmError::from_literal(
                b"Wasm instruction requires a defined, typed function",
            )?
            .into());
        }
        let mut operation = Op::Nop;
        let mut found = read_operation(name, &mut operation);
        if matches!(
            name,
            b"end_function" | b"end_if" | b"end_loop" | b"end_block"
        ) {
            operation = Op::End;
            found = true;
        }
        if !found {
            return Err(WasmError::new(&ByteString::concat(
                b"unsupported Wasm assembly instruction: ",
                name,
            )?)?
            .into());
        }
        if matches!(
            operation,
            Op::MemorySize | Op::MemoryGrow | Op::MemoryFill | Op::MemoryCopy
        ) {
            self.memory = true;
        }
        if operation == Op::MemoryFill || operation == Op::MemoryCopy {
            self.bulk = true;
        }

        let mut first = 0;
        let mut second = 0;
        let mut symbol_id = kNoId;
        let mut addend = 0;
        let mut relocation = RelocationKind::FunctionIndex;
        let form = immediate_form(operation);
        match form {
            Immediate::None => {}
            Immediate::BlockType => {
                first = block_type(if line.empty() {
                    ValueType::Void
                } else {
                    self.r#type(line)?
                });
            }
            Immediate::Index => {
                if operation == Op::GlobalGet || operation == Op::GlobalSet {
                    symbol_id = self.symbol(line.word()?.as_bytes(), Kind::Global)?;
                    relocation = RelocationKind::GlobalIndex;
                } else if operation == Op::Call || operation == Op::RefFunc {
                    symbol_id = self.symbol(line.word()?.as_bytes(), Kind::Function)?;
                } else if !line.empty()
                    || !matches!(operation, Op::MemorySize | Op::MemoryGrow | Op::MemoryFill)
                {
                    first = line.integer()?;
                }
            }
            Immediate::Byte => first = line.integer()?,
            Immediate::Signed => {
                if !line.empty()
                    && (line.token()?.record().kind == PPTokenKind::Identifier || line.at(b".")?)
                {
                    if operation
                        != if self.wide_addresses {
                            Op::I64Const
                        } else {
                            Op::I32Const
                        }
                    {
                        return Err(WasmError::from_literal(
                            b"symbolic constant width must match the Wasm address type",
                        )?
                        .into());
                    }
                    symbol_id = self.symbol(line.word()?.as_bytes(), Kind::Unknown)?;
                    relocation = if self.wide_addresses {
                        RelocationKind::MemoryAddressSigned64
                    } else {
                        RelocationKind::MemoryAddressSigned
                    };
                    if line.at(b"+")? || line.at(b"-")? {
                        addend = line.integer()? as i64;
                    }
                } else {
                    first = line.integer()?;
                    if operation == Op::I32Const {
                        first = first as i32 as i64 as u64;
                    }
                }
            }
            Immediate::Indices => {
                if operation != Op::MemoryCopy {
                    return Err(WasmError::new(&ByteString::concat(
                        b"unsupported indexed Wasm assembly instruction: ",
                        name,
                    )?)?
                    .into());
                }
                if !line.empty() {
                    first = line.integer()?;
                    line.expect(b",")?;
                    second = line.integer()?;
                }
            }
            Immediate::Memory => {
                self.memory = true;
                first = u64::from(natural_memory_alignment(operation));
                if line.token()?.record().kind == PPTokenKind::Identifier || line.at(b".")? {
                    symbol_id = self.symbol(line.word()?.as_bytes(), Kind::Data)?;
                    relocation = if self.wide_addresses {
                        RelocationKind::MemoryAddress64
                    } else {
                        RelocationKind::MemoryAddress
                    };
                    if line.at(b"+")? || line.at(b"-")? {
                        addend = line.integer()? as i64;
                    }
                } else {
                    second = line.integer()?;
                }
                if line.accept(b":")? {
                    line.expect(b"p2align")?;
                    line.expect(b"=")?;
                    first = line.integer()?;
                }
            }
            Immediate::Float32 | Immediate::Float64 => {
                let negative = line.accept(b"-")?;
                let mut text = ByteString::new();
                if negative {
                    text.assign(b"-")?;
                } else {
                    line.accept(b"+")?;
                }
                let token = line.token()?.spelling();
                text.append(token)?;
                let c_text = CStr::from_bytes_until_nul(text.as_bytes_with_nul()).unwrap();
                let end;
                if form == Immediate::Float32 {
                    let (value, parsed) = long_double::scan_float_value(c_text);
                    first = u64::from(value.to_bits());
                    end = parsed;
                } else {
                    let (value, parsed) = long_double::scan_double_value(c_text);
                    first = value.to_bits();
                    end = parsed;
                }
                if end != text.len() || end == 0 {
                    return Err(WasmError::from_literal(
                        b"invalid Wasm assembly floating constant",
                    )?
                    .into());
                }
                let token = ByteString::from_bytes(token)?;
                line.expect(token.as_bytes())?;
            }
            _ => {
                return Err(WasmError::new(&ByteString::concat(
                    b"unsupported Wasm assembly operand form: ",
                    name,
                )?)?
                .into());
            }
        }
        line.done()?;
        let function = &mut self.functions[self.active as usize].body;
        function.location = *self.location;
        if form == Immediate::None {
            function.emit(operation, &[])?;
        } else if form == Immediate::Indices || form == Immediate::Memory {
            function.emit(operation, &[first, second])?;
        } else {
            function.emit(operation, &[first])?;
        }
        if symbol_id != kNoId {
            function.relocate(
                relocation,
                symbol_id,
                u32::from(form == Immediate::Memory),
                addend,
            )?;
        }
        if name == b"end_function" {
            self.active = kNoId;
            self.pending_label = kNoId;
        }
        Ok(())
    }
}
