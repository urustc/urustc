//! Source-declared builtin macros: `#[rustc_builtin_macro]` and
//! `#[rustc_builtin_macro(NAME)]` (with an optional derive helper list,
//! `#[rustc_builtin_macro(Default, attributes(default))]`) bind a source
//! core's macro definition to the compiler's builtin of that name, the
//! definition's own name by default. The names are rustc 1.98's
//! `register_builtin_macros` table; a binding is checked as collection
//! reaches its definition (the reference's order: before a later
//! invocation's resolution and before any typing).
//!
//! A bound bang macro expands as the builtin: expansion's builtins, and
//! `pattern_type!`, whose input parses in place as `TYPE is !null`
//! ([`crate::syntax::generated::Grammar::PatternTy`]) and only in type
//! position. Its definition stays a `macro_rules!` record, so its
//! diagnostics name where it is defined, as the reference's do. An
//! exported binding travels with its macro (metadata version 18).

use super::{Builtin, ExpandError, InvPos, Pending, Session};
use crate::attr::{AttrInput, AttrKind};
use crate::configuration::AttrEffect;
use crate::diagnostics::SourceError;
use crate::lexer::{Punct, Span, TokenKind};
use crate::names::NONE;
use crate::syntax::config;
use crate::syntax::generated::{Grammar, Opaques, after_branch, parse_generated};
use crate::syntax::{Ast, Kind, NodeId, Tok};
use crate::tree::NodeKind;

/// rustc 1.98's `register_builtin_macros` names, sorted (bang, attribute
/// and derive macros, `quote` and the contract attributes).
const REGISTERED: [&str; 61] = [
    "Clone",
    "CoercePointee",
    "ConstParamTy",
    "Copy",
    "Debug",
    "Default",
    "Eq",
    "From",
    "Hash",
    "Ord",
    "PartialEq",
    "PartialOrd",
    "alloc_error_handler",
    "asm",
    "assert",
    "autodiff_forward",
    "autodiff_reverse",
    "bench",
    "cfg",
    "cfg_accessible",
    "cfg_eval",
    "cfg_select",
    "column",
    "compile_error",
    "concat",
    "concat_bytes",
    "const_format_args",
    "contracts_ensures",
    "contracts_requires",
    "core_panic",
    "define_opaque",
    "derive",
    "derive_const",
    "eii",
    "eii_declaration",
    "eii_shared_macro",
    "env",
    "file",
    "format_args",
    "format_args_nl",
    "global_allocator",
    "global_asm",
    "include",
    "include_bytes",
    "include_str",
    "iter",
    "line",
    "log_syntax",
    "module_path",
    "naked_asm",
    "offload_kernel",
    "option_env",
    "pattern_type",
    "quote",
    "std_panic",
    "stringify",
    "test",
    "test_case",
    "trace_macros",
    "unreachable",
    "unsafe_eii",
];

const NOT_SOURCE_CORE: &str = "builtin macro binding requires an explicit source-core provider";
const DUPLICATE: &str = "duplicate source builtin macro claim";
const INVALID: &str = "invalid source builtin macro arguments";
pub const UNIMPLEMENTED: &str = "source builtin macro expansion is not implemented";
const TYPE_CONTEXT: &str = "pattern_type requires a type context";
const SELECT_ARROW: &str = "cfg_select branch requires =>";
const SELECT_BRANCH: &str = "cfg_select branch requires a body";
const SELECT_NONE: &str = "none of the predicates in this cfg_select evaluated to true";

/// What a bound definition expands as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Declared {
    /// One of expansion's builtins.
    Bang(Builtin),
    PatternType,
    /// The `derive` attribute macro ([`super::derive`]).
    Derive,
    /// `derive_const`: a `derive` whose impls are `const`.
    DeriveConst,
    /// A derive macro `derive` expands.
    Derivable(super::derive::Derivable),
    /// `cfg_select!`: the first branch whose predicate holds.
    CfgSelect,
    /// `core_panic` and `std_panic`: `$crate::panic::panic_2021!(..)`.
    Panic,
    /// `unreachable`: `$crate::panic::unreachable_2021!(..)`.
    Unreachable,
    /// `assert`: `if !(COND) { .. }` panicking with its message.
    Assert,
    /// `asm!`, `global_asm!` and `naked_asm!`, expanded to the parser's
    /// `builtin # asm(..)` and its kin ([`super::asmargs`]).
    Asm(super::asmargs::AsmMacro),
    /// `format_args!` and `const_format_args!`, or (`true`)
    /// `format_args_nl!` ([`super::format`]).
    Format(bool),
    /// `global_allocator`: the attribute macro defining the allocator
    /// shims over a static ([`super::allocator`]).
    GlobalAllocator,
    /// `alloc_error_handler`: the attribute macro defining `__rg_oom`
    /// over a function ([`super::allocator`]).
    AllocErrorHandler,
    /// `test`: the attribute macro that removes a free function outside
    /// test builds, attribute checking's `#[test]` reached through a
    /// source prelude.
    Test,
    /// A builtin this profile does not expand.
    Other,
}

const ASSERT_CONDITION: &str = "macro requires a boolean expression as an argument";
const ASSERT_COMMA: &str = "expected a comma after the assertion condition";

/// One part of a synthesized expansion ([`Session::expand_synthesized`]).
#[derive(Clone, Copy)]
pub(super) enum Part<'a> {
    /// `$crate` of the definition.
    Crate,
    /// A token the builtin writes.
    Text(TokenKind, &'a str),
    /// The invocation's input tokens `first..end`, flattened.
    Input(usize, usize),
    /// A token the builtin writes at `span` of the invocation, in that
    /// site's hygiene context (a `format_args!` capture).
    Spelled(TokenKind, crate::lexer::Span, &'a str),
}

const PATH_SEP: Part<'static> = Part::Text(TokenKind::Punct(Punct::PathSep), "::");
const BANG: Part<'static> = Part::Text(TokenKind::Punct(Punct::Not), "!");
const OPEN_PAREN: Part<'static> = Part::Text(TokenKind::Punct(Punct::OpenParen), "(");
const CLOSE_PAREN: Part<'static> = Part::Text(TokenKind::Punct(Punct::CloseParen), ")");

pub(super) const fn word(text: &str) -> Part<'_> {
    Part::Text(TokenKind::Ident, text)
}

impl Declared {
    pub fn of(name: &str) -> Declared {
        match name {
            "pattern_type" => return Declared::PatternType,
            "cfg_select" => return Declared::CfgSelect,
            "core_panic" | "std_panic" => return Declared::Panic,
            "unreachable" => return Declared::Unreachable,
            "assert" => return Declared::Assert,
            "asm" => return Declared::Asm(super::asmargs::AsmMacro::Inline),
            "global_asm" => return Declared::Asm(super::asmargs::AsmMacro::Global),
            "naked_asm" => return Declared::Asm(super::asmargs::AsmMacro::Naked),
            "format_args" | "const_format_args" => return Declared::Format(false),
            "format_args_nl" => return Declared::Format(true),
            "derive" => return Declared::Derive,
            "derive_const" => return Declared::DeriveConst,
            "global_allocator" => return Declared::GlobalAllocator,
            "alloc_error_handler" => return Declared::AllocErrorHandler,
            "test" => return Declared::Test,
            _ => {}
        }
        if let Some(derivable) = super::derive::Derivable::of(name) {
            return Declared::Derivable(derivable);
        }
        match Builtin::ALL.iter().find(|b| b.name() == name) {
            Some(&builtin) => Declared::Bang(builtin),
            None => Declared::Other,
        }
    }
}

/// The builtin `attrs` (of a definition named `own`) bind, if any:
/// `Err((offset, message))` for a binding outside a source core, a
/// second claim, malformed arguments or an unregistered name.
pub fn claim(
    ast: &Ast,
    src: &str,
    attrs: &[AttrEffect],
    own: &str,
    source_core: bool,
) -> Result<Option<String>, (u32, &'static str)> {
    let forest = ast.attr_forest();
    let mut claims = attrs.iter().filter_map(|effect| match effect.attr.kind {
        AttrKind::Normal(item) if item.path.is_word(forest, src, "rustc_builtin_macro") => {
            Some((effect.attr.span.lo, item.input))
        }
        _ => None,
    });
    let Some((at, input)) = claims.next() else {
        return Ok(None);
    };
    if !source_core {
        return Err((at, NOT_SOURCE_CORE));
    }
    if let Some((second, _)) = claims.next() {
        return Err((second, DUPLICATE));
    }
    let name = match input {
        AttrInput::Word => own.to_owned(),
        AttrInput::Group(group) => {
            let range = forest.children(group);
            let parts: Vec<u32> =
                std::iter::successors(Some(range.start).filter(|&id| id < range.end), |&id| {
                    Some(forest.node(id).after).filter(|&next| next < range.end)
                })
                .collect();
            let token = |id: u32| match forest.node(id).kind {
                NodeKind::Token(kind) => Some((kind, &src[forest.node(id).span.range()])),
                NodeKind::Group(_) => None,
            };
            let helpers = |rest: &[u32]| match rest {
                [] => true,
                [comma, word, list] => {
                    token(*comma).is_some_and(|(_, t)| t == ",")
                        && token(*word).is_some_and(|(_, t)| t == "attributes")
                        && matches!(
                            forest.node(*list).kind,
                            NodeKind::Group(crate::tree::Delim::Paren)
                        )
                }
                _ => false,
            };
            match parts.split_first() {
                Some((&first, rest)) if helpers(rest) => match token(first) {
                    Some((TokenKind::Ident, word)) => word.to_owned(),
                    _ => return Err((at, INVALID)),
                },
                _ => return Err((at, INVALID)),
            }
        }
        AttrInput::Value { .. } => return Err((at, INVALID)),
    };
    match REGISTERED.binary_search(&name.as_str()) {
        Ok(_) => Ok(Some(name)),
        Err(_) => Err((at, UNIMPLEMENTED)),
    }
}

impl Session<'_> {
    /// Expands invocation `p` of `mac`, bound to builtin `declared`.
    pub(super) fn expand_declared(
        &mut self,
        p: Pending,
        mac: u32,
        declared: Declared,
    ) -> Result<(), ExpandError> {
        match declared {
            Declared::Bang(builtin) => self.expand_builtin(p, mac, builtin),
            Declared::PatternType => self.expand_pattern_type(p, mac),
            Declared::CfgSelect => self.expand_cfg_select(p, mac),
            Declared::Panic | Declared::Unreachable => {
                // rustc's `edition_panic`.
                let last = match (declared, self.panics_2021(&p)) {
                    (Declared::Panic, true) => "panic_2021",
                    (Declared::Panic, false) => "panic_2015",
                    (_, true) => "unreachable_2021",
                    (_, false) => "unreachable_2015",
                };
                let parts = [
                    Part::Crate,
                    PATH_SEP,
                    word("panic"),
                    PATH_SEP,
                    word(last),
                    BANG,
                    OPEN_PAREN,
                    Part::Input(0, usize::MAX),
                    CLOSE_PAREN,
                ];
                self.expand_synthesized(p, mac, &parts)
            }
            Declared::Assert => self.expand_assert(p, mac),
            Declared::Format(newline) => self.expand_format(p, mac, newline),
            Declared::Asm(kind) => self.expand_asm(p, mac, kind),
            Declared::Derive
            | Declared::DeriveConst
            | Declared::Derivable(_)
            | Declared::GlobalAllocator
            | Declared::AllocErrorHandler
            | Declared::Test
            | Declared::Other => {
                let lo = self.c.krate.files[p.ctx.file as usize]
                    .ast
                    .node(p.node)
                    .span
                    .lo;
                Err(self.uncommitted_error(&p, mac, lo, UNIMPLEMENTED.into()))
            }
        }
    }

    /// `cfg_select! { PREDICATE => BRANCH ... _ => BRANCH }` (rustc's
    /// `parse_cfg_select`): the first branch whose predicate holds, or
    /// the first wildcard's, parses in place as the invocation's
    /// position. A branch is a brace group (its contents, with an
    /// optional comma after it) or an expression ([`after_branch`]). The
    /// branches that are not taken must parse in that position as well.
    fn expand_cfg_select(&mut self, p: Pending, mac: u32) -> Result<(), ExpandError> {
        let id = self.commit(&p, mac, NONE, 1);
        let mut toks = std::mem::take(&mut self.toks);
        let mut demanded = Vec::new();
        let branches = self.select_branches(&p, &mut toks, &mut demanded);
        let placed = branches.and_then(|branches| self.parse_branches(&p, &toks, &branches));
        self.toks = toks;
        let file = p.ctx.file;
        let state = self.state();
        state.hold_unexpected(p.ctx.lint, file, Some(demanded));
        match placed {
            Ok((root, generated, first_node)) => {
                self.place(&p, id, root, generated, first_node, None)
            }
            Err(error) => Err(self.config_error(id, file, error)),
        }
    }

    /// The branches of `cfg_select!` invocation `p`: the source range of
    /// each and whether its predicate holds. `toks` becomes the input's
    /// tokens, and `demanded` the options the predicates ask for.
    fn select_branches(
        &mut self,
        p: &Pending,
        toks: &mut Vec<Tok>,
        demanded: &mut Vec<crate::configuration::Demand>,
    ) -> Result<Vec<(bool, Span)>, SourceError> {
        let file = p.ctx.file;
        let (k, state) = self.parts();
        let edition = k.edition_of(file);
        let source = &k.files[file as usize];
        let slot_lo = source.ast.node(p.node).span.lo;
        let Kind::Macro { capture, .. } = source.ast.node(p.node).kind else {
            unreachable!("an invocation is a macro node");
        };
        let forest = &source.ast.capture(capture).forest;
        super::builtins::flatten(forest, &source.text, toks);
        let opaques = Opaques {
            source: Some(state.engine.macros.fragments.source()),
            refs: &state.files[file as usize].opaques,
            meta_toks: &state.engine.macros.meta_toks,
            whole_statements: state.engine.macros.fragments.whole_statements,
            platform: state.config.platform,
        };
        let children = forest.children(0);
        let mut scratch = Ast::empty();
        let mut branches = Vec::new();
        let mut at = children.start;
        while at < children.end {
            let node = *forest.node(at);
            let wildcard = node.kind == NodeKind::Token(TokenKind::Ident)
                && &source.text[node.span.range()] == "_";
            let (value, arrow) = if wildcard {
                (true, at + 1)
            } else {
                let allowance = |offset, feature: &str| state.allows_cfg(file, offset, feature);
                let mut ext = state.cfg_ext(file, slot_lo, &allowance);
                if let Some(captured) = &mut ext.captured {
                    captured.unit = Some(&source.ast);
                }
                let mut evaluator =
                    crate::configuration::Evaluator::new(forest, &source.text, &state.config)
                        .with_ext(ext)
                        .demanding(state.checks_options());
                let end = forest.find_sibling(at, children.end, Punct::FatArrow);
                let predicate = evaluator.predicate(at, end, 1);
                demanded.extend(evaluator.demanded.take().unwrap_or_default());
                match predicate.map_err(SourceError::from)? {
                    (value, after) if after == end => (value, end),
                    (_, after) => {
                        return Err(SourceError::new(forest.offset(after), SELECT_ARROW));
                    }
                }
            };
            if arrow >= children.end || !forest.node(arrow).is_punct(Punct::FatArrow) {
                return Err(SourceError::new(forest.offset(arrow), SELECT_ARROW));
            }
            let body = arrow + 1;
            if body >= children.end {
                return Err(SourceError::new(forest.offset(body), SELECT_BRANCH));
            }
            let Span { lo, hi } = forest.node(body).span;
            at = forest.node(body).after;
            if forest.node(body).kind == NodeKind::Group(crate::tree::Delim::Brace) {
                branches.push((
                    value,
                    Span {
                        lo: lo + 1,
                        hi: hi - 1,
                    },
                ));
                if at < children.end && forest.node(at).is_punct(Punct::Comma) {
                    at += 1;
                }
                continue;
            }
            let rest = &toks[toks.partition_point(|tok| tok.span.lo < lo)..];
            let eof = forest.offset(children.end);
            let (hi, next) = after_branch(
                &source.text,
                rest,
                eof,
                &mut scratch,
                Some(&opaques),
                edition,
            )?;
            while at < children.end && forest.node(at).span.lo < next {
                at = forest.node(at).after;
            }
            branches.push((value, Span { lo, hi }));
        }
        Ok(branches)
    }

    /// Parses `branches`, source ranges of the tokens `toks`, in the
    /// position of invocation `p`, and configures the one taken: its root,
    /// its range and the first node of its unit's arena that is its.
    fn parse_branches(
        &mut self,
        p: &Pending,
        toks: &[Tok],
        branches: &[(bool, Span)],
    ) -> Result<(NodeId, Span, u32), SourceError> {
        let file = p.ctx.file;
        let (k, state) = self.parts();
        let edition = k.edition_of(file);
        let source = &mut k.files[file as usize];
        let slot_lo = source.ast.node(p.node).span.lo;
        let Some(taken) = branches.iter().position(|&(value, _)| value) else {
            return Err(SourceError::new(slot_lo, SELECT_NONE));
        };
        let first_node = source.ast.nodes().len() as u32;
        let owners_from = source.ast.owner_count();
        let opaques = Opaques {
            source: Some(state.engine.macros.fragments.source()),
            refs: &state.files[file as usize].opaques,
            meta_toks: &state.engine.macros.meta_toks,
            whole_statements: state.engine.macros.fragments.whole_statements,
            platform: state.config.platform,
        };
        let mut scratch = Ast::empty();
        let mut placed = None;
        for (at, &(_, Span { lo, hi })) in branches.iter().enumerate() {
            let first = toks.partition_point(|tok| tok.span.lo < lo);
            let last = toks.partition_point(|tok| tok.span.lo < hi);
            let body = &toks[first..last];
            let lo = body.first().map_or(hi, |tok| tok.span.lo);
            let into = match at == taken {
                true => &mut source.ast,
                false => &mut scratch,
            };
            let root = parse_generated(
                &source.text,
                body,
                lo,
                hi,
                into,
                p.pos.grammar(),
                Some(&opaques),
                edition,
                state.config.skip_docs,
            )?;
            if at == taken {
                placed = Some((root, Span { lo, hi }, first_node));
            }
        }
        let allowance = |offset, feature: &str| state.allows_cfg(file, offset, feature);
        let ext = state.cfg_ext(file, slot_lo, &allowance);
        config::configure_more(
            &mut source.ast,
            &source.text,
            &state.config,
            &mut source.configured,
            owners_from,
            Some(ext),
        )?;
        Ok(placed.expect("a branch is taken"))
    }

    /// Expands invocation `p` of `mac` to the tokens `parts` (rustc's
    /// builtins that build an invocation or expression around their
    /// input), transcribed and parsed as a `macro_rules!` output.
    pub(super) fn expand_synthesized(
        &mut self,
        p: Pending,
        mac: u32,
        parts: &[Part<'_>],
    ) -> Result<(), ExpandError> {
        let id = self.commit(&p, mac, NONE, 0);
        self.synthesize(p, mac, id, parts)
    }

    /// [`Self::expand_synthesized`] for committed expansion `id`.
    pub(super) fn synthesize(
        &mut self,
        p: Pending,
        mac: u32,
        id: u32,
        parts: &[Part<'_>],
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let mut toks = std::mem::take(&mut self.toks);
        let (k, state) = self.parts();
        let super::MacroKind::Rules {
            file: def_file,
            node: def_node,
            ..
        } = state.macros[mac as usize].kind
        else {
            unreachable!("a declared builtin is a source definition");
        };
        // An imported declaration (a source client's `format_args!` from
        // its core) has no node: its unit's start stands for it.
        let def_span = match def_node {
            NONE => crate::lexer::Span { lo: 0, hi: 0 },
            node => {
                k.files[def_file as usize]
                    .ast
                    .node(crate::syntax::NodeId::from_index(node))
                    .span
            }
        };
        let source = &k.files[file as usize];
        let Kind::Macro { capture, .. } = source.ast.node(p.node).kind else {
            unreachable!("an invocation is a macro node");
        };
        super::builtins::flatten(&source.ast.capture(capture).forest, &source.text, &mut toks);
        let macros = &mut state.engine.macros;
        let start = macros.pieces.len() as u32;
        for part in parts {
            match *part {
                Part::Crate => macros.pieces.push(crate::macros::Piece::Crate(def_span)),
                Part::Text(kind, text) => macros.push_generated(kind, def_span, text),
                Part::Spelled(kind, span, text) => macros.push_spelled(kind, span, text, true),
                Part::Input(first, end) => {
                    for tok in &toks[first.min(toks.len())..end.min(toks.len())] {
                        let Some(kind) = tok.kind else { continue };
                        macros.pieces.push(crate::macros::Piece::Token {
                            origin: crate::macros::Origin::Invocation,
                            kind,
                            span: tok.span,
                        });
                    }
                }
            }
        }
        let captures = macros.captures.len() as u32;
        let expansion = crate::macros::Expansion {
            rule: NONE,
            parser_calls: 0,
            pieces: (start, macros.pieces.len() as u32),
            captures: (captures, captures),
        };
        self.toks = toks;
        self.build_image(&p, id + 1, def_file, expansion)?;
        self.install(&p, id, p.pos.grammar())
    }

    /// Whether invocation `p` panics as the 2021 edition does
    /// ([`super::State::panics_2021`]).
    fn panics_2021(&mut self, p: &Pending) -> bool {
        let file = p.ctx.file;
        let (k, state) = self.parts();
        let lo = k.files[file as usize].ast.node(p.node).span.lo;
        state.panics_2021(k, file, lo)
    }

    /// `assert!(COND)` and `assert!(COND, MESSAGE..)` (rustc's
    /// `expand_assert` without `generic_assert`): `if !(COND) {
    /// $crate::panic::panic_2021!(MESSAGE..) }` (the 2015 form before
    /// that edition), or a call of
    /// `$crate::panicking::panic` with `"assertion failed: COND"`.
    fn expand_assert(&mut self, p: Pending, mac: u32) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let source = &self.c.krate.files[file as usize];
        let Kind::Macro { capture, .. } = source.ast.node(p.node).kind else {
            unreachable!("an invocation is a macro node");
        };
        let close = source.ast.capture(capture).span.hi - 1;
        let mut toks = std::mem::take(&mut self.toks);
        super::builtins::flatten(&source.ast.capture(capture).forest, &source.text, &mut toks);
        // The condition is the longest expression at the start (rustc's
        // `parse_assert_args`); a comma and a message may follow it.
        let (k, state) = self.parts();
        let source = &k.files[file as usize];
        let edition = k.edition_of(file);
        let parsed = match toks.first() {
            None => Err(SourceError::new(close, ASSERT_CONDITION)),
            Some(&first) => crate::syntax::parse_fragment(
                &source.text,
                &toks,
                0,
                first,
                close,
                crate::syntax::Fragment::Expr,
                &mut state.engine.macros.fragments,
                &state.files[file as usize].opaques,
                &state.engine.macros.meta_toks,
                edition,
            )
            .map_err(SourceError::from)
            .and_then(|parsed| match toks.get(parsed.end) {
                Some(tok) if !parsed.rest.is_eof() && parsed.rest.span.lo != tok.span.lo => {
                    Err(SourceError::new(parsed.rest.span.lo, ASSERT_COMMA))
                }
                Some(tok) if tok.kind != Some(TokenKind::Punct(Punct::Comma)) => {
                    Err(SourceError::new(tok.span.lo, ASSERT_COMMA))
                }
                _ => Ok(parsed.end),
            }),
        };
        let split = match parsed {
            Ok(split) => split,
            Err(error) => {
                self.toks = toks;
                return Err(self.uncommitted_error(&p, mac, error.offset, error.message.into()));
            }
        };
        let forest = &source.ast.capture(capture).forest;
        let children = forest.children(0);
        // The forest child that starts the comma (`children.end` for none).
        let cut = toks.get(split).map_or(u32::MAX, |tok| tok.span.lo);
        let comma = (children.start..children.end)
            .find(|&id| forest.node(id).span.lo >= cut)
            .unwrap_or(children.end);
        let condition =
            super::text::stringify_range(forest, &source.text, children.start, comma, edition);
        let message = split + 1 < toks.len();
        self.toks = toks;
        let form = match self.panics_2021(&p) {
            true => "panic_2021",
            false => "panic_2015",
        };
        let failed = super::builtins::string_literal(&format!("assertion failed: {condition}"));
        let mut parts = vec![
            word("if"),
            BANG,
            OPEN_PAREN,
            Part::Input(0, split),
            CLOSE_PAREN,
            Part::Text(TokenKind::Punct(Punct::OpenBrace), "{"),
            Part::Crate,
            PATH_SEP,
        ];
        if message {
            parts.extend([
                word("panic"),
                PATH_SEP,
                word(form),
                BANG,
                OPEN_PAREN,
                Part::Input(split + 1, usize::MAX),
                CLOSE_PAREN,
            ]);
        } else {
            parts.extend([
                word("panicking"),
                PATH_SEP,
                word("panic"),
                OPEN_PAREN,
                Part::Text(TokenKind::Str, &failed),
                CLOSE_PAREN,
            ]);
        }
        parts.push(Part::Text(TokenKind::Punct(Punct::CloseBrace), "}"));
        self.expand_synthesized(p, mac, &parts)
    }

    /// `pattern_type!(TYPE is !null)` in type position: its input parses
    /// in place into the invocation's slot.
    fn expand_pattern_type(&mut self, p: Pending, mac: u32) -> Result<(), ExpandError> {
        let id = self.commit(&p, mac, NONE, 1);
        let file = p.ctx.file;
        let mut toks = std::mem::take(&mut self.toks);
        let (k, state) = self.parts();
        let edition = k.edition_of(file);
        let source = &mut k.files[file as usize];
        let Kind::Macro { capture, .. } = source.ast.node(p.node).kind else {
            unreachable!("an invocation is a macro node");
        };
        let capture = source.ast.capture(capture);
        super::builtins::flatten(&capture.forest, &source.text, &mut toks);
        let close = capture.span.hi - 1;
        let lo = toks.first().map_or(close, |tok| tok.span.lo);
        if p.pos != InvPos::Ty {
            self.toks = toks;
            return Err(self.expansion_error(id, file, lo, TYPE_CONTEXT.into()));
        }
        let slot_lo = source.ast.node(p.node).span.lo;
        let first_node = source.ast.nodes().len() as u32;
        let owners_from = source.ast.owner_count();
        let opaques = Opaques {
            source: Some(state.engine.macros.fragments.source()),
            refs: &state.files[file as usize].opaques,
            meta_toks: &state.engine.macros.meta_toks,
            whole_statements: state.engine.macros.fragments.whole_statements,
            platform: state.config.platform,
        };
        let parsed = parse_generated(
            &source.text,
            &toks,
            lo,
            close,
            &mut source.ast,
            Grammar::PatternTy,
            Some(&opaques),
            edition,
            state.config.skip_docs,
        )
        .map_err(SourceError::from)
        .and_then(|root| {
            let allowance = |offset, feature: &str| state.allows_cfg(file, offset, feature);
            let ext = state.cfg_ext(file, slot_lo, &allowance);
            config::configure_more(
                &mut source.ast,
                &source.text,
                &state.config,
                &mut source.configured,
                owners_from,
                Some(ext),
            )
            .map(|()| root)
        });
        self.toks = toks;
        let root = match parsed {
            Ok(root) => root,
            Err(error) => return Err(self.config_error(id, file, error)),
        };
        let generated = crate::lexer::Span { lo, hi: close };
        self.place(&p, id, root, generated, first_node, None)
    }
}
