//! Validation only: exact public production calls with allocator failure injection.
use std::io::{Read, Write};
use std::sync::atomic::Ordering::SeqCst;
use urc_driver::compat::byte_string::ByteString;
use urc_driver::compat::probe_allocator::ProbeAllocator;
use urc_driver::fundamental_type_h::FundamentalType;
use urc_driver::number_literal_h::*;

mod allocations;
use allocations::{ACTIVE, COUNT, FAIL, ProbePolicy, SIZES};
#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy<false>> = ProbeAllocator::new();

fn main() -> std::io::Result<()> {
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input)?;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for n in [
        size_of::<NumberLiteralKind>(),
        align_of::<NumberLiteralKind>(),
        size_of::<NumberDialect>(),
        align_of::<NumberDialect>(),
        size_of::<NumberLiteral>(),
        align_of::<NumberLiteral>(),
        std::mem::offset_of!(NumberLiteral, kind),
        std::mem::offset_of!(NumberLiteral, r#type),
        std::mem::offset_of!(NumberLiteral, binary),
        std::mem::offset_of!(NumberLiteral, suffix_begin),
        std::mem::offset_of!(NumberLiteral, integer),
    ] {
        out.write_all(&(n as u64).to_le_bytes())?;
    }
    let mut number = NumberLiteral {
        kind: NumberLiteralKind::Invalid,
        r#type: FundamentalType::Int,
        binary: false,
        suffix_begin: 0,
        integer: 0,
    };
    let mut value: u64 = 0x123456789abcdef0;
    let mut bytes = [0xa5; 24];
    let mut scratch = ByteString::new();
    let mut pos = 0;
    while pos < input.len() {
        let row = &input[pos..pos + 16];
        let mode = row[0];
        let arg = row[1];
        let reset = row[2] != 0;
        let target = urc_driver::target_model_h::Target(row[3]);
        let fail = i32::from_le_bytes(row[4..8].try_into().unwrap());
        let length = u32::from_le_bytes(row[8..12].try_into().unwrap());
        let size = u32::from_le_bytes(row[12..16].try_into().unwrap()) as usize;
        pos += 16;
        let text = &input[pos..pos + size];
        pos += size;
        if reset {
            scratch = ByteString::new();
            bytes.fill(0xa5);
        }
        FAIL.store(fail as isize, SeqCst);
        COUNT.store(0, SeqCst);
        ACTIVE.store(true, SeqCst);
        let mut bits = BitIntLiteral::default();
        let mut suffix = 0;
        let code = if mode == 0 {
            match ClassifyNumberForTarget(text, length, NumberDialect(arg), target) {
                Ok(n) => {
                    number = n;
                    1
                }
                Err(_) => 2,
            }
        } else if mode == 1 {
            u8::from(UserIntegerValue(text, length, &mut value))
        } else if mode == 3 {
            suffix = BitIntSuffixLength(text, length, NumberDialect(arg));
            if suffix != 0 {
                bits = ClassifyBitInt(text, length - suffix, suffix, NumberDialect(arg));
            }
            1
        } else {
            match ScanFloatingValueForTarget(
                text,
                length,
                FundamentalType(arg),
                &mut scratch,
                &mut bytes,
                target,
            ) {
                Ok(b) => u8::from(b),
                Err(_) => 2,
            }
        };
        ACTIVE.store(false, SeqCst);
        FAIL.store(-1, SeqCst);
        out.write_all(&[
            code,
            number.kind.0,
            number.r#type.0,
            u8::from(number.binary),
        ])?;
        out.write_all(&number.suffix_begin.to_le_bytes())?;
        out.write_all(&number.integer.to_le_bytes())?;
        out.write_all(&value.to_le_bytes())?;
        if mode == 3 {
            out.write_all(&suffix.to_le_bytes())?;
            out.write_all(&bits.low.to_le_bytes())?;
            out.write_all(&bits.high.to_le_bytes())?;
            out.write_all(&[bits.width, u8::from(bits.is_unsigned)])?;
        }
        out.write_all(&bytes)?;
        out.write_all(&(scratch.len() as u64).to_le_bytes())?;
        out.write_all(&(scratch.capacity() as u64).to_le_bytes())?;
        out.write_all(scratch.as_bytes_with_nul())?;
        let count = COUNT.load(SeqCst) as usize;
        out.write_all(&(count as u64).to_le_bytes())?;
        for n in &SIZES[..count] {
            out.write_all(&n.load(SeqCst).to_le_bytes())?;
        }
    }
    out.flush()
}
