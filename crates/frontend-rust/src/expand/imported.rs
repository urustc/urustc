//! Imported macros and macro deprecation.
//!
//! An imported crate's exported `macro_rules!` definitions
//! ([`crate::metadata::macros`]) are the definitions of their imported
//! macro definitions: a path through the crate (`base::m!`), an import or
//! `#[macro_use]` finds them, and they expand as local definitions do. A
//! macro is compiled in a unit of its own when it first expands (the
//! reference's `file N`, `eager-arguments/reject`). A `$crate` it
//! transcribes names its crate's root.
//!
//! A deprecated macro's use is reported while expansion resolves the
//! invocation (rustc's `check_stability_and_deprecation`), at the
//! invocation's path with its expansion ancestry, at the level the lint
//! chain gives: the lint attributes of the crate root, the module files
//! and every attributed item, statement or expression the collector
//! passed to reach the invocation ([`LintLink`]). An import of the macro
//! is not reported.

use super::{Allowance, ExpandError, MacroKind, MacroRec, Pending, Session, State, physical};
use crate::attr::{AttrInput, AttrKind};
use crate::lexer::{Span, TokenKind};
use crate::lints::{Level, Lint};
use crate::names::intern::NameId;
use crate::names::{Crate, NONE, Ns};
use crate::syntax::NodeId;
use crate::tree::NodeKind;

/// The macros a `#[macro_use]` item takes (rustc's `MacroUseArgs`).
pub(crate) enum MacroUse {
    /// The item has no such attribute.
    None,
    /// A word attribute: every macro of the crate.
    All,
    /// Only the macros its lists name, at these names.
    Named(Vec<Span>),
}

/// The crate the `$crate` of a derived impl names.
#[derive(Clone, Copy, Debug)]
pub enum Dollar {
    /// The one its item's `$crate` at this offset of the unit names.
    Copied(u32),
    /// A graph crate: the derive macro's.
    Crate(u32),
}

/// One link of the lint chain: an attributed node whose lint attributes
/// apply to the syntax collected under it, and the enclosing link.
#[derive(Clone, Copy, Debug)]
pub struct LintLink {
    pub parent: u32,
    pub file: u32,
    pub node: NodeId,
}

impl State {
    /// A link under `parent` for the attributed node `node` of `file`.
    pub(crate) fn lint_link(&mut self, parent: u32, file: u32, node: NodeId) -> u32 {
        self.lint_chain.push(LintLink { parent, file, node });
        self.lint_chain.len() as u32 - 1
    }

    /// The lint chain link of attributed node `node` of unit `file`, or
    /// [`NONE`] (a rare query: one scan of the chain).
    pub fn link_of(&self, file: u32, node: NodeId) -> u32 {
        (self.lint_chain.iter())
            .rposition(|link| link.file == file && link.node == node)
            .map_or(NONE, |at| at as u32)
    }

    /// The innermost lint chain link around `offset` of unit `file`, or
    /// [`NONE`] (as rare a query).
    pub fn link_around(&self, k: &crate::names::Crate, file: u32, offset: u32) -> u32 {
        let ast = &k.files[file as usize].ast;
        let around = |link: &LintLink| {
            link.file == file && {
                let span = ast.node(link.node).span;
                (span.lo..span.hi).contains(&offset)
            }
        };
        (self.lint_chain.iter().rposition(around)).map_or(NONE, |at| at as u32)
    }

    /// The levels the root attributes of graph crate `krate` start from: a
    /// command line's for its own crate, and for [`None`], the crate being
    /// compiled.
    pub fn outer_levels(&self, k: &Crate, krate: Option<u32>) -> crate::lints::Levels {
        let edition = match krate {
            Some(krate) => {
                let root_file = k.modules[k.root_of_crate(krate) as usize].file;
                k.edition_of(root_file)
            }
            None => self.config.edition,
        };
        match &self.config.session {
            Some(session) if krate.is_none_or(|krate| krate == session.krate) => {
                session.lints.base(edition)
            }
            _ => crate::lints::Levels::capped(self.config.cap_lints, edition),
        }
    }

    /// The lint chain in collection order: a link's parent precedes it.
    pub fn lint_chain(&self) -> &[LintLink] {
        &self.lint_chain
    }

    /// The links from `link` up to the root, innermost first.
    pub fn lint_links(&self, mut link: u32) -> Vec<LintLink> {
        let mut out = Vec::new();
        while link != NONE {
            let at = self.lint_chain[link as usize];
            out.push(at);
            link = at.parent;
        }
        out
    }

    /// What the `#[macro_use]` attributes of the `extern crate` item
    /// `outer` take from its crate.
    pub(crate) fn macro_use_of(&mut self, k: &Crate, file: u32, outer: NodeId) -> MacroUse {
        let source = &k.files[file as usize];
        let (ast, text) = (&source.ast, &source.text);
        let Ok(attrs) = self.effective_attrs(ast, text, file, outer) else {
            return MacroUse::None;
        };
        let forest = ast.attr_forest();
        let mut taken = MacroUse::None;
        for effect in attrs.iter() {
            let AttrKind::Normal(item) = effect.attr.kind else {
                continue;
            };
            if !item.path.is_word(forest, text, "macro_use") {
                continue;
            }
            match item.input {
                AttrInput::Word => return MacroUse::All,
                AttrInput::Group(group) => {
                    let names = (forest.children(group))
                        .map(|id| forest.node(id))
                        .filter(|node| {
                            matches!(
                                node.kind,
                                NodeKind::Token(TokenKind::Ident | TokenKind::RawIdent)
                            )
                        })
                        .map(|node| node.span);
                    match &mut taken {
                        MacroUse::Named(spans) => spans.extend(names),
                        _ => taken = MacroUse::Named(names.collect()),
                    }
                }
                _ => {}
            }
        }
        taken
    }

    /// `#[macro_use] extern crate` of the crate whose root's members are in
    /// `scope`: the macros it binds, re-exports too, join the macro-use
    /// prelude, or only the `named` ones, a later crate's replacing an
    /// earlier's of the same name (rustc's `process_macro_use_imports`).
    pub(crate) fn macro_use_crate(&mut self, k: &Crate, scope: u32, named: Option<&[NameId]>) {
        let bindings = match named {
            Some(names) => (names.iter())
                .filter_map(|&name| k.binding(scope, Ns::Macro, name).copied())
                .collect(),
            None => k.bindings_of(scope),
        };
        for b in bindings {
            if b.ns == Ns::Macro
                && let Some(&mac) = self.rec_of_def.get(&b.def)
            {
                self.macro_use_prelude.insert(b.name, mac);
            }
        }
    }

    /// `#[macro_use] extern crate` of whole-graph crate `krate`: its
    /// exported macros, or the `named` ones, join the macro-use prelude.
    pub(crate) fn macro_use_graph(&mut self, krate: u32, named: Option<&[NameId]>) {
        for &(c, name, mac) in &self.exported {
            if c == krate && named.is_none_or(|names| names.contains(&name)) {
                self.macro_use_prelude.insert(name, mac);
            }
        }
    }

    /// The library scope of the crate whose `local_inner_macros` macro
    /// spelled the macro path at `offset` of unit `file`: an imported
    /// macro's unit, else the source macro whose expansion wrote the path
    /// (rustc's `outer_expn_data().local_inner_macros`: serde_core's
    /// `forward_to_deserialize_any!` in serde_json), whose crate root is
    /// `$crate`.
    pub(super) fn local_inner_scope(
        &self,
        k: &crate::names::Crate,
        file: u32,
        offset: u32,
    ) -> Option<u32> {
        let unit = physical(&self.files, file, offset).0;
        if let Some(&(c, mac)) = self.imported_units.get(&unit) {
            let MacroKind::Rules {
                local_inner: true, ..
            } = self.macros[mac as usize].kind
            else {
                return None;
            };
            return Some(k.defs[k.imported.roots[c as usize] as usize].members);
        }
        let context = super::syntax_context(&self.files, file, offset);
        if context == 0 || context == super::INHERIT {
            return None;
        }
        let mac = self.invocations[context as usize - 1].mac;
        let MacroKind::Rules {
            local_inner: true, ..
        } = self.macros[mac as usize].kind
        else {
            return None;
        };
        let root = k.crate_root(self.macros[mac as usize].module);
        Some(k.modules[root as usize].scope)
    }

    /// The graph crate whose imported macro unit `file` is.
    pub fn imported_unit(&self, file: u32) -> Option<u32> {
        self.imported_units.get(&file).map(|&(c, _)| c)
    }

    /// The root module of the whole-graph crate whose source spelled the
    /// `$crate` at `offset` of unit `file`: the crate of the macro that
    /// transcribed it.
    pub fn dollar_module(&self, k: &crate::names::Crate, file: u32, offset: u32) -> u32 {
        let offset = match self.dollar_sites.get(&(file, offset)) {
            Some(&Dollar::Copied(offset)) => offset,
            _ => offset,
        };
        let unit = physical(&self.files, file, offset).0;
        k.root_of_crate(k.crate_of_file(unit))
    }

    /// The graph crate of the imported macro that transcribed the
    /// `$crate` at `offset` of unit `file`: the unit its spelling comes
    /// from.
    pub fn dollar_crate(&self, file: u32, offset: u32) -> Option<u32> {
        let offset = match self.dollar_sites.get(&(file, offset)) {
            Some(&Dollar::Crate(c)) => return Some(c),
            Some(&Dollar::Copied(offset)) => offset,
            None => offset,
        };
        if self.imported_units.is_empty() {
            return None;
        }
        self.imported_unit(physical(&self.files, file, offset).0)
    }
}

impl State {
    /// The metadata declaration of local exported macro `def`: its rules
    /// spelled from its definition's tokens, its export flags and its
    /// deprecation in effect.
    pub fn exported_macro(
        &self,
        k: &crate::names::Crate,
        def: u32,
    ) -> Result<crate::metadata::macros::MacroDecl, &'static str> {
        const LOCAL: &str = "exported macros without local definitions in crate metadata";
        let &mac = self.rec_of_def.get(&def).ok_or(LOCAL)?;
        let MacroKind::Rules {
            file,
            node,
            local_inner,
            allow,
            ..
        } = self.macros[mac as usize].kind
        else {
            return Err(LOCAL);
        };
        if node == NONE {
            return Err(LOCAL);
        }
        let source = &k.files[file as usize];
        let crate::syntax::Kind::Item(id) = source.ast.node(NodeId::from_index(node)).kind else {
            return Err(LOCAL);
        };
        // Written source travels as it is, so a client's errors name its
        // offsets; an expansion's is spelled from its tokens.
        let written = self.files[file as usize].src_len;
        let text = |c: crate::syntax::CaptureId| {
            let capture = source.ast.capture(c);
            match capture.span.hi <= written {
                true => Ok(source.text[capture.span.range()].to_owned()),
                false => crate::metadata::macros::spell(&capture.forest, &source.text),
            }
        };
        let body = match source.ast.item(id).kind {
            crate::syntax::ItemKind::MacroRules(capture) => text(capture)?,
            // A `macro` item travels as the equivalent rules:
            // `{(MATCHER)=>{BODY}}`, or its rules with their separating
            // commas as semicolons.
            crate::syntax::ItemKind::MacroDef {
                params: Some(params),
                body,
            } => format!("{{{}=>{}}}", text(params)?, text(body)?),
            crate::syntax::ItemKind::MacroDef { params: None, body } => {
                let capture = source.ast.capture(body);
                let written = capture.span.hi <= written;
                crate::metadata::macros::spell_rules(&capture.forest, &source.text, written)?
            }
            _ => return Err(LOCAL),
        };
        Ok(crate::metadata::macros::MacroDecl {
            name: k.name(k.defs[def as usize].name).to_owned(),
            body,
            local_inner,
            allow: allow.0,
            deprecated: self
                .deprecated
                .get(&mac)
                .map(|dep| dep.note.as_deref().map(str::to_owned)),
            builtin: self
                .declared
                .get(&mac)
                .map_or(String::new(), |(_, name)| name.to_string()),
            features: self
                .features_of(mac)
                .iter()
                .map(|f| f.to_string())
                .collect(),
            entry: None,
        })
    }
}

impl Session<'_> {
    /// Records each imported crate's exported macros as the definitions of
    /// their imported macro definitions, uncompiled
    /// ([`Self::compile_imported`]).
    pub(super) fn import_macros(&mut self) {
        let Session { c, procedural, .. } = self;
        let k = &c.krate;
        let state = c.pa8.as_deref_mut().expect("expansion state");
        let crate::names::Crate { imported, defs, .. } = k;
        for (c, artifact) in imported.graph.crates.iter().enumerate() {
            let start = imported.macro_starts[c];
            let krate = match artifact.hosts_macros() {
                true => state.import_host(procedural, artifact),
                false => NONE,
            };
            for (i, m) in artifact.macros.iter().enumerate() {
                let def = start + i as u32;
                let mac = state.macros.len() as u32;
                let kind = match &m.entry {
                    Some(entry) => MacroKind::Procedural {
                        krate,
                        entry: i as u32,
                        kind: entry.kind,
                    },
                    None => MacroKind::Rules {
                        pa7: NONE,
                        file: NONE,
                        node: NONE,
                        rules: 0,
                        local_inner: m.local_inner,
                        allow: Allowance(m.allow),
                        def,
                    },
                };
                state.macros.push(MacroRec {
                    name: defs[def as usize].name,
                    module: 0,
                    context: 0,
                    introduction: 0,
                    kind,
                });
                state.rec_of_def.insert(def, mac);
                if let Some(note) = &m.deprecated {
                    state.deprecated.insert(
                        mac,
                        super::DeprecatedMacro {
                            note: note.as_deref().map(Into::into),
                            late: false,
                        },
                    );
                }
                if !m.builtin.is_empty() {
                    state.declared.insert(
                        mac,
                        (
                            super::declared::Declared::of(&m.builtin),
                            m.builtin.as_str().into(),
                        ),
                    );
                }
                if !m.features.is_empty() {
                    let features = m.features.iter().map(|f| f.as_str().into());
                    state.note_features(mac, features.collect());
                }
            }
        }
    }

    /// Compiles imported macro `mac` in a new unit of its rules' text,
    /// unless it is compiled already.
    pub(super) fn compile_imported(&mut self, mac: u32) -> Result<(), ExpandError> {
        let (k, state) = self.parts();
        let MacroRec { name, kind, .. } = state.macros[mac as usize];
        let MacroKind::Rules {
            pa7: NONE, def: at, ..
        } = kind
        else {
            return Ok(());
        };
        let (c, body) = k.imported.macro_body(at);
        let mut text = body.to_owned();
        let edition = k.imported.artifact(c).edition;
        let unit = k.files.len() as u32;
        let error = |offset: u32, message: &'static str| ExpandError {
            file: unit,
            offset,
            message: message.into(),
            notes: Vec::new(),
        };
        let forest =
            crate::tree::Forest::build(&text).map_err(|e| error(e.offset, e.kind.message()))?;
        let span = crate::lexer::Span {
            lo: 0,
            hi: text.len() as u32,
        };
        let capture = crate::syntax::Capture { span, forest };
        let compiled = state
            .engine
            .with_text(&mut text, |engine| {
                engine.compile(&mut k.names, span, name, &capture, edition)
            })
            .map_err(|e| error(e.offset, e.message))?;
        let (first, last) = state.engine.macros.defs[compiled as usize].rules;
        if let MacroKind::Rules {
            pa7, file, rules, ..
        } = &mut state.macros[mac as usize].kind
        {
            (*pa7, *file, *rules) = (compiled, unit, last - first);
        }
        state.imported_units.insert(unit, (c, mac));
        state.files.push(super::FileInfo {
            src_len: text.len() as u32,
            ..Default::default()
        });
        k.files.push(crate::names::SourceFile {
            text,
            ast: crate::syntax::parse_crate("").expect("an empty crate parses"),
            configured: Default::default(),
        });
        Ok(())
    }

    /// Reports invocation `p` of a deprecated macro `mac` at its lint
    /// chain's level: a warning, or the error at `deny`.
    pub(super) fn check_deprecated(&mut self, p: &Pending, mac: u32) -> Result<(), ExpandError> {
        let (k, state) = self.parts();
        let Some(dep) = state.deprecated.get(&mac) else {
            return Ok(());
        };
        // Only other crates see a note that a macro call gives.
        if dep.late {
            return Ok(());
        }
        let message = crate::sysroot::deprecation::macro_message(dep.note.as_deref());
        let lo = k.files[p.ctx.file as usize].ast.node(p.node).span.lo;
        let site = (p.ctx.file, lo, p.parent);
        if !state.expansion_lint(
            k,
            p.ctx.lint,
            Lint::Deprecated,
            site,
            message.clone().into(),
        ) {
            return Ok(());
        }
        Err(state.error_at(k, (p.ctx.file, lo), p.parent, message.into()))
    }
}

impl State {
    /// Holds `message` of `lint` at unit offset `lo` of `file` under lint
    /// chain `link` until the crate resolves: rustc buffers the early
    /// lints, and the reference reports `duplicate_macro_attributes` after
    /// the unresolved names and the forbidden weakenings.
    pub(crate) fn hold_lint(
        &mut self,
        link: u32,
        lint: Lint,
        (file, lo): (u32, u32),
        message: std::borrow::Cow<'static, str>,
    ) {
        self.held_lints.push(super::ExpectedLint {
            lint,
            link,
            file,
            offset: lo,
            message,
        });
    }

    /// The lint checks of the resolved crate: the first forbidden lint a
    /// lint attribute weakens is the error
    /// ([`crate::lints::lintattrs::forbidden`]); then each held lint at
    /// its lint chain's level, the first denied one the error.
    pub(crate) fn finish_lints(&mut self, k: &crate::names::Crate) -> Result<(), ExpandError> {
        let forbidden = crate::lints::lintattrs::forbidden(k, self);
        let first = forbidden
            .into_iter()
            .min_by_key(|(link, _)| self.expanded_path(k, *link));
        if let Some((_, error)) = first {
            // The reference reports the weakening where the unit spells it.
            return Err(ExpandError {
                file: error.file,
                offset: error.offset,
                message: error.message,
                notes: Vec::new(),
            });
        }
        for held in std::mem::take(&mut self.held_lints) {
            let context = super::cause_context(&self.files, held.file, held.offset);
            let site = (held.file, held.offset, context);
            if self.expansion_lint(k, held.link, held.lint, site, held.message.clone()) {
                return Err(self.located(k, held.file, held.offset, held.message));
            }
        }
        Ok(())
    }

    /// The position of lint chain `link` in the expanded crate: the
    /// physical sites that caused its links from the root down, with
    /// macro output in place of its invocation, then the link itself.
    fn expanded_path(&self, k: &crate::names::Crate, mut link: u32) -> Vec<(u32, u32, u32)> {
        let mut path = Vec::new();
        while link != NONE {
            let at = self.lint_chain[link as usize];
            let lo = k.files[at.file as usize].ast.node(at.node).span.lo;
            let (file, offset) = self.cause_site(at.file, lo);
            let (file, offset) = self.physical(file, offset);
            path.push((file, offset, link));
            link = at.parent;
        }
        path.reverse();
        path
    }

    /// `message` at unit offset `lo` of `file`, located with the
    /// expansion ancestry of its syntax.
    fn located(
        &self,
        k: &crate::names::Crate,
        file: u32,
        lo: u32,
        message: std::borrow::Cow<'static, str>,
    ) -> ExpandError {
        let context = super::cause_context(&self.files, file, lo);
        self.error_at(k, (file, lo), context, message)
    }

    /// Reports `message` of `lint` at unit offset `lo` of `file`, spelled
    /// in expansion context `context`, at the level of lint chain `link`
    /// while expanding: a warning now; an expected lint waits for the
    /// linter to fulfill its expectation ([`State::expected_lints`]).
    /// Returns whether the lint is an error here, which the caller
    /// raises.
    pub(crate) fn expansion_lint(
        &mut self,
        k: &crate::names::Crate,
        link: u32,
        lint: Lint,
        (file, lo, context): (u32, u32, u32),
        message: std::borrow::Cow<'static, str>,
    ) -> bool {
        let levels = self.outer_levels(k, Some(k.crate_of_file(file)));
        match crate::lints::chain_level(k, self, link, lint, levels) {
            Level::Allow => false,
            Level::Expect => {
                self.expected_lints.push(super::ExpectedLint {
                    lint,
                    link,
                    file,
                    offset: lo,
                    message,
                });
                false
            }
            Level::Warn => {
                let (file, offset) = self.physical(file, lo);
                let at = (file, offset);
                crate::diagnostics::locate(&self.files, at, Some(at));
                crate::diagnostics::warning_in(lint.name(), file, offset, &message);
                let mut notes = Vec::new();
                self.frames(k, context, &mut notes);
                for line in &notes {
                    crate::diagnostics::note(line);
                }
                false
            }
            Level::Deny | Level::Forbid => true,
        }
    }
}
