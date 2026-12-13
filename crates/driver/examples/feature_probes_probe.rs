//! Validation only: exact feature answers and temporary-string failure traces.
use std::alloc::Layout;
use std::io::{self, Read, Write};
use std::mem::{align_of, offset_of, size_of};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use urc_driver::compat::byte_string::StringError;
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
use urc_driver::feature_probes_h::{
    FeatureModes, IsLanguageFeatureMacro, IsProvidedFeature, LanguageFeatureMacros,
};

static WATCH: AtomicBool = AtomicBool::new(false);
static FAIL_AFTER: AtomicIsize = AtomicIsize::new(-1);
static TRACE: AtomicU64 = AtomicU64::new(0);
struct ProbePolicy;

fn mix(mut hash: u64, mut value: u64) -> u64 {
    for _ in 0..8 {
        hash = (hash ^ (value & 255)).wrapping_mul(1099511628211);
        value >>= 8;
    }
    hash
}

impl AllocationPolicy for ProbePolicy {
    fn allocate(layout: Layout) -> bool {
        if WATCH.load(Ordering::SeqCst) {
            TRACE.store(
                mix(TRACE.load(Ordering::SeqCst), layout.size() as u64),
                Ordering::SeqCst,
            );
            let n = FAIL_AFTER.load(Ordering::SeqCst);
            if n == 0 {
                FAIL_AFTER.store(-1, Ordering::SeqCst);
                return false;
            }
            if n > 0 {
                FAIL_AFTER.fetch_sub(1, Ordering::SeqCst);
            }
        }
        true
    }
    fn deallocate(_pointer: *mut u8, _layout: Layout) {
        if WATCH.load(Ordering::SeqCst) {
            TRACE.store(mix(TRACE.load(Ordering::SeqCst), 0), Ordering::SeqCst);
        }
    }
}

#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy> = ProbeAllocator::new();

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let defaults = FeatureModes::default();
    writeln!(
        out,
        "M {} {} {} {} {} {} {} {}",
        size_of::<FeatureModes>(),
        align_of::<FeatureModes>(),
        offset_of!(FeatureModes, exceptions),
        offset_of!(FeatureModes, rtti),
        u8::from(defaults.exceptions),
        u8::from(defaults.rtti),
        offset_of!(FeatureModes, language),
        defaults.language
    )
    .unwrap();
    for line in input.lines() {
        let mut fields = line.split_whitespace();
        let length: u32 = fields.next().unwrap().parse().unwrap();
        let fail: isize = fields.next().unwrap().parse().unwrap();
        let hex = fields.next().unwrap();
        if length == u32::MAX {
            let language: u8 = hex.parse().unwrap();
            TRACE.store(0, Ordering::SeqCst);
            FAIL_AFTER.store(fail, Ordering::SeqCst);
            WATCH.store(true, Ordering::SeqCst);
            let result = LanguageFeatureMacros(&FeatureModes {
                language,
                ..FeatureModes::default()
            });
            WATCH.store(false, Ordering::SeqCst);
            FAIL_AFTER.store(-1, Ordering::SeqCst);
            let (text, error) = match result {
                Ok(text) => (Some(text), 0),
                Err(StringError::Allocation(_)) => (None, 1),
                Err(StringError::Length(_)) => (None, 2),
            };
            let bytes = text.as_ref().map_or(&[][..], |s| s.as_bytes());
            writeln!(
                out,
                "M {} {} {} {} {}",
                language,
                fail,
                error,
                TRACE.load(Ordering::SeqCst),
                bytes.len()
            )
            .unwrap();
            out.write_all(bytes).unwrap();
            continue;
        }
        let spelling: Vec<u8> = if hex == "-" {
            Vec::new()
        } else {
            (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                .collect()
        };
        for language in [0, 11, 14, 17, 20, 21] {
            for mask in 0..4 {
                let modes = FeatureModes {
                    exceptions: mask & 1 != 0,
                    rtti: mask & 2 != 0,
                    language,
                    ..FeatureModes::default()
                };
                TRACE.store(0, Ordering::SeqCst);
                FAIL_AFTER.store(fail, Ordering::SeqCst);
                WATCH.store(true, Ordering::SeqCst);
                let answer = IsProvidedFeature(&spelling, length, &modes, false);
                WATCH.store(false, Ordering::SeqCst);
                FAIL_AFTER.store(-1, Ordering::SeqCst);
                let (answer, error) = match answer {
                    Ok(answer) => (u8::from(answer), 0),
                    Err(StringError::Allocation(_)) => (0, 1),
                    Err(StringError::Length(_)) => (0, 2),
                };
                writeln!(
                    out,
                    "F {} {} {} {} {} {} {} {} {}",
                    language,
                    u8::from(IsLanguageFeatureMacro(&spelling, length)),
                    mask,
                    fail,
                    answer,
                    error,
                    TRACE.load(Ordering::SeqCst),
                    u8::from(modes.exceptions),
                    u8::from(modes.rtti)
                )
                .unwrap();
            }
        }
    }
}
