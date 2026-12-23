//! The builtin macros (PA8): `cfg!`, the location macros, `stringify!`
//! and the eager `concat!`, `compile_error!`, `env!`, `include_str!`,
//! `include_bytes!` and `include!`; PA26's eager `option_env!`, a core
//! library macro outside the builtin prelude's numbered definitions.
//!
//! A builtin's value is one literal token spelled in its unit's image and
//! parsed by the ordinary parser, so it gets typed literal storage like
//! any other literal. Eager builtins parse their argument list once into
//! temporary nodes, wait for the invocations inside it and resume when the
//! last one finishes.

use std::borrow::Cow;

use super::InvPos;
use super::{Awaited, Eager, ExpandError, Pending, Session};
use crate::cfg::Evaluator;
use crate::diag::SourceError;
use crate::lexer::{Punct, Span, TokenKind};
use crate::literal::Literal;
use crate::names::{NONE, walk};
use crate::syntax::config;
use crate::syntax::generated::{
    Grammar, IncludeGrammar, ItemContext, Opaques, parse_generated, parse_included,
};
use crate::syntax::{Kind, NodeId, Tok, UnOp, classify};
use crate::tree::{self, Forest, NodeKind};

pub const NAMES: [&str; 12] = [
    "cfg",
    "line",
    "column",
    "file",
    "module_path",
    "stringify",
    "concat",
    "compile_error",
    "env",
    "include_str",
    "include_bytes",
    "include",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Builtin {
    Cfg,
    Line,
    Column,
    File,
    ModulePath,
    Stringify,
    Concat,
    CompileError,
    Env,
    IncludeStr,
    IncludeBytes,
    Include,
    OptionEnv,
}

impl Builtin {
    pub const ALL: [Builtin; 13] = [
        Builtin::Cfg,
        Builtin::Line,
        Builtin::Column,
        Builtin::File,
        Builtin::ModulePath,
        Builtin::Stringify,
        Builtin::Concat,
        Builtin::CompileError,
        Builtin::Env,
        Builtin::IncludeStr,
        Builtin::IncludeBytes,
        Builtin::Include,
        Builtin::OptionEnv,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Builtin::OptionEnv => "option_env",
            _ => NAMES[self as usize],
        }
    }

    fn is_eager(self) -> bool {
        matches!(
            self,
            Builtin::Concat
                | Builtin::CompileError
                | Builtin::Env
                | Builtin::IncludeStr
                | Builtin::IncludeBytes
                | Builtin::Include
                | Builtin::OptionEnv
        )
    }
}

/// Lists the tokens inside a capture's outer group.
pub(super) fn flatten(forest: &Forest, text: &str, out: &mut Vec<Tok>) {
    flatten_nodes(forest, text, forest.children(0), out);
}

/// Lists the tokens of token trees `nodes`.
pub(super) fn flatten_nodes(
    forest: &Forest,
    text: &str,
    nodes: std::ops::Range<u32>,
    out: &mut Vec<Tok>,
) {
    out.clear();
    let mut open: Vec<(u32, u32, Punct)> = Vec::new();
    for id in nodes {
        while let Some(&(after, hi, close)) = open.last()
            && after <= id
        {
            open.pop();
            out.push(punct_tok(close, hi - 1));
        }
        let node = *forest.node(id);
        match node.kind {
            NodeKind::Group(delim) => {
                let (punct, close) = match delim {
                    tree::Delim::Paren => (Punct::OpenParen, Punct::CloseParen),
                    tree::Delim::Bracket => (Punct::OpenBracket, Punct::CloseBracket),
                    tree::Delim::Brace => (Punct::OpenBrace, Punct::CloseBrace),
                };
                out.push(punct_tok(punct, node.span.lo));
                open.push((node.after, node.span.hi, close));
            }
            NodeKind::Token(kind) => out.push(classify(text, node.span, kind)),
        }
    }
    while let Some((_, hi, close)) = open.pop() {
        out.push(punct_tok(close, hi - 1));
    }
}

fn punct_tok(punct: Punct, lo: u32) -> Tok {
    Tok {
        span: Span { lo, hi: lo + 1 },
        kind: Some(TokenKind::Punct(punct)),
        kw: None,
    }
}

/// The offsets of the line feeds of `src`.
/// A Rust string literal spelling of `value`: the pinned `escape_debug`
/// form (non-printable characters as `\u{..}`), with single quotes left
/// as they are.
pub(super) fn string_literal(value: &str) -> String {
    let escaped = value.escape_debug().to_string().replace("\\'", "'");
    let mut out = String::with_capacity(escaped.len() + 2);
    out.push('"');
    out.push_str(&escaped);
    out.push('"');
    out
}

pub(super) fn byte_string_literal(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() + 3);
    out.push_str("b\"");
    for &b in bytes {
        match b {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            0x20..=0x7e => out.push(b as char),
            _ => out.push_str(&format!("\\x{b:02x}")),
        }
    }
    out.push('"');
    out
}

impl Session<'_> {
    pub(super) fn expand_builtin(
        &mut self,
        p: Pending,
        mac: u32,
        builtin: Builtin,
    ) -> Result<(), ExpandError> {
        if builtin.is_eager() {
            return self.start_eager(p, mac, builtin);
        }
        let id = self.commit(&p, mac, NONE, 0);
        let file = p.ctx.file;
        let source = &self.c.krate.files[file as usize];
        let Kind::Macro { capture, .. } = source.ast.node(p.node).kind else {
            unreachable!("an invocation is a macro node");
        };
        let capture = source.ast.capture(capture);
        let first_arg = capture.forest.children(0);
        let first_offset =
            (!first_arg.is_empty()).then(|| capture.forest.node(first_arg.start).span.lo);
        let (spelling, kind) = match builtin {
            Builtin::Cfg => {
                let state = self.c.pa8.as_deref().expect("expansion state");
                let allowance = |offset, feature: &str| state.allows_cfg(file, offset, feature);
                let mut ext = state.cfg_ext(file, source.ast.node(p.node).span.lo, &allowance);
                if let Some(captured) = &mut ext.captured {
                    captured.unit = Some(&source.ast);
                }
                let mut evaluator = Evaluator::new(&capture.forest, &source.text, &state.config)
                    .with_ext(ext)
                    .demanding(state.checks_options());
                let range = capture.forest.children(0);
                let value = match evaluator.predicate(range.start, range.end, 1) {
                    Ok((value, after)) if after == range.end => Ok(value),
                    Ok((_, after)) => Err(SourceError::new(
                        capture.forest.offset(after),
                        "cfg requires exactly one predicate",
                    )),
                    Err(error) => Err(SourceError::from(error)),
                };
                let demanded = evaluator.demanded.take();
                self.state().hold_unexpected(p.ctx.lint, file, demanded);
                match value {
                    Ok(value) => (
                        if value { "true" } else { "false" }.to_owned(),
                        TokenKind::Ident,
                    ),
                    // A gate error keeps the `cfg!` ancestry, as every
                    // other error of its predicate (the reference).
                    Err(error) => {
                        return Err(self.expansion_error(
                            id,
                            file,
                            error.offset,
                            error.message.into(),
                        ));
                    }
                }
            }
            Builtin::Line | Builtin::Column | Builtin::File => {
                if let Some(offset) = first_offset {
                    return Err(self.expansion_error(
                        id,
                        file,
                        offset,
                        "location builtin takes no arguments".into(),
                    ));
                }
                let lo = source.ast.node(p.node).span.lo;
                let state = self.c.pa8.as_deref_mut().expect("expansion state");
                let (cause_file, cause_lo) = state.cause_site(file, lo);
                let (phys_file, offset) = state.physical(cause_file, cause_lo);
                let text = &self.c.krate.files[phys_file as usize].text;
                let info = &mut state.files[phys_file as usize];
                if info.line_starts.is_empty() {
                    let src = &text.as_bytes()[..info.src_len as usize];
                    info.line_starts = crate::source::line_starts(src);
                }
                let line = info.line_starts.partition_point(|&start| start <= offset);
                let state = self.c.pa8.as_deref().expect("expansion state");
                match builtin {
                    Builtin::Line => (format!("{line}u32"), TokenKind::Integer),
                    Builtin::Column => {
                        let start = state.files[phys_file as usize].line_starts[line - 1];
                        let column = text[start as usize..offset as usize].chars().count() + 1;
                        (format!("{column}u32"), TokenKind::Integer)
                    }
                    _ => {
                        let path = super::requested_path(&state.files, cause_file, cause_lo);
                        (string_literal(path), TokenKind::Str)
                    }
                }
            }
            Builtin::ModulePath => {
                if let Some(offset) = first_offset {
                    return Err(self.expansion_error(
                        id,
                        file,
                        offset,
                        "location builtin takes no arguments".into(),
                    ));
                }
                // A whole-graph guest's root module is named after its
                // crate (PA33).
                let mut parts = Vec::new();
                let mut module = p.ctx.module;
                while module != NONE {
                    let m = &self.c.krate.modules[module as usize];
                    parts.push(match module {
                        0 => self.crate_name.clone(),
                        _ => self.c.krate.name(m.name).to_owned(),
                    });
                    module = m.parent;
                }
                parts.reverse();
                (string_literal(&parts.join("::")), TokenKind::Str)
            }
            Builtin::Stringify => {
                let state = self.c.pa8.as_deref().expect("expansion state");
                let spacings = super::text::Spacings {
                    units: &self.c.krate.files,
                    infos: &state.files,
                    file,
                    inners: &[],
                };
                let edition = self.c.krate.edition_of(file);
                let value =
                    super::text::stringify(&capture.forest, &source.text, spacings, edition);
                (string_literal(&value), TokenKind::Str)
            }
            _ => unreachable!("an eager builtin"),
        };
        self.install_value(&p, id, &spelling, kind)
    }

    /// Parses an eager builtin's argument list and queues the invocations
    /// inside it.
    fn start_eager(&mut self, p: Pending, mac: u32, builtin: Builtin) -> Result<(), ExpandError> {
        let id = self.commit(&p, mac, NONE, 1);
        self.wait_eager(p, id, Awaited::Builtin(builtin))
    }

    /// Parses `toks`, written up to `close` for the syntax at `slot_lo` of
    /// unit `file`, into configured nodes no syntax holds.
    pub(super) fn parse_waiting(
        &mut self,
        file: u32,
        (slot_lo, close): (u32, u32),
        toks: &[Tok],
        grammar: Grammar,
    ) -> Result<NodeId, SourceError> {
        let (k, state) = self.parts();
        let edition = k.edition_of(file);
        let source = &mut k.files[file as usize];
        // An empty argument list spans nothing at offset 0.
        let lo = toks.first().map_or(0, |tok| tok.span.lo);
        let owners_from = source.ast.owner_count();
        let opaques = Opaques {
            source: Some(state.engine.macros.fragments.source()),
            refs: &state.files[file as usize].opaques,
            meta_toks: &state.engine.macros.meta_toks,
            whole_statements: state.engine.macros.fragments.whole_statements,
        };
        let root = parse_generated(
            &source.text,
            toks,
            lo,
            close,
            &mut source.ast,
            grammar,
            Some(&opaques),
            edition,
            state.config.skip_docs,
        )?;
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
        Ok(root)
    }

    /// Parses committed eager invocation `p` (expansion `id`)'s arguments
    /// and queues the invocations inside them — only the first
    /// argument's for a `format_args!` template (PA32) — finishing once
    /// they expand.
    pub(super) fn wait_eager(
        &mut self,
        p: Pending,
        id: u32,
        awaited: Awaited,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let mut toks = std::mem::take(&mut self.toks);
        let source = &self.c.krate.files[file as usize];
        let Kind::Macro { capture, .. } = source.ast.node(p.node).kind else {
            unreachable!("an invocation is a macro node");
        };
        let capture = source.ast.capture(capture);
        flatten(&capture.forest, &source.text, &mut toks);
        let close = capture.span.hi - 1;
        let slot_lo = source.ast.node(p.node).span.lo;
        let args_first = self.c.krate.files[file as usize].ast.nodes().len() as u32;
        let parsed = self.parse_waiting(file, (slot_lo, close), &toks, Grammar::Args);
        self.toks = toks;
        let args = parsed.map_err(|error| self.config_error(id, file, error))?;
        // No later phase walks them.
        let (_, state) = self.parts();
        let retired = &mut state.files[file as usize].retired;
        retired.push(args_first..args.index() + 1);
        // The invocations inside the arguments, in source order.
        let mut found = Vec::new();
        let ast = &self.c.krate.files[file as usize].ast;
        let mut stack = match (awaited, ast.node(args).kind) {
            (Awaited::Format(_), Kind::Expansion { items, .. }) => ast
                .list(items)
                .first()
                .map(|&raw| NodeId::from_index(raw))
                .into_iter()
                .collect(),
            _ => vec![args],
        };
        let mut children = Vec::new();
        while let Some(node) = stack.pop() {
            if let Kind::Macro { .. } = ast.node(node).kind {
                found.push(node);
                continue;
            }
            children.clear();
            walk::children(ast, node, &mut children);
            stack.extend(children.iter().rev());
        }
        let first_lo = match ast.node(args).kind {
            Kind::Expansion { items, .. } => ast
                .list(items)
                .first()
                .map_or(0, |&raw| ast.node(NodeId::from_index(raw)).span.lo),
            _ => 0,
        };
        let waiter = self.eagers.len() as u32;
        self.eagers.push(Eager {
            pending: p,
            id,
            awaited,
            args,
            remaining: found.len() as u32,
            first_lo,
        });
        if found.is_empty() {
            self.queue.push_back(super::Work::Finish(waiter));
            return Ok(());
        }
        for &node in found.iter() {
            self.queue.push_back(super::Work::Invocation(Pending {
                ctx: p.ctx,
                node,
                pos: super::InvPos::Expr,
                textual: p.textual,
                text_node: NONE,
                parent: id + 1,
                depth: p.depth + 1,
                waiter,
                found: p.found,
            }));
        }
        Ok(())
    }

    /// Computes an eager builtin's value once its arguments are expanded.
    pub(super) fn finish_eager(&mut self, waiter: u32) -> Result<(), ExpandError> {
        let Eager {
            pending: p,
            id,
            awaited,
            args,
            first_lo,
            ..
        } = self.eagers[waiter as usize];
        let file = p.ctx.file;
        let builtin = match awaited {
            Awaited::Builtin(builtin) => builtin,
            Awaited::Format(newline) => return self.finish_format(p, id, args, newline),
            Awaited::Value => return self.check_value(file, args),
        };
        let source = &self.c.krate.files[file as usize];
        let ast = &source.ast;
        let Kind::Expansion { items, .. } = ast.node(args).kind else {
            unreachable!("an argument list");
        };
        let list: Vec<NodeId> = ast
            .list(items)
            .iter()
            .map(|&raw| NodeId::from_index(raw))
            .collect();
        let first_offset = list.first().map_or(0, |&arg| ast.node(arg).span.lo);
        let original = ast.node(p.node).span;
        let string_arg = |node: NodeId| -> Option<String> {
            match ast.node(node).kind {
                Kind::Literal(lit) => match ast.literal_value(&source.text, lit) {
                    Literal::Str(value) => Some(value.to_owned()),
                    _ => None,
                },
                _ => None,
            }
        };
        let fail = |this: &mut Self, offset: u32, message: Cow<'static, str>| {
            Err(this.expansion_error(id, file, offset, message))
        };
        match builtin {
            Builtin::Concat => {
                let mut value = String::new();
                for &arg in &list {
                    if let Err((offset, message)) = concat_arg(ast, &source.text, arg, &mut value) {
                        return fail(self, offset, message.into());
                    }
                }
                let spelling = string_literal(&value);
                self.install_value(&p, id, &spelling, TokenKind::Str)?;
            }
            Builtin::CompileError => {
                let message = match list.as_slice() {
                    [arg] => string_arg(*arg),
                    _ => None,
                };
                let Some(message) = message else {
                    return fail(
                        self,
                        first_lo,
                        "builtin requires one string literal argument".into(),
                    );
                };
                let offset = ast.node(list[0]).span.lo;
                return fail(self, offset, message.into());
            }
            Builtin::Env => {
                let strings: Option<Vec<String>> =
                    list.iter().map(|&arg| string_arg(arg)).collect();
                let strings = match strings {
                    Some(strings) if (1..=2).contains(&strings.len()) => strings,
                    _ => {
                        return fail(
                            self,
                            first_lo,
                            "env requires one or two string literal arguments".into(),
                        );
                    }
                };
                match self.env_value(&strings[0]) {
                    Some(Ok(value)) => {
                        let spelling = string_literal(&value);
                        self.install_value(&p, id, &spelling, TokenKind::Str)?;
                    }
                    Some(Err(())) => {
                        let message =
                            format!("environment variable \"{}\" is not Unicode", strings[0]);
                        return fail(self, original.lo, message.into());
                    }
                    None => {
                        let message = match strings.get(1) {
                            Some(custom) => custom.clone(),
                            None => {
                                format!("environment variable \"{}\" is not defined", strings[0])
                            }
                        };
                        return fail(self, original.lo, message.into());
                    }
                }
            }
            Builtin::OptionEnv => {
                let name = match list.as_slice() {
                    [arg] => string_arg(*arg),
                    _ => None,
                };
                let Some(name) = name else {
                    return fail(
                        self,
                        first_lo,
                        "builtin requires one string literal argument".into(),
                    );
                };
                if !matches!(p.pos, InvPos::Expr | InvPos::Stmts) {
                    let message = "option_env requires an expression context";
                    return fail(self, original.lo, message.into());
                }
                // The canonical `Option<&'static str>`, constructed
                // directly through the library root (whatever `Option`
                // names at the invocation) with its argument written, so
                // no expectation reaches the field (the reference's `g(&
                // option_env!("K"))` for `&Option<&str>` keeps the
                // `'static` value); a value that is not Unicode is an
                // error, as `env!`'s (rustc's `EnvNotUnicode`).
                let spelling = match self.env_value(&name) {
                    Some(Ok(value)) => format!(
                        "::core::option::Option::Some::<&'static str>{{0:{}}}",
                        string_literal(&value)
                    ),
                    Some(Err(())) => {
                        let message = format!("environment variable \"{name}\" is not Unicode");
                        return fail(self, original.lo, message.into());
                    }
                    None => "::core::option::Option::None::<&'static str>".to_owned(),
                };
                self.install_spelling(&p, id, &spelling, None)?;
            }
            Builtin::IncludeStr | Builtin::IncludeBytes => {
                let path = match list.as_slice() {
                    [arg] => string_arg(*arg),
                    _ => None,
                };
                let Some(path) = path else {
                    return fail(
                        self,
                        first_lo,
                        "builtin requires one string literal argument".into(),
                    );
                };
                let resolved = match self.resource_path(file, original.lo, &path) {
                    Ok(resolved) => resolved,
                    Err(message) => return fail(self, first_offset, message.into()),
                };
                // Repeated requests of one path share a provider read.
                if !self.resources.contains_key(&resolved) {
                    let read = self.provider.read_raw(std::path::Path::new(&resolved)).ok();
                    self.resources.insert(resolved.clone(), read);
                }
                let Some(bytes) = &self.resources[&resolved] else {
                    let message = format!("included resource \"{resolved}\" does not exist");
                    return fail(self, first_offset, message.into());
                };
                let spelling = if builtin == Builtin::IncludeStr {
                    match std::str::from_utf8(bytes) {
                        Ok(text) => string_literal(text),
                        Err(_) => {
                            return fail(self, first_offset, "included string is not UTF-8".into());
                        }
                    }
                } else {
                    byte_string_literal(bytes)
                };
                let kind = if builtin == Builtin::IncludeStr {
                    TokenKind::Str
                } else {
                    TokenKind::ByteStr
                };
                self.install_value(&p, id, &spelling, kind)?;
            }
            Builtin::Include => {
                let path = match list.as_slice() {
                    [arg] => string_arg(*arg),
                    _ => None,
                };
                let Some(path) = path else {
                    return fail(
                        self,
                        first_lo,
                        "builtin requires one string literal argument".into(),
                    );
                };
                let resolved = match self.resource_path(file, original.lo, &path) {
                    Ok(resolved) => resolved,
                    Err(message) => return fail(self, first_offset, message.into()),
                };
                let grammar = match p.pos {
                    InvPos::Items(ItemContext::Module) => Some(IncludeGrammar::Items),
                    InvPos::Expr => Some(IncludeGrammar::Expression),
                    InvPos::Stmts => Some(IncludeGrammar::Statements),
                    _ => None,
                };
                let edition = self.c.krate.edition_of(file);
                let template =
                    self.include_template(id, std::path::Path::new(&resolved), grammar, edition)?;
                self.install_include(&p, id, template, resolved)?;
            }
            _ => unreachable!("not an eager builtin"),
        }
        Ok(())
    }

    /// Environment variable `name`: the expanding guest's own value
    /// (PA34), else the source provider's, looked up once per name:
    /// `None` when undefined, `Err` when not Unicode.
    fn env_value(&mut self, name: &str) -> Option<Result<String, ()>> {
        if let Some((_, value)) = self.env_now.iter().find(|(key, _)| key == name) {
            self.provider.own_variable(name, value);
            return Some(Ok(value.clone()));
        }
        if let Some(value) = self.env_cache.get(name) {
            return value.clone();
        }
        let value = self.provider.env(name);
        self.env_cache.insert(name.to_owned(), value.clone());
        value
    }

    /// The cached source unit of an `include!` of `resolved` in grammar
    /// context `grammar`, read, parsed and configured on first use.
    /// Failures are reported in the unit the include would create.
    fn include_template(
        &mut self,
        id: u32,
        resolved: &std::path::Path,
        grammar: Option<IncludeGrammar>,
        edition: crate::edition::Edition,
    ) -> Result<u32, ExpandError> {
        let next = self.c.krate.files.len() as u32;
        let unit_error = |this: &mut Self, offset: u32, message: Cow<'static, str>| {
            let (k, state) = this.parts();
            let mut notes = Vec::new();
            state.frames(k, id + 1, &mut notes);
            ExpandError {
                file: next,
                offset,
                message,
                notes,
            }
        };
        let Some(grammar) = grammar else {
            return Err(unit_error(
                self,
                0,
                "include supports module items or an expression".into(),
            ));
        };
        let known = self.state().include_identity.get(resolved).cloned();
        if let Some(identity) = &known
            && let Some(&unit) = self.state().include_cache.get(&(identity.clone(), grammar))
        {
            return Ok(unit);
        }
        let provided = match self.provider.load(resolved) {
            Ok(provided) => provided,
            Err(_) => {
                let message = format!("included source \"{}\" does not exist", resolved.display());
                return Err(unit_error(self, 0, message.into()));
            }
        };
        let identity = provided.identity;
        let state = self.state();
        state
            .include_identity
            .insert(resolved.to_path_buf(), identity.clone());
        if let Some(&unit) = state.include_cache.get(&(identity.clone(), grammar)) {
            return Ok(unit);
        }
        let Ok(text) = crate::source::normalize(provided.bytes) else {
            return Err(unit_error(self, 0, "included source is not UTF-8".into()));
        };
        let skip_docs = state.config.skip_docs;
        let mut ast = match parse_included(&text, grammar, edition, skip_docs) {
            Ok(ast) => ast,
            Err(error) => {
                let error = SourceError::from(error);
                return Err(unit_error(self, error.offset, error.message.into()));
            }
        };
        let (k, state) = self.parts();
        crate::names::load::intern_parse_names(&mut k.names, &ast, &text);
        let configured = match config::configure(&mut ast, &text, &state.config) {
            Ok(configured) => configured,
            Err(error) => return Err(unit_error(self, error.offset, error.message.into())),
        };
        let (k, state) = self.parts();
        state.files.push(super::FileInfo {
            src_len: text.len() as u32,
            template: Some(grammar.name()),
            path: resolved.to_string_lossy().into_owned(),
            ..super::FileInfo::default()
        });
        k.files.push(crate::names::SourceFile {
            text,
            ast,
            configured,
        });
        state.invocations[id as usize].parser_calls += 1;
        state.include_cache.insert((identity, grammar), next);
        Ok(next)
    }

    /// The requested path a resource include names: relative paths start
    /// beside the requested path of the invocation's physical cause.
    /// Redundant interior `.` components are removed.
    fn resource_path(&self, file: u32, lo: u32, path: &str) -> Result<String, &'static str> {
        let state = self.c.pa8.as_deref().expect("expansion state");
        let target = std::path::Path::new(path);
        if target.is_absolute() {
            return Ok(super::normalize_requested(target));
        }
        let (cause_file, cause_lo) = state.cause_site(file, lo);
        let requested = super::requested_path(&state.files, cause_file, cause_lo);
        if requested == "<anon>" {
            return Err("relative include path from standard input");
        }
        let dir = std::path::Path::new(requested)
            .parent()
            .unwrap_or(std::path::Path::new(""));
        Ok(super::normalize_requested(&dir.join(target)))
    }
}

/// Appends one `concat!` argument's text.
fn concat_arg(
    ast: &crate::syntax::Ast,
    src: &str,
    arg: NodeId,
    out: &mut String,
) -> Result<(), (u32, &'static str)> {
    let node = ast.node(arg);
    let (lit, negative) = match node.kind {
        Kind::Literal(lit) => (lit, false),
        Kind::Unary {
            op: UnOp::Negate,
            operand,
        } => match ast.node(operand).kind {
            Kind::Literal(lit) => (lit, true),
            _ => return Err((node.span.lo, "concat requires literal arguments")),
        },
        _ => return Err((node.span.lo, "concat requires literal arguments")),
    };
    let value = ast.literal_value(src, lit);
    if negative && !matches!(value, Literal::Int(_) | Literal::Float(_)) {
        return Err((node.span.lo, "concat requires literal arguments"));
    }
    if negative {
        out.push('-');
    }
    match value {
        Literal::Str(text) => out.push_str(text),
        Literal::Char(c) => out.push(c),
        Literal::Bool(b) => out.push_str(if b { "true" } else { "false" }),
        Literal::Int(int) => out.push_str(&int.magnitude.to_string()),
        Literal::Float(float) => out.push_str(float.decimal),
        Literal::Byte(_) | Literal::ByteStr(_) | Literal::CStr(_) => {
            return Err((
                node.span.lo,
                "concat does not accept byte or C string literals",
            ));
        }
    }
    Ok(())
}
