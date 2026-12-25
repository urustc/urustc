//! The edition of a token (rustc's `Span::edition`): its syntax context's,
//! which is that of the crate whose macro wrote it.
//!
//! - A token a `macro_rules!` rule wrote has the edition of the crate its
//!   definition's token is from, an installed library's included.
//! - One a builtin macro wrote (a derive's `::core::clone::Clone`) has the
//!   library's.
//! - One a procedural macro spelled with its own sites' spans has its
//!   crate's ([`FileInfo::made`]).
//! - Any other is source text of the crate it stands in: an invocation's
//!   input, or an `include!`d file, whose cached text several crates share.

use super::{FileInfo, INHERIT, MacroKind, Session, State, find_origin};
use crate::attr::{AttrInput, AttrKind};
use crate::edition::Edition;
use crate::lexer::{Punct, keyword};
use crate::lints::Level;
use crate::names::{Crate, NONE};
use crate::syntax::NodeId;
use crate::tree::{Delim, ident_name};

/// Where a token's edition comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The crate of this unit, a `macro_rules!` definition's or the
    /// token's own.
    Unit(u32),
    /// A builtin or procedural macro.
    Macro(Edition),
}

impl State {
    /// Where the edition of position `offset` of unit `file` comes from.
    pub fn edition_source(&self, unit: u32, offset: u32) -> Source {
        let (mut file, mut at) = (unit, offset);
        loop {
            let info = &self.files[file as usize];
            if at < info.src_len {
                return Source::Unit(unit);
            }
            if let Some(edition) = info.made_edition(at) {
                return Source::Macro(edition);
            }
            let Some(origin) = find_origin(info, at) else {
                return Source::Unit(unit);
            };
            if origin.context != INHERIT {
                return self.context_edition(unit, origin.context);
            }
            let within = (at - origin.lo).min(origin.src_hi - origin.src_lo);
            (file, at) = (origin.file, origin.src_lo + within);
        }
    }

    /// Where the edition of a token of unit `file` with hygiene context
    /// `context` comes from.
    fn context_edition(&self, mut file: u32, mut context: u32) -> Source {
        while context != 0 && context != INHERIT {
            let mac = &self.macros[self.invocations[context as usize - 1].mac as usize];
            match mac.kind {
                // A library's builtin has rules without a unit.
                MacroKind::Rules { file: NONE, .. }
                | MacroKind::Builtin(_)
                | MacroKind::Attr(_) => return Source::Macro(Edition::LIBRARY),
                MacroKind::Rules { file: def_file, .. } => {
                    (file, context) = (def_file, mac.context);
                }
                MacroKind::Procedural { .. } => break,
            }
        }
        Source::Unit(file)
    }

    /// The edition of position `offset` of unit `file`.
    pub fn edition_at(&self, k: &Crate, file: u32, offset: u32) -> Edition {
        match self.edition_source(file, offset) {
            Source::Unit(unit) => match self.imported_unit(unit) {
                Some(krate) => k.imported.artifact(krate).edition,
                None => k.edition_of(unit),
            },
            Source::Macro(edition) => edition,
        }
    }

    /// Whether a macro of another crate than the unit's own, a builtin or
    /// procedural one included, wrote the syntax at `offset` of unit
    /// `file` (rustc's `in_external_macro`).
    pub fn in_foreign_macro(&self, k: &Crate, (file, offset): (u32, u32)) -> bool {
        match self.edition_source(file, offset) {
            Source::Macro(_) => true,
            Source::Unit(unit) => {
                self.imported_unit(unit).is_some()
                    || k.crate_of_file(unit) != k.crate_of_file(file)
                    || self.in_procedural_context(file, offset)
            }
        }
    }

    /// Whether the syntax at `offset` of unit `file` resolves as a
    /// procedural macro's own does.
    fn in_procedural_context(&self, file: u32, offset: u32) -> bool {
        let context = super::syntax_context(&self.files, file, offset);
        let inv = (context.checked_sub(1)).and_then(|at| self.invocations.get(at as usize));
        inv.is_some_and(|inv| {
            let mac = &self.macros[inv.mac as usize];
            matches!(mac.kind, MacroKind::Procedural { .. })
        })
    }

    /// Whether a single trailing `;` in an expression-position macro expansion
    /// (rustc's deny-by-default `semicolon_in_expressions_from_macros` lint,
    /// issue #79813) is permitted at `(file, semi_lo)` under lint chain
    /// `link`: allowed when the semicolon was written by an external macro, or
    /// when the lint's effective level under `--cap-lints`, CLI flags and
    /// enclosing lint attributes is below `deny`.
    pub(super) fn allows_trailing_semi(
        &self,
        k: &Crate,
        file: u32,
        semi_lo: u32,
        link: u32,
    ) -> bool {
        if self.in_foreign_macro(k, (file, semi_lo)) {
            return true;
        }
        let krate = k.crate_of_file(file);
        let cap = match &self.config.session {
            Some(session) if session.krate == krate => session.lints.cap,
            _ if self.config.cap_lints => Level::Allow,
            _ => Level::Forbid,
        };
        if cap < Level::Deny {
            return true;
        }
        let mut level = Level::Deny;
        let mut warnings = Level::Warn;
        let mut group_forbid = false;
        let mut forced = false;
        let mut apply = |next: Level, is_forced: bool, name: &str| {
            let group = match name {
                "semicolon_in_expressions_from_macros" => false,
                "future_incompatible" => true,
                "warnings" => {
                    warnings = next;
                    return;
                }
                _ => return,
            };
            let forbidden = level == Level::Forbid && cap == Level::Forbid && !group_forbid;
            if forbidden && next != Level::Forbid {
                return;
            }
            level = next;
            group_forbid = group && next == Level::Forbid;
            if is_forced {
                forced = true;
            }
        };
        if let Some(session) = &self.config.session
            && session.krate == krate
        {
            for &(spec_level, spec_forced, ref raw_name) in &session.lints.specs {
                let name = raw_name.replace('-', "_");
                apply(spec_level, spec_forced, &name);
            }
        }
        for at in self.lint_links(link).iter().rev() {
            let source = &k.files[at.file as usize];
            let Ok(effects) = self.effective_attrs(&source.ast, &source.text, at.file, at.node)
            else {
                continue;
            };
            let forest = source.ast.attr_forest();
            for effect in effects.iter() {
                let AttrKind::Normal(item) = effect.attr.kind else {
                    continue;
                };
                let Some(attr_name) = item.path.word(forest, &source.text) else {
                    continue;
                };
                let Some(attr_level) = Level::from_attr(attr_name) else {
                    continue;
                };
                let AttrInput::Group(group) = item.input else {
                    continue;
                };
                if forest.node(group).group() != Some(Delim::Paren) {
                    continue;
                }
                let range = forest.children(group);
                let mut cur = range.start;
                while cur < range.end {
                    let start = cur;
                    while cur < range.end && !forest.node(cur).is_punct(Punct::Comma) {
                        cur = forest.node(cur).after;
                    }
                    if cur == start + 1
                        && let Some((lint_name, _)) = ident_name(&source.text, forest.node(start))
                    {
                        apply(attr_level, false, lint_name);
                    }
                    if cur < range.end {
                        cur = forest.node(cur).after;
                    }
                }
            }
        }
        let capped = level.min(cap);
        let effective = match capped {
            Level::Warn if forced => Level::Warn,
            Level::Warn => warnings.min(cap),
            other => other,
        };
        effective < Level::Deny
    }
}

impl Session<'_> {
    /// Name `name`, written at `offset` of unit `file`, as a path in a
    /// string shows it: one that is a keyword in the edition there with its
    /// `r#` (rustc's `Ident::guess_print_mode`).
    pub(super) fn shown_name(&self, name: &str, (file, offset): (u32, u32)) -> String {
        let name = name.strip_prefix("r#").unwrap_or(name);
        let state = self.c.pa8.as_deref().expect("expansion state");
        let raw = keyword(name.as_bytes()).is_some_and(|kw| {
            kw.can_be_raw() && kw.reserved_in(state.edition_at(&self.c.krate, file, offset))
        });
        format!("{}{name}", if raw { "r#" } else { "" })
    }

    /// The root of module `module`'s crate, and the names from there to the
    /// module, outermost first ([`Self::shown_name`]).
    pub(super) fn module_names(&self, module: u32) -> (u32, Vec<String>) {
        let k = &self.c.krate;
        let mut names = Vec::new();
        let mut at = module;
        loop {
            let m = &k.modules[at as usize];
            if m.parent == NONE {
                break;
            }
            let d = &k.defs[m.def as usize];
            let ast = &k.files[d.file as usize].ast;
            let place = ast.node(NodeId::from_index(d.node)).span.lo;
            names.push(self.shown_name(k.name(m.name), (d.file, place)));
            at = m.parent;
        }
        names.reverse();
        (at, names)
    }
}

impl FileInfo {
    /// The edition of the procedural macro that made the image token at
    /// `offset`, if one did.
    fn made_edition(&self, offset: u32) -> Option<Edition> {
        let at = self.made.partition_point(|e| e.0.end <= offset);
        let (range, edition) = self.made.get(at)?;
        range.contains(&offset).then_some(*edition)
    }

    /// Notes that a procedural macro of `edition` made the image tokens
    /// `tokens`, spelled last.
    pub(super) fn note_made(&mut self, tokens: Vec<(u32, u32)>, edition: Edition) {
        for (lo, hi) in tokens {
            self.note_made_range(lo, hi, edition);
        }
    }

    /// Notes that the image range `lo..hi`, spelled last, has `edition`.
    pub(super) fn note_made_range(&mut self, lo: u32, hi: u32, edition: Edition) {
        if lo >= hi {
            return;
        }
        match self.made.last_mut() {
            // Merge touching or single-space-separated ranges of the same edition.
            Some((range, e)) if (lo == range.end || lo == range.end + 1) && *e == edition => {
                range.end = hi;
            }
            _ => self.made.push((lo..hi, edition)),
        }
    }
}
