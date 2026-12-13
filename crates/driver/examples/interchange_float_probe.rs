//! Validation only: exact public production calls with allocator failure injection.
use std::alloc::Layout;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering::SeqCst};
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
use urc_driver::extended_float_h::{LoadExtended80Binary64, StoreExtended80Binary64};
use urc_driver::interchange_float_h::*;

static ACTIVE: AtomicBool = AtomicBool::new(false);
static FAIL: AtomicIsize = AtomicIsize::new(-1);
static COUNT: AtomicU64 = AtomicU64::new(0);
static HASH: AtomicU64 = AtomicU64::new(0);
struct ProbePolicy;
impl AllocationPolicy for ProbePolicy {
    fn allocate(layout: Layout) -> bool {
        if ACTIVE.load(SeqCst) {
            COUNT.fetch_add(1, SeqCst);
            HASH.store(
                HASH.load(SeqCst).wrapping_mul(0x100000001b3) ^ layout.size() as u64,
                SeqCst,
            );
            let fail = FAIL.load(SeqCst);
            if fail == 0 {
                FAIL.store(-1, SeqCst);
                return false;
            }
            if fail > 0 {
                FAIL.fetch_sub(1, SeqCst);
            }
        }
        true
    }
}
#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy> = ProbeAllocator::new();

fn main() -> std::io::Result<()> {
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input)?;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for x in [
        size_of::<InterchangeFormat>(),
        align_of::<InterchangeFormat>(),
        std::mem::offset_of!(InterchangeFormat, precision),
        std::mem::offset_of!(InterchangeFormat, max_exponent),
    ] {
        out.write_all(&(x as u64).to_le_bytes())?;
    }
    let formats = [kBinary16, kBinary128, kBFloat16];
    for f in formats {
        out.write_all(&f.precision.to_le_bytes())?;
        out.write_all(&f.max_exponent.to_le_bytes())?;
    }
    let mut pos = 0;
    let mut low = 0x123456789abcdef0;
    let mut high = 0xfedcba9876543210;
    while pos < input.len() {
        let row = &input[pos..pos + 36];
        let mode = row[0];
        let f = &formats[row[1] as usize];
        let negative = row[2] != 0;
        let fail = i32::from_le_bytes(row[4..8].try_into().unwrap());
        let ml = u64::from_le_bytes(row[8..16].try_into().unwrap());
        let mh = u64::from_le_bytes(row[16..24].try_into().unwrap());
        let exp = i64::from_le_bytes(row[24..32].try_into().unwrap());
        let length = u32::from_le_bytes(row[32..36].try_into().unwrap());
        pos += 36;
        let text = &input[pos..pos + length as usize];
        pos += length as usize;
        FAIL.store(fail as isize, SeqCst);
        COUNT.store(0, SeqCst);
        HASH.store(0, SeqCst);
        ACTIVE.store(true, SeqCst);
        let result = match mode {
            0 => ScanInterchangeValue(text, length, f, &mut low, &mut high),
            2 => {
                let mut bytes = [0; 16];
                bytes[..8].copy_from_slice(&ml.to_ne_bytes());
                bytes[8..].copy_from_slice(&mh.to_ne_bytes());
                LoadExtended80Binary64(&bytes).map(|value| {
                    low = value.to_bits();
                    high = 0;
                    true
                })
            }
            3 => {
                let mut bytes = [0; 16];
                StoreExtended80Binary64(f64::from_bits(ml), &mut bytes);
                low = u64::from_ne_bytes(bytes[..8].try_into().unwrap());
                high = u64::from_ne_bytes(bytes[8..].try_into().unwrap());
                Ok(true)
            }
            4 => RoundInterchangeValue(negative, ml, mh, exp, &kExtended80, &mut low, &mut high),
            _ => RoundInterchangeValue(negative, ml, mh, exp, f, &mut low, &mut high),
        };
        ACTIVE.store(false, SeqCst);
        FAIL.store(-1, SeqCst);
        let code = match result {
            Ok(false) => 0,
            Ok(true) => 1,
            Err(_) => 2,
        };
        out.write_all(&[code])?;
        for value in [low, high, COUNT.load(SeqCst), HASH.load(SeqCst)] {
            out.write_all(&value.to_le_bytes())?;
        }
    }
    out.flush()
}
