//! Validation only: exercise the actual mapped production functions.
use std::io::{Read, Write};
use urc_driver::pp_arithmetic_h::{
    ApplyPPBinary, ApplyPPUnary, IsPPUnaryOperator, PPOperator, PPOperatorPrecedence, PPValue,
};

fn main() -> std::io::Result<()> {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let layout = [
        size_of::<PPValue>(),
        align_of::<PPValue>(),
        std::mem::offset_of!(PPValue, bits),
        std::mem::offset_of!(PPValue, is_unsigned),
        size_of::<PPOperator>(),
        align_of::<PPOperator>(),
    ];
    for value in layout {
        out.write_all(&(value as u64).to_le_bytes())?;
    }
    let names = [
        PPOperator::Plus,
        PPOperator::Minus,
        PPOperator::LogicalNot,
        PPOperator::Complement,
        PPOperator::Multiply,
        PPOperator::Divide,
        PPOperator::Modulo,
        PPOperator::Add,
        PPOperator::Subtract,
        PPOperator::ShiftLeft,
        PPOperator::ShiftRight,
        PPOperator::Less,
        PPOperator::Greater,
        PPOperator::LessEqual,
        PPOperator::GreaterEqual,
        PPOperator::Equal,
        PPOperator::NotEqual,
        PPOperator::BitAnd,
        PPOperator::BitXor,
        PPOperator::BitOr,
        PPOperator::LogicalAnd,
        PPOperator::LogicalOr,
    ];
    for op in names {
        out.write_all(&[op.0])?;
    }
    for byte in 0..=255 {
        let op = PPOperator(byte);
        out.write_all(&[u8::from(IsPPUnaryOperator(op))])?;
        out.write_all(&PPOperatorPrecedence(op).to_le_bytes())?;
    }
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input)?;
    let mut result = PPValue {
        bits: 0xabcdef0123456789,
        is_unsigned: true,
    };
    let (rows, remainder) = input.as_chunks::<29>();
    for row in rows {
        let mode = row[0];
        let op = PPOperator(row[1]);
        let left = PPValue {
            bits: u64::from_le_bytes(row[4..12].try_into().unwrap()),
            is_unsigned: row[2] != 0,
        };
        let right = PPValue {
            bits: u64::from_le_bytes(row[12..20].try_into().unwrap()),
            is_unsigned: row[3] != 0,
        };
        if mode < 5 {
            result = PPValue {
                bits: u64::from_le_bytes(row[20..28].try_into().unwrap()),
                is_unsigned: row[28] != 0,
            };
        }
        let ok = match mode {
            0 => ApplyPPUnary(op, left, &mut result),
            1 => ApplyPPBinary(op, left, right, &mut result),
            2 => {
                result = left;
                ApplyPPUnary(op, result, &mut result)
            }
            3 => {
                result = left;
                ApplyPPBinary(op, result, right, &mut result)
            }
            4 => {
                result = right;
                ApplyPPBinary(op, left, result, &mut result)
            }
            5 => ApplyPPUnary(op, result, &mut result),
            6 => ApplyPPBinary(op, result, right, &mut result),
            _ => std::process::exit(3),
        };
        out.write_all(&[u8::from(ok), u8::from(result.is_unsigned)])?;
        out.write_all(&result.bits.to_le_bytes())?;
    }
    out.flush()?;
    if !remainder.is_empty() {
        std::process::exit(2);
    }
    Ok(())
}
