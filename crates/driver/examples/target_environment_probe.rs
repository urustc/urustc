//! Validation only: observe the actual mapped public functions and option state.
use compat::byte_string::{ByteString, StringError};
use std::alloc::Layout;
use std::io::Read;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering::SeqCst};
use urc_driver::compat;
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
use urc_driver::failure::Failure;
static ACTIVE: AtomicBool = AtomicBool::new(false);
static FAIL: AtomicIsize = AtomicIsize::new(-1);
static COUNT: AtomicU64 = AtomicU64::new(0);
struct ProbePolicy;
impl AllocationPolicy for ProbePolicy {
    fn allocate(_layout: Layout) -> bool {
        if ACTIVE.load(SeqCst) {
            COUNT.fetch_add(1, SeqCst);
            let n = FAIL.load(SeqCst);
            if n == 0 {
                FAIL.store(-1, SeqCst);
                return false;
            }
            if n > 0 {
                FAIL.fetch_sub(1, SeqCst);
            }
        }
        true
    }
}
#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy> = ProbeAllocator::new();
fn unhex(s: &str) -> Vec<u8> {
    if s == "-" {
        Vec::new()
    } else {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }
}
fn hex(s: &[u8]) -> String {
    if s.is_empty() {
        return "-".into();
    }
    let mut out = String::with_capacity(s.len() * 2);
    for &b in s {
        out.push(b"0123456789abcdef"[(b >> 4) as usize] as char);
        out.push(b"0123456789abcdef"[(b & 15) as usize] as char);
    }
    out
}
fn string_state(s: &ByteString) {
    print!(" {} {}", hex(s.as_bytes()), s.capacity());
}
fn profile(target: model::Target) {
    let description = model::describe(target);
    let layout = description.layout;
    let optimization = model::optimization_model(target);
    let abi = model::cxx_abi(target);
    let fields = [
        description.architecture.0,
        description.environment.0,
        description.object_format.0,
        description.calling_convention.0,
        layout.pointer_bytes,
        layout.long_bytes,
        layout.long_double_bytes,
        layout.long_double_alignment,
        layout.long_double_format.0,
        layout.byte_order.0,
        u8::from(optimization.scaled_memory_operands),
        u8::from(optimization.locals_survive_calls),
        u8::from(optimization.floating_literal_loads),
        u8::from(optimization.packed_i32_multiply),
        optimization.floating_registers,
        u8::from(optimization.pairs_float_stores),
        abi.word_bytes,
        abi.member_function_tag.0,
        u8::from(abi.indirect_member_function),
        u8::from(abi.structor_returns_this),
        abi.guard_bytes,
        u8::from(model::has_gnu_sincos(target)),
        u8::from(model::aggregate_integer_carriers(target)),
        u8::from(model::needs_aggregate_shape(target)),
        u8::from(model::pointer_va_list(target)),
        u8::from(model::is_darwin(target)),
        u8::from(model::is_aarch64(target)),
        u8::from(model::is_i386(target)),
        u8::from(model::is_wasm(target)),
    ];
    for value in fields {
        print!(" {value}");
    }
    print!(
        " {} {} {}",
        model::lowir_spelling(target).to_str().unwrap(),
        model::default_new_alignment(target),
        model::bit_int_max_width
    );
    for width in [0, 1, 8, 9, 16, 17, 32, 33, 64, 65, 128] {
        print!(
            " {} {}",
            model::bit_int_bytes(width),
            model::bit_int_alignment(target, width)
        );
    }
    for bytes in [0, 1, 2, 3, 4, 7, 8, 9, 16, u64::MAX] {
        print!(" {}", u8::from(model::is_inline_atomic_size(bytes)));
    }
    for fundamental in 0..=urc_driver::fundamental_type_h::FundamentalType::StorageHalf.0 {
        let ty = urc_driver::fundamental_type_h::FundamentalType(fundamental);
        print!(
            " {} {} {}",
            urc_driver::fundamental_type_cpp::FundamentalTypeSize(ty),
            urc_driver::fundamental_type_cpp::FundamentalTypeSizeForTarget(ty, target),
            urc_driver::fundamental_type_cpp::FloatingRepresentationForTarget(ty, target).0
        );
    }
}

fn main() {
    use urc_driver::{
        aarch64_environment_h,
        feature_probes_h::{IsLanguageFeatureMacro, IsProvidedFeature, LanguageFeatureMacros},
        host_environment_h as host,
        integer_predefines_h::target_integer_predefines,
        preprocessor_h::PreprocessorOptions,
        source_language_h::{CEdition, SourceLanguage},
        target_h::*,
        wasm_environment_h,
    };
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let mut words = input.split_whitespace();
    while let Some(initial) = words.next() {
        let mut target = Target(initial.parse().unwrap());
        let command = unhex(words.next().unwrap());
        let options: u32 = words.next().unwrap().parse().unwrap();
        let n: usize = words.next().unwrap().parse().unwrap();
        let mut o = PreprocessorOptions::new();
        o.command_line.assign(&command).unwrap();
        o.host_predefines.assign(b"host sentinel").unwrap();
        o.builtin_declarations.assign(b"builtin sentinel").unwrap();
        o.language = if options & 1 == 0 {
            SourceLanguage::Cxx
        } else {
            SourceLanguage::C
        };
        o.strict = options & 2 != 0;
        o.short_wchar = options & 4 != 0;
        o.c_edition = if options & 256 != 0 {
            CEdition::C90
        } else if options & 8 != 0 {
            CEdition::C23
        } else {
            CEdition::C17
        };
        o.cxx_edition = if o.language == SourceLanguage::C {
            0
        } else if options & 16 != 0 {
            20
        } else {
            11
        };
        o.popcnt = true;
        o.sse_level = 4;
        o.modes.exceptions = options & 32 == 0;
        o.modes.rtti = options & 512 == 0;
        o.modes.pedantic_errors = options & 128 != 0;
        let atomics = options & 64 == 0;
        let mut includes = host::StandardIncludes::All;
        let mut error = ByteString::new();
        for (paths, entries) in [
            (&mut o.system_include_paths, &[b"./included".as_slice()][..]),
            (
                &mut o.include_paths,
                &[b"./alias".as_slice(), b"./other"][..],
            ),
            (
                &mut o.quote_include_paths,
                &[b"./included".as_slice(), b"./other", b"./other/."][..],
            ),
        ] {
            for path in entries {
                compat::vector::emplace_string_bytes(paths, path).unwrap();
            }
        }
        for _ in 0..n {
            let op = words.next().unwrap();
            let value = ByteString::from_bytes(&unhex(words.next().unwrap())).unwrap();
            let fail: isize = words.next().unwrap().parse().unwrap();
            let mut scalar = -1;
            let mut code = 0;
            let mut answer = ByteString::new();
            let mut borrowed = None;
            COUNT.store(0, SeqCst);
            FAIL.store(fail, SeqCst);
            ACTIVE.store(true, SeqCst);
            let result: Result<(), StringError> = (|| {
                match op {
                    "p" => scalar = i32::from(parse_target(&value, &mut target)?),
                    "c" => match host::configure_target_environment(&mut o, target, atomics) {
                        Ok(()) => (),
                        Err(Failure::Allocation(e)) => return Err(e.into()),
                        Err(Failure::Other(e)) => {
                            return Err(StringError::Length(e));
                        }
                        Err(Failure::Invocation(_)) => code = 3,
                        Err(_) => unreachable!(),
                    },
                    "h" => {
                        scalar = i32::from(host::add_host_environment(
                            &mut o, target, includes, &value, &mut error,
                        )?)
                    }
                    "q" => answer = host::host_query(&value)?,
                    "s" => scalar = i32::from(host::host_stdlib_selected(&value)?),
                    "F" | "X" | "M" => {
                        o.modes.language = o.cxx_edition;
                        o.modes.c_edition = o.c_edition;
                        if op == "M" {
                            answer = LanguageFeatureMacros(&o.modes)?;
                        } else {
                            scalar = i32::from(IsProvidedFeature(
                                value.as_bytes(),
                                value.len() as u32,
                                &o.modes,
                                op == "X",
                            )?);
                        }
                    }
                    "R" => {
                        scalar =
                            i32::from(IsLanguageFeatureMacro(value.as_bytes(), value.len() as u32))
                    }
                    "d" => (),
                    "l" => {
                        scalar = i32::from(host::select_standard_includes(&value, &mut includes))
                    }
                    "i" => borrowed = Some(target_integer_predefines(target)?),
                    "j" => {
                        let first = target_integer_predefines(target)?;
                        let other = target_integer_predefines(Target(value.as_bytes()[0]))?;
                        scalar = i32::from(std::ptr::eq(&*first, &*other));
                        borrowed = Some(first);
                    }
                    "u" => host::prune_include_paths(&mut o)?,
                    "a" | "w" => {
                        let ends = value.as_bytes();
                        let middle = ends.iter().position(|&b| b == b':').unwrap();
                        let sysroot = ByteString::from_bytes(&ends[..middle])?;
                        let resource = ByteString::from_bytes(&ends[middle + 1..])?;
                        o.target = target;
                        if op == "a" {
                            aarch64_environment_h::add_aarch64_headers(
                                &mut o, &sysroot, &resource, includes,
                            )?;
                        } else {
                            wasm_environment_h::add_wasm_headers(
                                &mut o, &sysroot, &resource, includes,
                            )?;
                        }
                    }
                    _ => unreachable!(),
                }
                Ok(())
            })();
            ACTIVE.store(false, SeqCst);
            FAIL.store(-1, SeqCst);
            match result {
                Ok(()) => (),
                Err(StringError::Allocation(_)) => code = 1,
                Err(StringError::Length(_)) => code = 2,
            }
            print!(
                "{op} {} {code} {scalar} {} {} {} {} {} {} {} {} {}",
                COUNT.load(SeqCst),
                target.0,
                o.target.0,
                hex(target_name(target).to_bytes()),
                hex(target_name(host_target()).to_bytes()),
                includes as u32,
                o.modes.language,
                u8::from(o.hosted),
                u8::from(o.atomics_enabled),
                u8::from(o.popcnt),
            );
            print!(" {}", o.sse_level);
            for s in [
                &o.command_line,
                &o.host_predefines,
                &o.builtin_declarations,
                &o.missing_headers_note,
                &error,
            ] {
                string_state(s);
            }
            string_state(borrowed.as_deref().unwrap_or(&answer));
            for paths in [
                &o.system_include_paths,
                &o.include_paths,
                &o.quote_include_paths,
            ] {
                print!(" {}", paths.len());
                for path in paths {
                    string_state(path);
                }
            }
            if op == "d" {
                profile(target);
            }
            println!();
        }
    }
}

use urc_driver::{self, target_model_h as model};
