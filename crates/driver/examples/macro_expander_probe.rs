//! Validation only: execute the mapped bodies with frozen-source controls.
#![allow(dead_code, non_snake_case, non_upper_case_globals)]
use macro_expander_h::macro_expander_cpp;
use urc_driver::compat;
use urc_driver::compat::byte_string::ByteString;
use urc_driver::source_language_h;
use urc_driver::{
    arena_h, gnu_builtins_h, hide_sets_h, identifier_table_h, macro_definition_cpp,
    macro_definition_h, pp_lexer_h, pp_token_h, preprocess_error_h, preprocessor_names_h,
    source_buffer_h, source_files_h, telemetry_h, text_literal_h, token_kind_h,
};
#[path = "../../frontend-cpp/src/preprocess/macro"]
mod macro_expander_h {
    include!("../../frontend-cpp/src/preprocess/macro/macro_expander.rs");

    #[path = "macro_expander/expansion.rs"]
    pub mod macro_expander_cpp;

    pub(crate) mod observer {
        use crate::*;

        fn state(mut h: u64, s: &MacroExpander<'_, '_>, macros: &[&MacroDefinition]) -> u64 {
            let shared = s.state_;
            for v in [
                s.controlling_expression_ as u64,
                s.binary_exponents_ as u64,
                s.hosted_recursion_ as u64,
                s.digit_separators_ as u64,
                s.conditional_escapes_ as u64,
                s.cxx_edition_ as u64,
                s.pending_spacing_ as u64,
                shared.counter.get(),
                shared.binding_revision.get(),
                shared.serial.get() as u64,
                s.building_serial_ as u64,
                s.building_chain_ as u64,
                s.building_can_share_ as u64,
                s.building_has_shared_ as u64,
                s.read_serial_ as u64,
                s.read_chain_ as u64,
                s.read_root_ as u64,
                s.read_disabled_ as u64,
            ] {
                h = mix(h, v);
            }
            h = token(h, &s.building_head_);
            h = token(h, &s.current_);
            macro_rules! shape {
                ($x:ident) => {
                    h = mix(mix(h, s.$x.len() as u64), s.$x.capacity() as u64);
                };
            }
            shape!(contexts_);
            for c in &s.contexts_ {
                for v in [c.begin, c.cursor, c.end, c.serial, c.disabled, c.inherited] {
                    h = mix(h, v as u64);
                }
                h = mix(
                    h,
                    match c.r#macro {
                        None => 0,
                        Some(m) => ident(Some(m.name())),
                    },
                );
                h = mix(h, c.has_shared as u64);
                if c.r#macro.is_some() {
                    let e = c.state.expansion();
                    for v in [e.chain, e.root, e.previous_open] {
                        h = mix(h, v as u64);
                    }
                } else {
                    let b = c.state.barrier();
                    for v in [b.outer, b.disabled_top, b.disabled_root] {
                        h = mix(h, v as u64);
                    }
                }
            }
            macro_rules! tokens {
                ($x:ident) => {
                    shape!($x);
                    for t in &s.$x {
                        h = token(h, t);
                    }
                };
            }
            tokens!(context_tokens_);
            tokens!(argument_tokens_);
            tokens!(expanded_tokens_);
            tokens!(shared_tokens_);
            tokens!(materialized_tokens_);
            shape!(shared_reads_);
            for read in &s.shared_reads_ {
                h = mix(h, read.cursor as u64);
                h = mix(h, read.end as u64);
                h = mix(h, read.first_spacing as u64);
                h = mix(h, read.first as u64);
            }
            macro_rules! ints {
                ($x:ident) => {
                    shape!($x);
                    for &v in &s.$x {
                        h = mix(h, v as u64);
                    }
                };
            }
            ints!(argument_links_);
            ints!(link_stack_);
            ints!(argument_bounds_);
            ints!(expanded_bounds_);
            shape!(invocations_);
            for v in &s.invocations_ {
                h = mix(h, ident(Some(v.r#macro.name())));
                h = token(h, &v.head);
                for n in [
                    v.nesting.parent,
                    v.nesting.chain,
                    v.list_disabled,
                    v.inherited,
                ] {
                    h = mix(h, n as u64);
                }
                h = args(h, &v.arguments);
                h = mix(h, v.argument as u64);
                h = mix(h, v.replacement as u64);
                h = mix(h, v.pending_spacing as u64);
            }
            shape!(scratch_);
            h = text(h, s.scratch_.as_bytes());
            h = mix(h, s.hide_sets_.size() as u64);
            #[cfg(not(feature = "telemetry-off"))]
            {
                let c = &shared.counters.get();
                for v in [
                    c.invocations,
                    c.produced_tokens,
                    c.shared_replacement_tokens,
                    c.argument_tokens,
                    c.argument_expansions,
                    c.nested_collections,
                    c.pastes,
                    c.stringizes,
                    c.raw_operands_hidden,
                    c.peak_contexts,
                    c.peak_context_tokens,
                    c.peak_invocations,
                ] {
                    h = mix(h, v);
                }
            }
            for &m in macros {
                h = mix(h, m.name().macro_open_serial.get() as u64);
            }
            h
        }
        pub(crate) fn run() {
            let mut input_text = String::new();
            io::stdin().read_to_string(&mut input_text).unwrap();
            for line in input_text.lines() {
                let w: Vec<_> = line.split_whitespace().collect();
                let mode: u32 = w[0].parse().unwrap();
                let step: i32 = w[1].parse().unwrap();
                let allocation: isize = w[2].parse().unwrap();
                let mut storage = arena_h::MonotonicArenaStorage::new();
                let arena = storage.monotonic();
                let ids = IdentifierTable::new_for_language(
                    arena,
                    if mode & 512 != 0 {
                        source_language_h::SourceLanguage::C
                    } else {
                        source_language_h::SourceLanguage::Cxx
                    },
                    mode & 1024 != 0,
                )
                .unwrap();
                let names =
                    preprocessor_names_h::PreprocessorNames::new(&ids, mode & 512 != 0).unwrap();
                let mut macros = Vec::new();
                let parser =
                    MacroDefinitionParser::new(arena, names.va_args, true, mode & 8192 != 0);
                let mut definitions = lex(&unhex(w[5]), arena, &ids);
                while definitions.values[definitions.at].kind() != PPTokenKind::EndOfFile {
                    let (name, name_node) = definitions.next_with_node();
                    if name.kind() == PPTokenKind::NewLine {
                        continue;
                    }
                    let m = parser.parse(&mut definitions, &name).unwrap();
                    name_node.unwrap().set_link(|id| &id.r#macro, Some(m));
                    macros.push(m.as_ref());
                }
                for (bn, builtin) in [
                    (b"__FILE__".as_slice(), BuiltinMacro::File),
                    (b"__LINE__", BuiltinMacro::Line),
                    (b"__COUNTER__", BuiltinMacro::Counter),
                    (b"__has_cpp_attribute", BuiltinMacro::HasCppAttribute),
                    (b"__has_attribute", BuiltinMacro::HasAttribute),
                    (b"__has_include", BuiltinMacro::HasInclude),
                    (b"__has_include_next", BuiltinMacro::HasIncludeNext),
                    (b"__has_builtin", BuiltinMacro::HasBuiltin),
                    (b"__has_feature", BuiltinMacro::HasFeature),
                    (b"__has_extension", BuiltinMacro::HasExtension),
                    (b"__has_warning", BuiltinMacro::HasWarning),
                    (
                        b"__has_declspec_attribute",
                        BuiltinMacro::HasDeclspecAttribute,
                    ),
                    (
                        b"__has_constexpr_builtin",
                        BuiltinMacro::HasConstexprBuiltin,
                    ),
                    (b"__has_rmw_builtin", BuiltinMacro::HasRmwBuiltin),
                    (b"__building_module", BuiltinMacro::BuildingModule),
                    (b"__is_identifier", BuiltinMacro::IsIdentifier),
                ] {
                    let id = ids.intern_node(bn).unwrap();
                    let m = macro_definition_cpp::MakeBuiltinMacro(arena, id, builtin).unwrap();
                    id.set_link(|ident| &ident.r#macro, Some(m));
                    macros.push(m.as_ref());
                }
                let mut input = Input {
                    values: lex(&unhex(w[6]), arena, &ids).values,
                    at: 0,
                    trace: 0,
                    calls: 0,
                    fail: w[3].parse().unwrap(),
                };
                let env = Environment {
                    wasm: mode & 256 != 0,
                    trace: std::cell::Cell::new(0),
                    calls: std::cell::Cell::new(0),
                    fail: w[4].parse().unwrap(),
                    filename: arena.copy_bytes_slice(b"\"probe.cc\"").unwrap(),
                };
                let shared = MacroExpansionState::default();
                FAIL_AFTER.store(
                    if mode & 32 != 0 { allocation } else { -1 },
                    Ordering::SeqCst,
                );
                let created = MacroExpander::new(arena, &ids, &names, &env, &shared);
                FAIL_AFTER.store(-1, Ordering::SeqCst);
                let mut s = match created.map_err(ExpansionFailure::into_kind) {
                    Ok(value) => value,
                    Err(ExpansionFailureKind::Allocation(_)) => {
                        println!("INIT 1 {} {}", arena.bytes_reserved(), ids.size());
                        continue;
                    }
                    Err(other) => panic!("{other:?}"),
                };
                s.set_controlling_expression(mode & 1 != 0);
                s.set_binary_exponents(mode & 2 != 0);
                s.set_hosted_recursion(mode & 128 != 0);
                s.set_assembler(mode & 8192 != 0);
                s.set_cxx_edition(if mode & 1024 != 0 { 20 } else { 11 });
                s.set_conditional_escapes(mode & 2048 != 0);
                s.set_digit_separators(mode & 4096 != 0);
                if mode & 8 != 0 {
                    s.state_.counter.set(u64::MAX);
                }
                if mode & 16 != 0 {
                    s.state_.serial.set(u32::MAX);
                }
                if mode & 16384 != 0 {
                    shared.binding_revision.set(u64::from(u32::MAX));
                }
                let mut h = 0;
                let mut errors = 0;
                let mut produced = 0;
                let mut saved = Vec::with_capacity(w[7].len());
                for (i, op) in w[7].bytes().enumerate() {
                    FAIL_AFTER.store(
                        if i as i32 == step { allocation } else { -1 },
                        Ordering::SeqCst,
                    );
                    let result: Result<Option<StablePPToken<'_>>, ExpansionFailure> = (|| {
                        Ok(match op {
                            b'N' => Some(*s.next_from(&mut input)?),
                            b'R' => {
                                shared
                                    .binding_revision
                                    .set(shared.binding_revision.get().wrapping_add(1));
                                None
                            }
                            b'J' => {
                                s.set_digit_separators(true);
                                None
                            }
                            b'j' => {
                                s.set_digit_separators(false);
                                None
                            }
                            b'K' => {
                                s.set_cxx_edition(20);
                                None
                            }
                            b'k' => {
                                s.set_cxx_edition(11);
                                None
                            }
                            b'Q' => {
                                s.set_conditional_escapes(true);
                                None
                            }
                            b'q' => {
                                s.set_conditional_escapes(false);
                                None
                            }
                            b'H' => {
                                s.set_hosted_recursion(true);
                                None
                            }
                            b'h' => {
                                s.set_hosted_recursion(false);
                                None
                            }
                            b'C' => {
                                s.set_controlling_expression(true);
                                None
                            }
                            b'c' => {
                                s.set_controlling_expression(false);
                                None
                            }
                            b'B' => {
                                s.set_binary_exponents(true);
                                None
                            }
                            b'b' => {
                                s.set_binary_exponents(false);
                                None
                            }
                            b'I' => None,
                            _ => panic!(),
                        })
                    })(
                    );
                    FAIL_AFTER.store(-1, Ordering::SeqCst);
                    // Each thrown object is caught by value; one without an arm is
                    // thrown again so the panic text is that of the whole object.
                    let (error, eh, result) = match result {
                        Ok(value) => (0, 0, value),
                        Err(failure) => {
                            let (error, eh) = match failure.into_kind() {
                                ExpansionFailureKind::Allocation(_)
                                | ExpansionFailureKind::String(
                                    compat::byte_string::StringError::Allocation(_),
                                ) => (1, 0),
                                ExpansionFailureKind::Source(e) => match e.into_kind() {
                                    SourceFailureKind::Allocation(_)
                                    | SourceFailureKind::String(
                                        compat::byte_string::StringError::Allocation(_),
                                    ) => (1, 0),
                                    SourceFailureKind::Lexical(e) => (
                                        3,
                                        mix(
                                            text(0, e.runtime_error.what().to_bytes()),
                                            e.offset() as u64,
                                        ),
                                    ),
                                    other => panic!(
                                        "{:?}",
                                        ExpansionFailureKind::Source(SourceFailure::throw(other))
                                    ),
                                },
                                ExpansionFailureKind::Intern(e) => match e.into_kind() {
                                    identifier_table_h::InternErrorKind::Allocation(_) => (1, 0),
                                    other => panic!(
                                        "{:?}",
                                        ExpansionFailureKind::Intern(
                                            identifier_table_h::InternError::throw(other)
                                        )
                                    ),
                                },
                                ExpansionFailureKind::Preprocess(e) => (
                                    2,
                                    mix(
                                        text(0, e.runtime_error.what().to_bytes()),
                                        e.location() as u64,
                                    ),
                                ),
                                other => panic!("{other:?}"),
                            };
                            (error, eh, None)
                        }
                    };
                    h = mix(h, op as u64);
                    h = mix(h, error);
                    h = mix(h, eh);
                    if let Some(t) = result {
                        h = token(h, &t);
                        saved.push(t);
                        produced += 1;
                    }
                    h = state(h, &s, &macros);
                    for v in [
                        input.at as u64,
                        input.calls as u64,
                        input.trace,
                        env.calls.get() as u64,
                        env.trace.get(),
                        ids.size() as u64,
                        arena.bytes_reserved() as u64,
                    ] {
                        h = mix(h, v);
                    }
                    if error != 0 {
                        errors += 1;
                        if mode & 4 == 0 {
                            break;
                        }
                    }
                }
                for t in &saved {
                    h = token(h, t);
                }
                println!(
                    "{h} {errors} {produced} {} {}",
                    s.state_.serial.get(),
                    s.contexts_.len()
                );
            }
        }

        use urc_driver::source_language_h;
    }
}
use identifier_table_h::{Identifier, IdentifierTable};
use macro_definition_h::*;
use macro_expander_h::*;
use pp_lexer_h::{PPLexer, PPLexerOptions};
use pp_token_h::*;
use preprocess_error_h::PreprocessError;
use source_buffer_h::{SourceBuffer, SourceFailure, SourceFailureKind};
use std::alloc::Layout;
use std::io::{self, Read};
use std::ptr;
use std::sync::atomic::{AtomicIsize, Ordering};
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
// The production conversion belongs to the SourceStack implementation.
// This isolated observer includes the expander without that producer.
impl From<compat::BadAlloc> for ExpansionFailure {
    fn from(value: compat::BadAlloc) -> Self {
        Self::Allocation(value)
    }
}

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
fn bytes(s: &[u8]) -> ByteString {
    ByteString::from_bytes(s).unwrap()
}
fn end() -> PPToken {
    PPToken {
        kind: PPTokenKind::EndOfFile,
        flags: 0,
        punctuator: 0,
        spelling_flags: 0,
        begin: 0,
        end: 0,
        length: 0,
        spelling: c"".as_ptr().cast(),
        identifier: ptr::null_mut(),
        hide_set: 0,
        origin: 0,
    }
}
fn ident(p: Option<&Identifier>) -> u64 {
    match p {
        None => 0,
        Some(id) => id.id() as u64 + 1,
    }
}
fn token(mut h: u64, t: &StablePPToken<'_>) -> u64 {
    for v in [
        t.kind().0 as u64,
        t.flags() as u64,
        t.punctuator() as u64,
        t.begin() as u64,
        t.end() as u64,
        t.len() as u64,
        ident(t.identifier()),
        t.hide_set() as u64,
        t.origin() as u64,
    ] {
        h = mix(h, v);
    }
    if t.kind() == PPTokenKind::SharedExpansion {
        return h;
    }
    text(h, t.spelling())
}
struct Tokens<'a> {
    values: Vec<StablePPToken<'a>>,
    nodes: Vec<Option<arena_h::ArenaNode<'a, Identifier>>>,
    at: usize,
}
impl<'a> Tokens<'a> {
    fn next_with_node(
        &mut self,
    ) -> (
        StablePPToken<'a>,
        Option<arena_h::ArenaNode<'a, Identifier>>,
    ) {
        let i = self.at;
        self.at += 1;
        (self.values[i], self.nodes[i])
    }
}
impl<'a> DefinitionTokens<'a> for Tokens<'a> {
    fn next(&mut self) -> Result<StablePPToken<'a>, DefinitionFailure> {
        let t = self.values[self.at];
        self.at += 1;
        Ok(t)
    }
    fn copy_written_macro_spelling(
        &mut self,
        _: arena_h::MonotonicArena<'a>,
    ) -> Result<&'a [u8], DefinitionFailure> {
        unreachable!("standalone tokenization leaves written-spelling capture off")
    }
    fn check_va_opt(&self, _: u32) -> Result<(), DefinitionFailure> {
        Ok(())
    }
    fn allow_va_args(&mut self, _: bool) -> Result<(), DefinitionFailure> {
        Ok(())
    }
}
fn lex<'a>(s: &[u8], arena: arena_h::MonotonicArena<'a>, ids: &IdentifierTable<'a>) -> Tokens<'a> {
    let source = SourceBuffer::new(bytes(s)).unwrap();
    let options = PPLexerOptions {
        header_names_on_request: true,
        binary_exponents: true,
        ..PPLexerOptions::default()
    };
    let mut lexer = PPLexer::new(&source, &options).unwrap();
    let mut out = Tokens {
        values: Vec::new(),
        nodes: Vec::new(),
        at: 0,
    };
    let mut space = false;
    let mut sol = true;
    loop {
        let lexed = lexer.next_lexed().unwrap();
        if lexed.kind == PPTokenKind::WhitespaceSequence {
            space = true;
            continue;
        }
        let flags = if space { kLeadingSpace } else { 0 } | if sol { kStartOfLine } else { 0 };
        space = false;
        sol = lexed.kind == PPTokenKind::NewLine;
        let head = PPTokenHead {
            kind: lexed.kind,
            flags,
            punctuator: lexed.punctuator,
            spelling_flags: lexed.spelling_flags,
            begin: lexed.begin,
            end: lexed.end,
        };
        let (spelling, node) = if head.kind == PPTokenKind::Identifier {
            let id = ids.intern_node(lexed.bytes()).unwrap();
            (id.as_ref().spelling_bytes(), Some(id))
        } else {
            (arena.copy_bytes_slice(lexed.bytes()).unwrap(), None)
        };
        let tok = StablePPToken::new(
            head,
            spelling,
            node.map(|n| n.as_ref()),
            lexed.hide_set,
            lexed.origin,
        );
        out.values.push(tok);
        out.nodes.push(node);
        if head.kind == PPTokenKind::EndOfFile {
            break;
        }
    }
    out
}
struct Input<'a> {
    values: Vec<StablePPToken<'a>>,
    at: usize,
    trace: u64,
    calls: u32,
    fail: i32,
}
impl<'a> Input<'a> {
    fn demand(&mut self, peek: bool) -> Result<&StablePPToken<'a>, ExpansionFailure> {
        self.trace = mix(self.trace, if peek { 2 } else { 1 });
        self.trace = mix(self.trace, self.at as u64);
        let n = self.calls;
        self.calls += 1;
        if n as i32 == self.fail {
            return Err(ExpansionFailure::Preprocess(
                PreprocessError::new(123, c"input failure")
                    .map_err(ExpansionFailure::Allocation)?,
            ));
        }
        let at = self.at;
        if !peek && at + 1 < self.values.len() {
            self.at += 1;
        }
        Ok(&self.values[at])
    }
}
impl<'a> ExpansionInput<'a> for Input<'a> {
    fn next(&mut self) -> Result<&StablePPToken<'a>, ExpansionFailure> {
        self.demand(false)
    }
    fn next_header_operand(&mut self) -> Result<&StablePPToken<'a>, ExpansionFailure> {
        self.demand(false)
    }
    fn peek(&mut self) -> Result<&StablePPToken<'a>, ExpansionFailure> {
        self.demand(true)
    }
}
struct Environment<'a> {
    wasm: bool,
    trace: std::cell::Cell<u64>,
    calls: std::cell::Cell<u32>,
    fail: i32,
    filename: &'a [u8],
}
impl Environment<'_> {
    fn call(&self, kind: u32, loc: u32) -> Result<(), ExpansionFailure> {
        self.trace
            .set(mix(mix(self.trace.get(), kind as u64), loc as u64));
        let n = self.calls.get();
        self.calls.set(n + 1);
        if n as i32 == self.fail {
            return Err(ExpansionFailure::Preprocess(
                PreprocessError::new(loc, c"environment failure")
                    .map_err(ExpansionFailure::Allocation)?,
            ));
        }
        Ok(())
    }
}
impl<'a> ExpansionEnvironment<'a> for Environment<'a> {
    fn base_file_literal(&self) -> Result<&'a [u8], ExpansionFailure> {
        unreachable!("this observer does not install the base-file builtin")
    }

    fn has_embed(
        &self,
        _: macro_expander_cpp::StableEmbedTokens<'_, 'a>,
        _: u32,
    ) -> Result<u32, ExpansionFailure> {
        unreachable!("this observer does not install the embed builtin")
    }

    fn check_variadic_omission(
        &self,
        _: &StablePPToken<'a>,
        _: u32,
    ) -> Result<(), ExpansionFailure> {
        Ok(())
    }
    fn continue_macro_arguments(&self) -> Result<bool, ExpansionFailure> {
        self.call(5, 0)?;
        Ok(false)
    }
    fn presumed_line(&self, loc: u32) -> Result<u64, ExpansionFailure> {
        self.call(1, loc)?;
        Ok(if loc == 0 {
            u64::MAX
        } else {
            loc as u64 + 10000000000
        })
    }
    fn presumed_file_literal(&self, loc: u32) -> Result<&'a [u8], ExpansionFailure> {
        self.call(2, loc)?;
        Ok(self.filename)
    }
    fn can_include(
        &self,
        name: &ByteString,
        angle: bool,
        next: bool,
    ) -> Result<bool, ExpansionFailure> {
        self.trace.set(text(self.trace.get(), name.as_bytes()));
        self.call(3, u32::from(angle) | (u32::from(next) << 1))?;
        Ok(name.as_bytes() == b"yes.h" && !next)
    }
    fn builtin_version(&self, s: &[u8], len: u32, location: u32) -> Result<u32, ExpansionFailure> {
        self.trace.set(text(self.trace.get(), &s[..len as usize]));
        self.call(6, location)?;
        Ok(macro_expander_cpp::ExpansionEnvironment_builtin_version(
            s, len, location,
        ))
    }
    fn has_target_attribute(&self, s: &[u8], len: u32) -> Result<bool, ExpansionFailure> {
        self.trace.set(text(self.trace.get(), &s[..len as usize]));
        self.call(7, 0)?;
        Ok(self.wasm
            && urc_driver::target_model_h::wasm_function_attribute(s, len as usize)
                != urc_driver::target_model_h::WasmFunctionAttribute::None)
    }
    fn has_feature(&self, s: &[u8], len: u32, _: bool) -> Result<bool, ExpansionFailure> {
        self.trace.set(text(self.trace.get(), &s[..len as usize]));
        self.call(4, 0)?;
        Ok(&s[..len as usize] == b"cxx_alias_templates")
    }
}
fn args(mut h: u64, a: &Arguments) -> u64 {
    for v in [
        a.count,
        a.bounds,
        a.expanded,
        a.token_mark,
        a.expanded_mark,
        a.disabled,
        a.outer,
        a.disabled_top,
        a.disabled_root,
    ] {
        h = mix(h, v as u64);
    }
    h
}

fn main() {
    macro_expander_h::observer::run();
}
