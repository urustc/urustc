//! Exact-behavior validation only; compiler tools do not use this executable.
use std::alloc::Layout;
use std::ffi::CStr;
use std::io::{self, Read};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU8, Ordering};
use urc_driver::arena_h::{Arena, MonotonicArena};
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
use urc_driver::compat::{BadAlloc, RuntimeError};
use urc_driver::identifier_table_h::{Identifier, IdentifierTable, InternError, InternErrorKind};
use urc_driver::macro_definition_cpp::MakeBuiltinMacro;
use urc_driver::macro_definition_h::BuiltinMacro;
use urc_driver::source_language_h::SourceLanguage;
use urc_driver::token_kind_h::*;
use urc_driver::tool_errors_h::{InputOutputError, InvocationError, LimitError};
static LANGUAGE: AtomicU8 = AtomicU8::new(0);
static CXX20: AtomicBool = AtomicBool::new(false);

static FAIL_AFTER: AtomicIsize = AtomicIsize::new(-1);
struct ProbePolicy;
impl AllocationPolicy for ProbePolicy {
    fn allocate(_layout: Layout) -> bool {
        let remaining = FAIL_AFTER.load(Ordering::SeqCst);
        if remaining == 0 {
            FAIL_AFTER.store(-1, Ordering::SeqCst);
            return false;
        }
        if remaining > 0 {
            FAIL_AFTER.fetch_sub(1, Ordering::SeqCst);
        }
        true
    }
}
#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy> = ProbeAllocator::new();

fn unhex(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
fn hex(s: &[u8]) -> String {
    if s.is_empty() {
        return "-".into();
    }
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn report(identifier: &Identifier, count: u32, reserved: usize, same: bool) {
    let mut kind = TokenKind::OP_ARROW;
    let simple = identifier.simple_token(&mut kind);
    // The byte immediately after length, even when the spelling contains an
    // earlier null: the C string starting there begins with it.
    let terminated = identifier
        .spelling_suffix_cstr(identifier.length() as usize)
        .to_bytes_with_nul()[0];
    println!(
        "I {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
        identifier.id(),
        identifier.hash(),
        identifier.length(),
        identifier.keyword(),
        u8::from(simple),
        kind.0,
        identifier.parameter_slot.get(),
        identifier.role.get(),
        u8::from(!identifier.r#macro.ptr().is_null()),
        identifier.macro_open_serial.get(),
        u8::from(terminated == 0),
        count,
        reserved,
        u8::from(same),
        hex(identifier.spelling_bytes())
    );
}
fn error(source: &[u8], string_overload: bool, fail: isize, ty: u32) {
    let mut message = source.to_vec();
    message.push(0);
    let cstr = CStr::from_bytes_until_nul(&message).unwrap();
    FAIL_AFTER.store(fail, Ordering::SeqCst);
    let result: Result<RuntimeError, BadAlloc> = match ty {
        0 => if string_overload {
            InvocationError::from_string(source)
        } else {
            InvocationError::from_cstr(cstr)
        }
        .map(|e| e.0),
        1 => if string_overload {
            InputOutputError::from_string(source)
        } else {
            InputOutputError::from_cstr(cstr)
        }
        .map(|e| e.0),
        2 => if string_overload {
            LimitError::from_string(source)
        } else {
            LimitError::from_cstr(cstr)
        }
        .map(|e| e.0),
        _ => unreachable!(),
    };
    FAIL_AFTER.store(-1, Ordering::SeqCst);
    message.fill(b'!');
    match result {
        Ok(e) => println!("E {}", hex(e.what().to_bytes())),
        Err(_) => println!("E bad_alloc"),
    }
}
fn fault(mode: u32) {
    let mut arena_owner = Arena::new();
    let arena = MonotonicArena::from_mut(&mut arena_owner);
    if mode == 0 {
        FAIL_AFTER.store(0, Ordering::SeqCst);
        let result = IdentifierTable::new_for_language(arena, language(), cxx20());
        FAIL_AFTER.store(-1, Ordering::SeqCst);
        assert!(result.is_err());
        println!("X ctor {}", arena.bytes_reserved());
        return;
    }
    let table = IdentifierTable::new_for_language(arena, language(), cxx20()).unwrap();
    let text = [b'x'; 64];
    let mut before = ptr::null_mut();
    let mut kept = None;
    if mode == 2 {
        arena.allocate(16320, 1).unwrap();
        before = arena.allocate(0, 1).unwrap();
    }
    if mode == 3 {
        for i in 0..512 {
            let s = format!("grow{i}");
            let identifier = table.intern_bytes(s.as_bytes()).unwrap();
            if i == 0 {
                kept = Some(identifier);
            }
        }
        arena.allocate(200000, 1).unwrap();
        arena.allocate(2, 1).unwrap();
        before = arena.allocate(0, 1).unwrap();
    }
    FAIL_AFTER.store(0, Ordering::SeqCst);
    let result = table.intern_bytes(&text);
    FAIL_AFTER.store(-1, Ordering::SeqCst);
    // The thrown object is held, as the enum result was, across the retry below.
    let result = result.map_err(InternError::into_kind);
    assert!(matches!(result, Err(InternErrorKind::Allocation(_))));
    let delta = if before.is_null() {
        0
    } else {
        arena.allocate(0, 1).unwrap().addr() - before.addr()
    };
    let id = kept.map_or(0, Identifier::id);
    println!(
        "X {} {} {} {} {}",
        mode,
        table.size(),
        arena.bytes_reserved(),
        delta,
        id
    );
    let retry_id = table.intern_bytes(&text).unwrap().id();
    println!(
        "X retry {} {} {}",
        retry_id,
        table.size(),
        arena.bytes_reserved()
    );
    if let Some(kept) = kept {
        let found = table.intern_bytes(b"grow0").unwrap();
        println!("X kept {}", u8::from(ptr::eq(found, kept)));
    }
}
fn language() -> SourceLanguage {
    SourceLanguage(LANGUAGE.load(Ordering::SeqCst))
}
fn cxx20() -> bool {
    CXX20.load(Ordering::SeqCst)
}

fn main() {
    LANGUAGE.store(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "0".into())
            .parse()
            .unwrap(),
        Ordering::SeqCst,
    );
    CXX20.store(
        std::env::args().nth(2).unwrap_or_else(|| "0".into()) != "0",
        Ordering::SeqCst,
    );
    println!(
        "layout {} {} {}",
        std::mem::size_of::<Identifier>(),
        std::mem::align_of::<Identifier>(),
        std::mem::offset_of!(Identifier, macro_open_serial)
    );
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut words = input.split_whitespace();
    let mut arena_owner = Arena::new();
    let arena = MonotonicArena::from_mut(&mut arena_owner);
    // "M" links a definition from its own arena of the same brand, so the
    // identifier arena reserves what it does under the C++ probe's
    // never-dereferenced sentinel.
    let mut macro_owner = Arena::new();
    let macros = MonotonicArena::from_mut(&mut macro_owner);
    let mut records: Vec<&Identifier> = Vec::new();
    {
        let table = IdentifierTable::new_for_language(arena, language(), cxx20()).unwrap();
        println!("language {}", table.language().0);
        while let Some(op) = words.next() {
            match op {
                "K" => {
                    let n = words.next().unwrap().parse::<u8>().unwrap();
                    let k = TokenKind(n);
                    let p = TokenKindSpelling(k);
                    let a = TokenKindSpelling_alternative(k, true);
                    println!(
                        "K {} {} {} {} {} {} {}",
                        n,
                        TokenKindName(k).to_str().unwrap(),
                        p.to_str().unwrap(),
                        a.to_str().unwrap(),
                        u8::from(IsAssignmentOperator(k)),
                        u8::from(IsAlternativeSpelling(
                            p.to_bytes(),
                            p.to_bytes().len() as u32
                        )),
                        u8::from(IsAlternativeSpelling(
                            a.to_bytes(),
                            a.to_bytes().len() as u32
                        ))
                    );
                }
                "F" => {
                    let s = unhex(words.next().unwrap());
                    let mut kind = TokenKind(words.next().unwrap().parse().unwrap());
                    let found = FindSimpleToken(&s, s.len() as u32, &mut kind);
                    println!(
                        "F {} {} {}",
                        u8::from(found),
                        kind.0,
                        u8::from(IsAlternativeSpelling(&s, s.len() as u32))
                    );
                }
                "S" => {
                    let keyword = words.next().unwrap().parse().unwrap();
                    let mut kind = TokenKind(words.next().unwrap().parse().unwrap());
                    // The static empty C string is a live spelling of
                    // length zero; simple_token reads only the keyword.
                    let id = Identifier::from_static(c"", 0, 0, 0, keyword);
                    let simple = id.simple_token(&mut kind);
                    println!("S {} {}", u8::from(simple), kind.0);
                }
                "I" => {
                    let s = unhex(words.next().unwrap());
                    let identifier = table.intern_bytes(&s).unwrap();
                    let id = identifier.id() as usize;
                    let same = if id < records.len() {
                        ptr::eq(records[id], identifier)
                    } else {
                        true
                    };
                    if id == records.len() {
                        records.push(identifier);
                    }
                    report(identifier, table.size(), arena.bytes_reserved(), same);
                }
                "M" => {
                    let id: usize = words.next().unwrap().parse().unwrap();
                    let identifier = records[id];
                    let node = table.intern_node(identifier.spelling_bytes()).unwrap();
                    assert!(ptr::eq(node.as_ref(), identifier));
                    let definition = MakeBuiltinMacro(macros, node, BuiltinMacro::File).unwrap();
                    node.set_link(|id| &id.r#macro, Some(definition));
                    identifier.parameter_slot.set(65535);
                    identifier.role.set(255);
                    identifier.macro_open_serial.set(u32::MAX);
                    println!("M");
                }
                "E" => {
                    let ty = words.next().unwrap().parse().unwrap();
                    let overload = words.next().unwrap() != "0";
                    let fail = words.next().unwrap().parse().unwrap();
                    let s = unhex(words.next().unwrap());
                    error(&s, overload, fail, ty);
                }
                "X" => fault(words.next().unwrap().parse().unwrap()),
                _ => panic!("unknown probe command"),
            }
        }
    }
    for identifier in &records {
        report(
            identifier,
            records.len() as u32,
            arena.bytes_reserved(),
            true,
        );
    }
    let fresh = IdentifierTable::new_for_language(arena, language(), cxx20()).unwrap();
    let fresh_id = fresh.intern_bytes(b"auto").unwrap().id();
    println!("fresh {} {}", fresh_id, fresh.size());
}
