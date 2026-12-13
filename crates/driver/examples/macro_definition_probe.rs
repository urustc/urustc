//! Validation only: state and exception observations against frozen C++.
use std::alloc::Layout;
use std::ffi::CStr;
use std::io::{self, Read};
use std::sync::atomic::{AtomicIsize, Ordering};
use urc_driver::arena_h::{ArenaNode, MonotonicArena, MonotonicArenaStorage};
use urc_driver::compat::arena_slice::PackedTokenRecord;
use urc_driver::compat::output_stream::OutputStream;
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
use urc_driver::identifier_table_h::Identifier;
use urc_driver::macro_definition_cpp::{MakeBuiltinMacro, WriteMacroDefinition};
use urc_driver::macro_definition_h::*;
use urc_driver::pp_token_h::*;
use urc_driver::preprocess_error_h::PreprocessError;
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
fn text(mut h: u64, p: &[u8]) -> u64 {
    h = mix(h, p.len() as u64);
    for &c in p {
        h = mix(h, c as u64);
    }
    h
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
fn number<T: std::str::FromStr>(words: &mut std::str::SplitWhitespace<'_>) -> T {
    words.next().unwrap().parse().ok().unwrap()
}
fn identifier(i: u32, spelling: &'static CStr) -> Identifier {
    // The static C string is a live null-terminated spelling; the
    // probe's records keep length zero and read the spelling as a C string.
    Identifier::from_static(spelling, 0, i, i, 0)
}
fn observe(m: &MacroDefinition) -> u64 {
    let mut h = mix(0, m.name().id() as u64);
    for v in [
        m.meta1.location as u64,
        m.meta1.written_first as u64,
        m.meta2 as u64,
        m.body().is_empty() as u64,
        m.body_len() as u64,
        m.params().is_empty() as u64,
        m.uses().is_empty() as u64,
        m.param_len() as u64,
        m.meta3.function_like as u64,
        m.meta3.variadic as u64,
        m.meta3.has_va_opt as u64,
        m.meta3.has_paste as u64,
        m.meta3.builtin.0 as u64,
        m.name().macro_open_serial.get() as u64,
    ] {
        h = mix(h, v);
    }
    for r in m.body() {
        let t = macro_body_token(r);
        for v in [
            t.kind().0 as u64,
            t.flags() as u64,
            t.punctuator() as u64,
            t.spelling_flags() as u64,
            t.begin() as u64,
            t.end() as u64,
            t.hide_set() as u64,
            t.origin() as u64,
        ] {
            h = mix(h, v);
        }
        h = text(h, t.spelling());
        h = mix(
            h,
            match t.identifier() {
                None => 0xffffffff,
                Some(id) => id.id() as u64,
            },
        );
        h = mix(h, r.tail().role.0 as u64);
        h = mix(h, r.tail().parameter as u64);
    }
    for (p, &u) in m.params().iter().zip(m.uses().iter()) {
        h = mix(h, p.get().id() as u64);
        h = mix(h, u as u64);
    }
    h
}
struct Tokens<'a> {
    values: Vec<StablePPToken<'a>>,
    spellings: Vec<Vec<u8>>,
    at: usize,
    calls: usize,
    allows: usize,
    allowed: bool,
    trace: u64,
    next_fail: isize,
    allow_fail: isize,
    _base: DefinitionTokensBase,
}
impl<'a> DefinitionTokens<'a> for Tokens<'a> {
    fn next(&mut self) -> Result<StablePPToken<'a>, DefinitionFailure> {
        self.trace = mix(self.trace, 1000 + self.calls as u64);
        let n = self.calls;
        self.calls += 1;
        if n as isize == self.next_fail {
            return Err(DefinitionFailure::Preprocess(PreprocessError::new(
                0xfffffff0,
                c"injected token failure",
            )?));
        }
        let token = self.values[self.at];
        self.at += 1;
        Ok(token)
    }
    fn copy_written_macro_spelling(
        &mut self,
        arena: MonotonicArena<'a>,
    ) -> Result<&'a [u8], DefinitionFailure> {
        let spelling = &self.spellings[self.at - 1];
        self.trace = mix(self.trace, 3000 + spelling.len() as u64);
        arena
            .copy_bytes_slice(spelling)
            .map_err(DefinitionFailure::Allocation)
    }
    fn check_va_opt(&self, location: u32) -> Result<(), DefinitionFailure> {
        if location == 0xfffe {
            return Err(DefinitionFailure::Preprocess(PreprocessError::new(
                location,
                c"injected optional-operand failure",
            )?));
        }
        Ok(())
    }
    fn allow_va_args(&mut self, allow: bool) -> Result<(), DefinitionFailure> {
        self.trace = mix(self.trace, 2000 + allow as u64);
        let n = self.allows;
        self.allows += 1;
        if n as isize == self.allow_fail {
            return Err(DefinitionFailure::Preprocess(PreprocessError::new(
                0xfffffff1,
                c"injected allow failure",
            )?));
        }
        self.allowed = allow;
        Ok(())
    }
}
#[derive(Default)]
struct RecordedOutput(Vec<u8>);

impl OutputStream for RecordedOutput {
    fn insert_bytes(&mut self, bytes: &[u8]) {
        self.write(bytes);
    }
    fn insert_size(&mut self, _: usize) {
        unreachable!("macro definitions never stream numbers as formatted integers");
    }
    fn write(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }
    fn insert_char(&mut self, byte: u8) {
        self.0.push(byte);
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut words = input.split_whitespace();
    while let Some(hosted) = words.next() {
        let mode: u32 = hosted.parse().unwrap();
        let hosted = mode & 1 != 0;
        let nids: usize = number(&mut words);
        let prefill: usize = number(&mut words);
        let nops: usize = number(&mut words);
        let mut storage = MonotonicArenaStorage::new();
        let arena = storage.monotonic();
        let spellings = [c"M", c"a", c"b", c"c", c"x", c"y", c"z", c"__VA_OPT__"];
        let ids: Vec<ArenaNode<'_, Identifier>> = (0..nids)
            .map(|i| {
                let spelling = if i == nids - 1 {
                    c"__VA_ARGS__"
                } else {
                    spellings.get(i).copied().unwrap_or(c"other")
                };
                arena.alloc_node(identifier(i as u32, spelling)).unwrap()
            })
            .collect();
        ids[nids - 2]
            .role
            .set(urc_driver::preprocessor_names_h::IdentifierRole::VaOpt.0);
        if prefill != 0 {
            arena.as_arena_ref().allocate(prefill, 1).unwrap();
        }
        let parser = MacroDefinitionParser::new(arena, ids[nids - 1], hosted, mode & 2 != 0);
        let mut results: Vec<ArenaNode<'_, MacroDefinition>> = Vec::new();
        for _ in 0..nops {
            let count: usize = number(&mut words);
            let fail: isize = number(&mut words);
            let mut tokens = Tokens {
                values: Vec::with_capacity(count),
                spellings: Vec::with_capacity(count),
                at: 0,
                calls: 0,
                allows: 0,
                allowed: false,
                trace: 0,
                next_fail: number(&mut words),
                allow_fail: number(&mut words),
                _base: DefinitionTokensBase,
            };
            for _ in 0..count {
                let kind = PPTokenKind(number(&mut words));
                let flags = number(&mut words);
                let punctuator = number(&mut words);
                let begin = number(&mut words);
                let end = number(&mut words);
                let id: u32 = number(&mut words);
                let identifier = if id == 0xffffffff {
                    None
                } else {
                    Some(ids[id as usize].as_ref())
                };
                let hide_set = number(&mut words);
                let origin = number(&mut words);
                let spelling = unhex(words.next().unwrap());
                let spelling_flags = number(&mut words);
                tokens.spellings.push(unhex(words.next().unwrap()));
                let copied = arena.copy_bytes_slice(&spelling).unwrap();
                tokens.values.push(StablePPToken::new(
                    PPTokenHead {
                        kind,
                        flags,
                        punctuator,
                        spelling_flags,
                        begin,
                        end,
                    },
                    copied,
                    identifier,
                    hide_set,
                    origin,
                ));
            }
            let name = StablePPToken::new(
                PPTokenHead {
                    kind: PPTokenKind::Identifier,
                    flags: if mode & 4 != 0 { kQuietSystemMacro } else { 0 },
                    punctuator: 0,
                    spelling_flags: 0,
                    begin: 0x12345678,
                    end: 0,
                },
                b"",
                Some(ids[0].as_ref()),
                0,
                0,
            );
            FAIL_AFTER.store(fail, Ordering::SeqCst);
            let outcome = parser.parse(&mut tokens, &name);
            FAIL_AFTER.store(-1, Ordering::SeqCst);
            let (result, error, loc, message) = match outcome {
                Ok(m) => (Some(m), 0, 0, Vec::new()),
                Err(DefinitionFailure::Allocation(_)) => (None, 1, 0, Vec::new()),
                Err(DefinitionFailure::Preprocess(e)) => (
                    None,
                    2,
                    e.location(),
                    e.runtime_error.what().to_bytes().to_vec(),
                ),
                Err(e) => panic!("unexpected error {e:?}"),
            };
            let value = result.map_or(0, |m| observe(m.as_ref()));
            let mut h = mix(mix(text(0, &message), loc as u64), value);
            if let Some(m) = result {
                let mut out = RecordedOutput::default();
                WriteMacroDefinition(&mut out, m.as_ref());
                h = text(h, &out.0);
            }
            for id in &ids {
                h = mix(h, id.parameter_slot.get() as u64);
            }
            for &old in &results {
                h = mix(
                    h,
                    result.is_some_and(|m| parser.same_definition(old.as_ref(), m.as_ref())) as u64,
                );
            }
            println!(
                "P {error} {h} {} {} {} {} {} {}",
                tokens.calls,
                tokens.at,
                tokens.allows,
                tokens.allowed as u8,
                tokens.trace,
                arena.bytes_reserved()
            );
            if let Some(m) = result {
                results.push(m);
            }
        }
        for b in 0..=255 {
            let m = MakeBuiltinMacro(arena, ids[0], BuiltinMacro(b)).unwrap();
            assert_eq!(m.meta3.builtin.0, b);
        }
    }
    comparison_controls();
}
fn comparison_controls() {
    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let ids = [
        arena.alloc_node(identifier(0, c"")).unwrap(),
        arena.alloc_node(identifier(0, c"")).unwrap(),
    ];
    let parser = MacroDefinitionParser::new(arena, ids[0], false, false);
    fn make_draft<'a>(
        tok: StablePPToken<'a>,
        role: ReplacementRole,
        parameter: u16,
    ) -> DraftReplacementToken<'a> {
        PackedTokenRecord {
            span: tok.record.span,
            identifier: tok.record.identifier,
            tail: ReplacementTail {
                hide_set: tok.record.tail.hide_set,
                origin: tok.record.tail.origin,
                role,
                parameter: u32::from(parameter),
            },
        }
    }
    let a_tok0 = StablePPToken::new(
        PPTokenHead {
            kind: PPTokenKind::Identifier,
            flags: 0,
            punctuator: 0,
            spelling_flags: 0,
            begin: 0,
            end: 0,
        },
        b"a",
        None,
        0,
        0,
    );
    let a_tok1 = StablePPToken::new(
        PPTokenHead {
            kind: PPTokenKind::PPNumber,
            flags: 0,
            punctuator: 0,
            spelling_flags: 0,
            begin: 0,
            end: 0,
        },
        b"b",
        None,
        0,
        0,
    );
    let a = [
        make_draft(a_tok0, ReplacementRole::Token, 0),
        make_draft(a_tok1, ReplacementRole::Token, 0),
    ];
    let ap = [ids[0].as_ref(), ids[1].as_ref()];
    let x_body = arena.copy_erased_slice(&a).unwrap();
    let x_params = arena.copy_erased_slice(&ap).unwrap();
    let x_uses = arena.alloc_slice_fill(2, 0u8).unwrap();
    let x = arena
        .alloc_erased(MacroDefinitionDraft::new(
            ids[0].as_ref(),
            MacroOrigin {
                location: 0,
                written_first: 0,
            },
            x_body,
            0,
            x_params,
            x_uses,
            MacroFlags {
                function_like: false,
                variadic: false,
                has_va_opt: false,
                has_paste: false,
                builtin: BuiltinMacro::None,
            },
        ))
        .unwrap();
    let mut h = 0;
    for i in 0..20 {
        let mut b = a;
        let mut bp = ap;
        let mut body_len = 2;
        let mut param_len = 2;
        let mut origin = MacroOrigin {
            location: 0,
            written_first: 0,
        };
        let mut flags = MacroFlags {
            function_like: false,
            variadic: false,
            has_va_opt: false,
            has_paste: false,
            builtin: BuiltinMacro::None,
        };
        let mut name_ref = ids[0].as_ref();
        match i {
            1 => flags.builtin = BuiltinMacro::Line,
            2 => flags.function_like = true,
            3 => flags.variadic = true,
            4 => param_len = 1,
            5 => body_len = 1,
            6 => bp[0] = ap[1],
            7 => b[0].span.head.kind = PPTokenKind::PPNumber,
            8 => b[0].span.set_bytes(b""),
            9 => b[0].span.set_bytes(b"z"),
            10 => b[0].span.head.flags = kLeadingSpace,
            11 => b[1].span.head.flags = kLeadingSpace,
            12 => b[1].span.head.flags = kPainted,
            13 => b[0].tail.role = ReplacementRole::Paste,
            14 => b[0].tail.parameter = 42,
            15 => origin.location = 42,
            16 => name_ref = ids[0].as_ref(),
            17 => ids[0].macro_open_serial.set(42),
            18 => b[0].identifier = Some(ids[0].as_ref()),
            19 => b[0].span.head.punctuator = 42,
            _ => {}
        }
        let y_body = arena.copy_erased_slice(&b[..body_len]).unwrap();
        let y_params = arena.copy_erased_slice(&bp[..param_len]).unwrap();
        let y_uses = arena.alloc_slice_fill(param_len, 0u8).unwrap();
        let y = arena
            .alloc_erased(MacroDefinitionDraft::new(
                name_ref, origin, y_body, 0, y_params, y_uses, flags,
            ))
            .unwrap();
        h = mix(h, parser.same_definition(x.as_ref(), y.as_ref()) as u64);
    }
    for i in 0..=255 {
        let m = MakeBuiltinMacro(arena, ids[0], BuiltinMacro(i)).unwrap();
        h = mix(h, observe(m.as_ref()));
    }
    println!("S {h}");
}
