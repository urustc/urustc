//! Validation only: frozen source-stack branch/state/lifetime differential driver.
#![allow(dead_code, non_snake_case, non_upper_case_globals)]
use urc_driver::compat::byte_string::{ByteString, StringError};
use urc_driver::{
    arena_h, hide_sets_h, identifier_table_h, macro_definition_h, pp_lexer_h, pp_token_cursor_h,
    pp_token_h, preprocess_error_h, preprocessor_names_h, source_buffer_h, source_files_h,
    telemetry_h,
};
use urc_driver::{compat, source_frames};
#[path = "../../frontend-cpp/src/preprocess/macro/macro_expander.rs"]
mod macro_expander_h;
use urc_driver::embedded_resource_h;
#[path = "../../frontend-cpp/src/preprocess/source/source_stack/tokenization.rs"]
mod source_stack_cpp;
#[path = "../../frontend-cpp/src/preprocess/source/source_stack.rs"]
mod source_stack_h;
use arena_h::{MonotonicArena, with_co_arena};
use identifier_table_h::{Identifier, IdentifierTable, InternError, InternErrorKind};
use macro_expander_h::{ExpansionFailure, ExpansionFailureKind, ExpansionInput};
use pp_token_h::*;
use preprocessor_names_h::PreprocessorNames;
use source_buffer_h::{SourceFailure, SourceFailureKind};
use source_files_h::*;
use source_stack_h::*;
use std::alloc::Layout;
use std::cell::Cell;
use std::io::{self, Read};
use std::sync::atomic::{AtomicIsize, Ordering};
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
static FAIL_AFTER: AtomicIsize = AtomicIsize::new(-1);
struct ProbePolicy;
impl AllocationPolicy for ProbePolicy {
    fn allocate(_layout: Layout) -> bool {
        let n = FAIL_AFTER.load(Ordering::SeqCst);
        if n == 0 {
            FAIL_AFTER.store(-1, Ordering::SeqCst);
            return false;
        }
        if n > 0 {
            FAIL_AFTER.fetch_sub(1, Ordering::SeqCst);
        }
        true
    }
}
#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy> = ProbeAllocator::new();

fn mix(mut h: u64, mut v: u64) -> u64 {
    for _ in 0..8 {
        h = (h ^ (v & 255)).wrapping_mul(1099511628211);
        v >>= 8;
    }
    h
}
fn hash(p: &[u8]) -> u64 {
    let mut h = mix(14695981039346656037, p.len() as u64);
    for &c in p {
        h = mix(h, c as u64);
    }
    h
}
fn string(p: &[u8]) -> ByteString {
    ByteString::from_bytes(p).unwrap()
}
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
fn ident(p: Option<&Identifier>) -> u64 {
    match p {
        None => 0,
        Some(id) => id.id() as u64 + 1,
    }
}
fn token(mut h: u64, t: &StablePPToken<'_>, spelling: bool) -> u64 {
    for value in [
        t.kind().0 as u64,
        t.flags() as u64,
        t.punctuator() as u64,
        t.begin() as u64,
        t.end() as u64,
        t.len() as u64,
    ] {
        h = mix(h, value);
    }
    h = mix(h, ident(t.identifier()));
    h = mix(h, t.hide_set() as u64);
    h = mix(h, t.origin() as u64);
    if spelling {
        h = mix(h, hash(t.spelling()));
    }
    h
}
fn frame_hash(mut h: u64, f: &SourceFrame<'_>) -> u64 {
    for v in [
        f.inclusion as u64,
        f.base as u64,
        f.conditional_depth as u64,
        f.search_index as u32 as u64,
        f.at_line_start.get() as u64,
        f.guard_state.get().0 as u64,
    ] {
        h = mix(h, v);
    }
    h = mix(h, ident(f.guard.get()));
    mix(h, f.guard_depth.get() as u64)
}
struct Observer {
    h: Cell<u64>,
    calls: Cell<u32>,
    fail: u32,
}
impl<'tu> SourceFrameObserver<'tu> for Observer {
    fn leaving_file(&self, f: &SourceFrame<'tu>) -> Result<(), ExpansionFailure> {
        let calls = self.calls.get() + 1;
        self.calls.set(calls);
        let mut h = frame_hash(self.h.get(), f);
        let file = f.file;
        h = mix(h, file.physical_line(u32::MAX)? as u64);
        h = mix(h, file.physical_column(u32::MAX)? as u64);
        if f.guard_state.get() == GuardState::Closed {
            file.set_guard(f.guard.get());
        }
        h = mix(h, ident(file.guard()));
        self.h.set(h);
        if calls == self.fail {
            return Err(ExpansionFailure::Preprocess(
                preprocess_error_h::PreprocessError::new(f.base, c"observer failure")?,
            ));
        }
        Ok(())
    }
}
fn state(
    mut h: u64,
    s: &SourceStack<'_, '_>,
    files: &SourceFiles<'_>,
    ids: &IdentifierTable<'_>,
    arena: MonotonicArena<'_>,
    o: &Observer,
) -> u64 {
    for v in [
        s.depth() as u64,
        s.has_peeked_ as u64,
        s.line_mode_ as u64,
        s.line_ended_ as u64,
        s.at_directive() as u64,
        s.at_end() as u64,
        s.allow_va_args_ as u64,
        s.hosted_ as u64,
        s.cxx_edition_ as u64,
        s.conditional_escapes_ as u64,
        s.digit_separators_ as u64,
        s.binary_exponents_ as u64,
        s.directive_location() as u64,
    ] {
        h = mix(h, v);
    }
    #[cfg(not(feature = "telemetry-off"))]
    {
        h = mix(h, s.tokens_read());
    }
    #[cfg(feature = "telemetry-off")]
    {
        let _ = s.tokens_read();
        h = mix(h, 0);
    }
    h = token(h, &s.token_, false);
    h = token(h, &s.peeked_, false);
    for f in &s.frames_ {
        h = frame_hash(h, f.get());
    }
    for v in [
        files.inclusion_count() as u64,
        ids.size() as u64,
        arena.bytes_reserved() as u64,
        o.calls.get() as u64,
        o.h.get(),
    ] {
        h = mix(h, v);
    }
    for i in 0..files.inclusion_count() {
        let f = &*files.inclusion(i);
        for v in [
            f.base as u64,
            f.parent as u64,
            f.included_at as u64,
            hash(f.presumed_name.as_bytes()),
        ] {
            h = mix(h, v);
        }
    }
    h
}
// Each thrown object is caught by value. One without an arm is thrown again
// inside its owner, so the panic text is that of the whole object.
fn error(e: ExpansionFailure) -> (u32, u64) {
    let preprocess = |e: preprocess_error_h::PreprocessError| {
        (
            3,
            mix(hash(e.runtime_error.what().to_bytes()), e.location() as u64),
        )
    };
    match e.into_kind() {
        ExpansionFailureKind::Allocation(_)
        | ExpansionFailureKind::String(StringError::Allocation(_)) => (1, 0),
        ExpansionFailureKind::Source(e) => match e.into_kind() {
            SourceFailureKind::Allocation(_)
            | SourceFailureKind::String(StringError::Allocation(_)) => (1, 0),
            SourceFailureKind::Lexical(e) => (
                2,
                mix(hash(e.runtime_error.what().to_bytes()), e.offset() as u64),
            ),
            e => unexpected(ExpansionFailureKind::Source(SourceFailure::throw(e))),
        },
        ExpansionFailureKind::Files(e) => match e.into_kind() {
            SourceFilesFailureKind::Allocation(_)
            | SourceFilesFailureKind::String(StringError::Allocation(_)) => (1, 0),
            SourceFilesFailureKind::Preprocess(e) => preprocess(e),
            e => unexpected(ExpansionFailureKind::Files(SourceFilesFailure::throw(e))),
        },
        ExpansionFailureKind::Intern(e) => match e.into_kind() {
            InternErrorKind::Allocation(_) => (1, 0),
            e => unexpected(ExpansionFailureKind::Intern(InternError::throw(e))),
        },
        ExpansionFailureKind::Preprocess(e) => preprocess(e),
        e => unexpected(e),
    }
}
fn unexpected(e: ExpansionFailureKind) -> ! {
    panic!("unexpected probe error: {e:?}")
}
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    for row in input.lines() {
        let a: Vec<_> = row.split_whitespace().collect();
        let mode: u32 = a[0].parse().unwrap();
        let step: isize = a[1].parse().unwrap();
        let fail: isize = a[2].parse().unwrap();
        let observer_fail: u32 = a[3].parse().unwrap();
        with_co_arena::<Identifier, SourceFileData, _>(|arena, pool| {
            let files = SourceFiles::new(pool);
            let ids = IdentifierTable::new_for_language(
                arena,
                if mode & 4 != 0 {
                    source_language_h::SourceLanguage::C
                } else {
                    source_language_h::SourceLanguage::Cxx
                },
                mode & 8 != 0,
            )
            .unwrap();
            let names = PreprocessorNames::new(&ids, mode & 4 != 0).unwrap();
            let observer = Observer {
                h: Cell::new(0),
                calls: Cell::new(0),
                fail: observer_fail,
            };
            let root = files
                .add_text(string(b"root"), string(&unhex(a[4])))
                .unwrap();
            let child = files
                .add_text(string(b"child"), string(&unhex(a[5])))
                .unwrap();
            let mut stack = SourceStack::new(&files, &ids, arena, &names, &observer);
            stack.set_hosted(mode & 1 != 0);
            stack.set_cxx20(mode & 8 != 0);
            stack.set_conditional_escapes(mode & 16 != 0);
            stack.set_number_syntax(mode & 32 != 0, mode & 64 != 0);
            stack.allow_va_args(mode & 2 != 0);
            if let Err(e) = stack.enter(root, string(b"root"), 0, -1, kNoLocation) {
                let (kind, message) = error(e);
                println!(
                    "INIT {} {} {} {}",
                    kind,
                    message,
                    files.inclusion_count(),
                    arena.bytes_reserved()
                );
                return;
            }
            let mut saved = Vec::with_capacity(a[6].len());
            let mut h = 0;
            let mut errors = 0;
            let lexer = stack
                .current()
                .with_lexer(|l| std::ptr::from_ref(l).cast::<()>());
            let stable = std::ptr::from_ref(stack.current());
            for (i, op) in a[6].bytes().enumerate() {
                let mut got = None;
                let mut boolean = false;
                FAIL_AFTER.store(if i as isize == step { fail } else { -1 }, Ordering::SeqCst);
                let result = (|| -> Result<(), ExpansionFailure> {
                    match op {
                        b'N' => got = Some(*stack.next()?),
                        b'P' => got = Some(*stack.peek()?),
                        b'D' => stack.begin_directive(),
                        b'L' => got = Some(*stack.next_in_line()?),
                        b'S' => stack.skip_line()?,
                        b'B' => stack.begin_line_input(None),
                        b'F' => {
                            let first = stack.token_;
                            stack.begin_line_input(Some(&first));
                        }
                        b'E' => stack.end_line_input()?,
                        b'H' => stack.request_header_name(),
                        b'A' => stack.allow_va_args(true),
                        b'a' => stack.allow_va_args(false),
                        b'X' => stack.set_hosted(true),
                        b'x' => stack.set_hosted(false),
                        b'I' | b'R' | b'U' => {
                            let base = stack.current().base;
                            let (file, name, search, at) = if op == b'R' {
                                (root, string(b"recursive"), -2, base)
                            } else if op == b'U' {
                                (
                                    child,
                                    ByteString::from_bytes(&[b'p'; 100])
                                        .map_err(ExpansionFailure::String)?,
                                    -1,
                                    kNoLocation,
                                )
                            } else {
                                (child, string(b"child"), i as i32 - 9, base)
                            };
                            stack.enter(file, name, i, search, at)?;
                        }
                        b'T' => boolean = stack.skip_to_directive()?,
                        b'O' | b'C' | b'Z' => {
                            let f = stack.current();
                            if op == b'O' {
                                f.guard_state.set(GuardState::Open);
                                f.guard.set(Some(names.defined.as_ref()));
                                f.guard_depth.set(i);
                            } else {
                                f.guard_state.set(if op == b'C' {
                                    GuardState::Closed
                                } else {
                                    GuardState::Start
                                });
                            }
                        }
                        b'M' => {
                            let f = stack.current();
                            let file = f.file;
                            let base = f.base;
                            boolean = file.physical_line(u32::MAX)? > 0;
                            file.set_guard(Some(names.defined.as_ref()));
                            boolean = boolean
                                && file
                                    .guard()
                                    .is_some_and(|g| std::ptr::eq(g, names.defined.as_ref()))
                                && file.physical_column(u32::MAX)? > 0;
                            let mut inc = stack.current_inclusion_mut();
                            inc.line_delta = -(base as i64) - 7;
                            inc.system_from = inc.base;
                        }
                        _ => panic!("unknown operation"),
                    }
                    Ok(())
                })();
                FAIL_AFTER.store(-1, Ordering::SeqCst);
                let (err, eh) = result.err().map(error).unwrap_or((0, 0));
                if err != 0 {
                    errors += 1;
                }
                for v in [op as u64, err as u64, eh, boolean as u64] {
                    h = mix(h, v);
                }
                if let Some(t) = got {
                    h = token(h, &t, true);
                    saved.push(t);
                }
                h = state(h, &stack, &files, &ids, arena, &observer);
                h = mix(
                    h,
                    (std::ptr::eq(stack.frames_[0].get(), stable)
                        && stack.frames_[0]
                            .get()
                            .with_lexer(|l| std::ptr::from_ref(l).cast::<()>())
                            == lexer) as u64,
                );
            }
            for t in &saved {
                h = token(h, t, true);
            }
            println!(
                "{} {} {} {} {}",
                h,
                errors,
                saved.len(),
                stack.depth(),
                observer.calls.get()
            );
        });
    }
}

use urc_driver::macro_expander_cpp;
use urc_driver::source_language_h;
