use super::aarch64_abi_h::{Argument, Arguments, Bank};
use super::aarch64_error_h::AArch64Error;
use super::allocation_cpp::Error;
use super::ir_symbol_model_h::{AggregateElement, AggregateShape};
use super::lowir_types_h::{Type, TypeKind, data_alignment, storage_bytes};
use crate::compat::byte_string::ByteString;

pub fn memory_value(r#type: Type) -> bool {
    r#type.is_object() || r#type.kind() == TypeKind::V128 || r#type.kind() == TypeKind::I128
}

pub fn classify(r#type: Type, shape: AggregateShape) -> Result<Argument, Error> {
    let bytes = storage_bytes(r#type);
    if r#type.kind() == TypeKind::Void {
        return Ok(Argument {
            bank: Bank::General,
            first: 0,
            pieces: 0,
            piece_bytes: 0,
            indirect: false,
        });
    }
    if r#type.kind() == TypeKind::F80 {
        return Err(AArch64Error::new(&ByteString::from_bytes(
            b"x87 values require an x86 target",
        )?)?
        .into());
    }
    if r#type.is_object() {
        if shape.element == AggregateElement::None {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"AArch64 object boundary requires an aggregate shape",
            )?)?
            .into());
        }
        let piece = if shape.element == AggregateElement::F16 {
            2
        } else if shape.element == AggregateElement::F32 {
            4
        } else if shape.element == AggregateElement::F64 {
            8
        } else if shape.element == AggregateElement::F128
            || shape.element == AggregateElement::Vector128
        {
            16
        } else {
            0
        };
        let count = u32::from(shape.count);
        if piece != 0 && (1..=4).contains(&count) && bytes == u64::from(piece * count) {
            return Ok(Argument {
                bank: Bank::Simd,
                first: 0,
                pieces: count,
                piece_bytes: piece,
                indirect: false,
            });
        }
        if bytes > 16 {
            return Ok(Argument {
                bank: Bank::General,
                first: 0,
                pieces: 1,
                piece_bytes: 8,
                indirect: true,
            });
        }
    }
    if r#type.is_float() || r#type.kind() == TypeKind::V128 {
        return Ok(Argument {
            bank: Bank::Simd,
            first: 0,
            pieces: 1,
            piece_bytes: bytes as u32,
            indirect: false,
        });
    }
    Ok(Argument {
        bank: Bank::General,
        first: 0,
        pieces: (bytes.wrapping_add(7) / 8) as u32,
        piece_bytes: 8,
        indirect: false,
    })
}

impl Arguments {
    pub fn next(
        &mut self,
        r#type: Type,
        shape: AggregateShape,
        unnamed: bool,
    ) -> Result<Argument, Error> {
        let mut arg = classify(r#type, shape)?;
        if self.darwin && shape.element == AggregateElement::Empty {
            return Ok(Argument {
                bank: Bank::General,
                first: 0,
                pieces: 0,
                piece_bytes: 0,
                indirect: false,
            });
        }
        let used = if arg.bank == Bank::Simd {
            &mut self.simd
        } else {
            &mut self.general
        };
        let pair = r#type.kind() == TypeKind::I128 && shape.element == AggregateElement::Mixed;
        let alignment = if arg.indirect || pair {
            8
        } else {
            16.min(data_alignment(r#type))
        };
        if !self.darwin && arg.bank == Bank::General && alignment == 16 {
            *used = used.wrapping_add(1) & !1;
        }
        if !(self.darwin && unnamed) && used.wrapping_add(arg.pieces) <= 8 {
            arg.first = *used;
            *used = used.wrapping_add(arg.pieces);
            return Ok(arg);
        }
        *used = 8;
        let packed = self.darwin && !unnamed && !(r#type.is_object() && arg.bank == Bank::General);
        let align = if packed { alignment } else { 8.max(alignment) };
        self.stack = self.stack.wrapping_add(align).wrapping_sub(1) & !align.wrapping_sub(1);
        arg.bank = Bank::Stack;
        arg.first = self.stack;
        let size = if arg.indirect {
            8
        } else {
            storage_bytes(r#type) as u32
        };
        self.stack = self.stack.wrapping_add(if packed {
            size
        } else {
            size.wrapping_add(7) & !7
        });
        Ok(arg)
    }
}
