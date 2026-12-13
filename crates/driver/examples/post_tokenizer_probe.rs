//! Validation only: exact token, demand, retry and allocation observations.
use std::io::{Read, Write};
use std::sync::atomic::Ordering::SeqCst;
use std::{cell::Cell, ffi::CStr};
use urc_driver::compat::probe_allocator::ProbeAllocator;
use urc_driver::compat::{
    BadAlloc,
    arena_slice::{PackedBytes, PackedTokenRecord},
    byte_string::{ByteString, StringError},
    lent_lookahead::LentRecordCursor,
};
use urc_driver::token_input::WriterToken;
use urc_driver::{
    arena_h::MonotonicArenaStorage,
    identifier_table_h::{Identifier, IdentifierTable},
    number_literal_h::NumberDialect,
    post_token_h::{LiteralForm, PostTokenKind},
    post_tokenizer_h::{PostTokenFailure, PostTokenFailureKind, PostTokenizer},
    pp_token_h::{PPToken, PPTokenHead, PPTokenKind, PPTokenTail, StablePPToken},
    token_spelling_h::TokenSpelling,
};
use urc_driver::{
    macro_expander_h::ExpansionFailure, preprocessor_h::SourcePositions,
    source_language_h::CEdition,
};

mod allocations;
use allocations::{ACTIVE, COUNT, FAIL, ProbePolicy, SIZES};
#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy<true>> = ProbeAllocator::new();

/// The producer's position and demand count, observed between demands.
#[derive(Default)]
struct Counters {
    position: Cell<u32>,
    demands: Cell<u32>,
}
struct Cursor<'t> {
    tokens: Vec<StablePPToken<'t>>,
    current: StablePPToken<'t>,
    counters: &'t Counters,
    throwing: i32,
    reuse: bool,
}
type Record<'r> = PackedTokenRecord<'r, PPTokenHead, Identifier, PPTokenTail>;
impl LentRecordCursor for Cursor<'_> {
    type Head = PPTokenHead;
    type Id = Identifier;
    type Tail = PPTokenTail;
    type Failure = ();
    fn next_lent(&mut self) -> Result<&Record<'_>, ()> {
        let demand = self.counters.demands.get();
        self.counters.demands.set(demand + 1);
        if demand as i32 == self.throwing {
            return Err(());
        }
        let i = self.counters.position.get() as usize;
        if i + 1 < self.tokens.len() {
            self.counters.position.set(i as u32 + 1);
        }
        if self.reuse {
            self.current = self.tokens[i];
            Ok(&self.current.record)
        } else {
            Ok(&self.tokens[i].record)
        }
    }
}
fn write(out: &mut impl Write, value: u64, n: usize) {
    out.write_all(&value.to_le_bytes()[..n]).unwrap();
}
/// A spelling's null flag and length, then its certified bytes.
fn spelling(out: &mut impl Write, s: TokenSpelling, bytes: &[u8]) {
    write(out, u64::from(s.text.is_null()), 1);
    write(out, s.length as u64, 4);
    if s.length != 0 {
        out.write_all(bytes).unwrap();
    }
}
struct DiagnosticTrace {
    events: Cell<u64>,
    fail: bool,
}
impl DiagnosticTrace {
    fn note(&self, location: u32, kind: u8) -> Result<(), ExpansionFailure> {
        self.events.set(
            self.events.get().wrapping_mul(1099511628211)
                ^ ((u64::from(kind) << 32) | u64::from(location)),
        );
        if self.fail {
            return Err(ExpansionFailure::Allocation(BadAlloc));
        }
        Ok(())
    }
}
impl SourcePositions for DiagnosticTrace {
    fn file_of(&self, _location: u32) -> Result<ByteString, StringError> {
        Ok(ByteString::new())
    }
    fn line_of(&self, _location: u32) -> Result<u64, BadAlloc> {
        Ok(0)
    }
    fn column_of(&self, _location: u32) -> Result<u64, BadAlloc> {
        Ok(0)
    }
    fn in_system_header(&self, _location: u32) -> bool {
        false
    }
    fn allow_cxx_extension(
        &self,
        _: u32,
        _: u8,
        _: &CStr,
        _: bool,
    ) -> Result<bool, ExpansionFailure> {
        Ok(true)
    }
    fn allow_c_extension(&self, _: u32, _: CEdition, _: &CStr) -> Result<bool, ExpansionFailure> {
        Ok(true)
    }
    fn allow_gnu_c_extension(&self, _: u32, _: &CStr) -> Result<bool, ExpansionFailure> {
        Ok(true)
    }
    fn diagnose_c23_literal_ucn(&self, location: u32) -> Result<(), ExpansionFailure> {
        self.note(location, 1)
    }
    fn diagnose_c23_binary_literal(&self, token: &PPToken) -> Result<(), ExpansionFailure> {
        self.note(token.begin, 2)
    }
    fn diagnose_c90_hex_float(&self, location: u32) -> Result<(), ExpansionFailure> {
        self.note(location, 3)
    }
}
fn token(out: &mut impl Write, certified: WriterToken<'_>) {
    let t = certified.record();
    for value in [t.kind.0, t.simple.0, t.form.0, t.r#type.0] {
        write(out, value as u64, 1);
    }
    write(out, t.begin as u64, 4);
    write(out, t.end as u64, 4);
    spelling(out, t.source, certified.source());
    if t.kind == PostTokenKind::Literal && t.form == LiteralForm::Imaginary {
        write(out, 1, 1);
        write(out, t.value.imaginary_value(), 8);
    } else {
        let identifier = t.value.identifier();
        write(out, u64::from(identifier.is_null()), 1);
        if !identifier.is_null() {
            // The tokenizer certifies the identifier it gave the token.
            let id = certified.identifier().unwrap();
            assert!(std::ptr::eq(id, identifier));
            spelling(
                out,
                TokenSpelling {
                    text: id.spelling(),
                    length: id.length(),
                },
                id.spelling_bytes(),
            );
        }
    }
    write(out, u64::from(t.multicharacter), 1);
    write(out, u64::from(t.quiet_system_macro), 1);
    write(out, u64::from(t.numeric_string_escapes), 1);
    spelling(out, t.ud_suffix, certified.ud_suffix());
    write(out, u64::from(t.data.is_null()), 1);
    write(out, t.size as u64, 4);
    write(out, t.elements as u64, 4);
    if t.size != 0 {
        out.write_all(certified.data()).unwrap();
    }
}
fn events(out: &mut impl Write) {
    let n = COUNT.load(SeqCst);
    write(out, n, 8);
    for size_entry in SIZES[..n as usize].iter() {
        write(out, size_entry.load(SeqCst), 8);
    }
}
fn get(input: &[u8], pos: &mut usize, n: usize) -> u64 {
    let mut b = [0; 8];
    b[..n].copy_from_slice(&input[*pos..*pos + n]);
    *pos += n;
    u64::from_le_bytes(b)
}
fn main() -> std::io::Result<()> {
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input)?;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut pos = 0;
    while pos < input.len() {
        let dialect = NumberDialect(get(&input, &mut pos, 1) as u8);
        let options = get(&input, &mut pos, 1) as u8;
        let reuse = options & 1 != 0;
        let mode = get(&input, &mut pos, 1);
        let intern = mode & 1 != 0;
        let n = get(&input, &mut pos, 4);
        let calls = get(&input, &mut pos, 4);
        let throwing = get(&input, &mut pos, 4) as i32;
        let fail_call = get(&input, &mut pos, 4) as i32;
        let threshold = get(&input, &mut pos, 4) as i32;
        let mut storage = MonotonicArenaStorage::new();
        let identifiers = IdentifierTable::new(storage.monotonic()).unwrap();
        let counters = Counters::default();
        let empty = StablePPToken {
            record: Record {
                span: PackedBytes::new_count(
                    PPTokenHead {
                        kind: PPTokenKind::EndOfFile,
                        flags: 0,
                        punctuator: 0,
                        spelling_flags: 0,
                        begin: 0,
                        end: 0,
                    },
                    0,
                ),
                identifier: None,
                tail: PPTokenTail {
                    hide_set: 0,
                    origin: 0,
                },
            },
        };
        let mut cursor = Cursor {
            tokens: Vec::new(),
            current: empty,
            counters: &counters,
            throwing,
            reuse,
        };
        for _ in 0..n {
            let kind = PPTokenKind(get(&input, &mut pos, 1) as u8);
            let punctuator = get(&input, &mut pos, 1) as u8;
            let flags = get(&input, &mut pos, 1) as u8;
            let spelling_flags = get(&input, &mut pos, 1) as u8;
            let begin = get(&input, &mut pos, 4) as u32;
            let end = get(&input, &mut pos, 4) as u32;
            let length = get(&input, &mut pos, 4) as u32;
            let text = &input[pos..pos + length as usize];
            pos += length as usize;
            let identifier = if intern && kind == PPTokenKind::Identifier {
                Some(identifiers.intern_borrowed(text).unwrap())
            } else {
                None
            };
            let head = PPTokenHead {
                kind,
                flags,
                punctuator,
                spelling_flags,
                begin,
                end,
            };
            cursor
                .tokens
                .push(StablePPToken::new(head, text, identifier, 0, 0));
        }
        let diagnostics = DiagnosticTrace {
            events: Cell::new(0),
            fail: mode & 128 != 0,
        };
        let mut owner = PostTokenizer::for_edition(
            &mut cursor,
            if intern { Some(&identifiers) } else { None },
            dialect,
            urc_driver::target_model_h::Target(options >> 3),
            options & 2 != 0,
            if mode & 16 != 0 {
                0
            } else if options & 4 != 0 {
                20
            } else {
                11
            },
        );
        owner.set_c23(mode & 2 != 0);
        owner.set_short_wchar(mode & 4 != 0);
        if mode & 8 != 0 {
            owner.defer_imaginary_values();
        }
        if mode & 32 != 0 {
            owner.set_source_positions(&diagnostics, mode & 64 != 0, true);
        }
        for i in 0..calls {
            COUNT.store(0, SeqCst);
            FAIL.store(
                if i as i32 == fail_call {
                    threshold as isize
                } else {
                    -1
                },
                SeqCst,
            );
            ACTIVE.store(true, SeqCst);
            let result = owner.next_certified();
            ACTIVE.store(false, SeqCst);
            FAIL.store(-1, SeqCst);
            // The thrown object is held, as the enum result was, to this row's end.
            let result = result.map_err(PostTokenFailure::into_kind);
            let code = match &result {
                Ok(_) => 0,
                Err(PostTokenFailureKind::Input(())) => 2,
                Err(_) => 1,
            };
            write(&mut out, code, 1);
            let (position, demands) = (counters.position.get(), counters.demands.get());
            write(&mut out, position as u64, 4);
            write(&mut out, demands as u64, 4);
            if let Ok(t) = result {
                token(&mut out, t);
            }
            if mode & 32 != 0 {
                write(&mut out, diagnostics.events.get(), 8);
            }
            events(&mut out);
        }
        COUNT.store(0, SeqCst);
        ACTIVE.store(true, SeqCst);
        drop(owner);
        ACTIVE.store(false, SeqCst);
        events(&mut out);
    }
    Ok(())
}
