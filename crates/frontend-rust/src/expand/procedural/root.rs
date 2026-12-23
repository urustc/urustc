//! The procedural-macro crate a rustc command line compiles (PA46), as
//! rustc's `proc_macro_harness` builds it: once the crate is expanded,
//! its root's marked functions are its entries, in the order collection
//! met them, and a generated module registers them with the bridge's
//! server ([`super`]). The crate then links into the host its dependents
//! start; its metadata holds the entries alone
//! ([`crate::metadata::host`]).

use super::interface::{self, Entry, EntryKind};
use crate::attr::{AttrInput, AttrKind};
use crate::expand::attrs::AttrMacro;
use crate::expand::derive::unwrapped_entry;
use crate::expand::harness::ENTRY;
use crate::expand::location::Lines;
use crate::expand::{ExpandError, MacroKind, MacroRec, Session};
use crate::names::collect::Ctx;
use crate::names::{NONE, NameError, PUBLIC};
use crate::session::Entrance;
use crate::syntax::{ItemKind, Kind, NodeId};

/// The bridge's server, a library of the unwinding set alone.
pub const SERVER: &str = "urustc_proc_macro_server";
/// The generated module.
const MODULE: &str = "__urustc_host";

const EXPORTS: &str = "`proc-macro` crate types currently cannot export any items other than functions tagged with `#[proc_macro]`, `#[proc_macro_derive]`, or `#[proc_macro_attribute]`";
const EXPORTS_RULES: &str =
    "cannot export macro_rules! macros from a `proc-macro` crate type currently";

/// The attribute that marks an entry of `kind`.
fn attribute(kind: EntryKind) -> &'static str {
    match kind {
        EntryKind::Bang => "proc_macro",
        EntryKind::Attribute => "proc_macro_attribute",
        EntryKind::Derive => "proc_macro_derive",
    }
}

/// Whether attribute `word` marks an entry.
pub(in crate::expand) fn marks(word: &str) -> bool {
    matches!(
        word,
        "proc_macro" | "proc_macro_attribute" | "proc_macro_derive"
    )
}

impl Session<'_> {
    /// The entries among the marked functions collection met, or the
    /// error of the first one that cannot be one.
    fn entries(
        &mut self,
        marked: Vec<(Ctx, NodeId)>,
        hosts: bool,
    ) -> Result<Vec<Entry>, NameError> {
        let (k, state) = self.parts();
        let root = k.modules[0].scope;
        let mut lines = Lines::default();
        let mut entries = Vec::new();
        for (ctx, outer) in marked {
            let error = |offset: u32, message: String| NameError::new(ctx.file, offset, message);
            let source = &k.files[ctx.file as usize];
            let (ast, src) = (&source.ast, source.text.as_str());
            let forest = ast.attr_forest();
            let node = unwrapped_entry(ast, outer);
            let item = match ast.node(node).kind {
                Kind::Item(id) => *ast.item(id),
                _ => continue,
            };
            let (ItemKind::Function(_), Some(name)) = (item.kind, item.name.get()) else {
                continue;
            };
            let effects = state.effective_attrs(ast, src, ctx.file, outer);
            let effects = effects.map_err(|e| error(e.offset, e.message.into()))?;
            let mut found: Option<(EntryKind, AttrInput)> = None;
            for effect in effects.iter() {
                let AttrKind::Normal(normal) = effect.attr.kind else {
                    continue;
                };
                let kinds = [EntryKind::Bang, EntryKind::Attribute, EntryKind::Derive];
                let is = |kind: &EntryKind| normal.path.is_word(forest, src, attribute(*kind));
                let Some(kind) = kinds.into_iter().find(is) else {
                    continue;
                };
                let word = attribute(kind);
                let at = effect.attr.span.lo;
                let refused = match found {
                    Some((before, _)) if before == kind => Some(format!(
                        "only one `#[{word}]` attribute is allowed on any given function"
                    )),
                    Some((before, _)) => Some(format!(
                        "`#[{word}]` and `#[{}]` attributes cannot both be applied to the same function",
                        attribute(before)
                    )),
                    None if !hosts => Some(format!(
                        "the `#[{word}]` attribute is only usable with crates of the `proc-macro` crate type"
                    )),
                    None => None,
                };
                if let Some(message) = refused {
                    return Err(error(at, message));
                }
                found = Some((kind, normal.input));
            }
            let Some((kind, input)) = found else {
                continue;
            };
            let refused = match (ctx.scope == root, item.vis.get()) {
                (false, _) => Some("must currently reside in the root of the crate"),
                (true, Some(None)) => None,
                _ => Some("must be `pub`"),
            };
            let lo = ast.node(node).span.lo;
            if let Some(why) = refused {
                let word = attribute(kind);
                let message = format!("functions tagged with `#[{word}]` {why}");
                return Err(error(lo, message));
            }
            let function = src[name.range()].to_owned();
            let (name, helpers) = match (kind, input) {
                (EntryKind::Derive, AttrInput::Group(group)) => {
                    interface::derive_names(forest, src, group)
                }
                _ => (function.clone(), Vec::new()),
            };
            let (unit, offset) = state.physical(ctx.file, lo);
            let (line, column) = state.position(k, unit, offset, &mut lines);
            entries.push(Entry {
                kind,
                name: name.trim_start_matches("r#").to_owned(),
                function,
                helpers,
                location: format!("{}:{line}:{column}", state.files[unit as usize].path),
            });
        }
        Ok(entries)
    }

    /// Refuses what the root exports besides `entries`, as rustc does.
    fn exports(&self, entries: &[Entry]) -> Result<(), NameError> {
        let k = &self.c.krate;
        let scope = k.modules[0].scope;
        let own = k.defs.iter().filter(|d| d.scope == scope && d.file != NONE);
        for d in own.filter(|d| d.access == PUBLIC) {
            let source = &k.files[d.file as usize];
            let node = source.ast.node(NodeId::from_index(d.node));
            let Kind::Item(id) = node.kind else {
                continue;
            };
            let item = source.ast.item(id);
            let name = item.name.get().map(|name| &source.text[name.range()]);
            let message = match item.kind {
                ItemKind::MacroRules(_) => EXPORTS_RULES,
                _ if item.vis.get() != Some(None) => continue,
                ItemKind::Function(_)
                    if name.is_some_and(|name| entries.iter().any(|e| e.function == name)) =>
                {
                    continue;
                }
                _ => EXPORTS,
            };
            return Err(NameError::new(d.file, node.span.lo, message));
        }
        Ok(())
    }

    /// The builtin that writes the host's module, allowed the bridge.
    pub(in crate::expand) fn host_macro(&mut self) -> u32 {
        let (k, state) = self.parts();
        let mac = state.macros.len() as u32;
        state.macros.push(MacroRec {
            name: k.names.intern("proc_macro"),
            module: 0,
            context: 0,
            introduction: 0,
            kind: MacroKind::Attr(AttrMacro::Test),
        });
        state.note_features(mac, Box::new(["proc_macro_internals".into()]));
        mac
    }

    /// Checks the crate's marked functions once it is expanded, and
    /// returns the text of the host's module and entry when the crate
    /// becomes one.
    pub(in crate::expand) fn host(&mut self) -> Result<Option<String>, ExpandError> {
        let state = self.state();
        let Some(session) = state.config.session.clone() else {
            return Ok(None);
        };
        let marked = std::mem::take(&mut state.marked);
        if session.entrance == Entrance::Tests {
            return Ok(None);
        }
        let hosts = session.entrance == Entrance::Macros;
        let entries = (self.entries(marked, hosts)).map_err(|error| self.name_error(error))?;
        if !hosts {
            return Ok(None);
        }
        (self.exports(&entries)).map_err(|error| self.name_error(error))?;
        let text = text(&entries, &session.identity);
        self.state().entries = entries;
        Ok(Some(text))
    }
}

/// The generated module and the program's entry: the table rustc's
/// harness states, served to the compilations that start the host. The
/// crate may be `no_std` and may name items as the module's crates.
fn text(entries: &[Entry], identity: &str) -> String {
    let client = "self::proc_macro::bridge::client::Client";
    let table: Vec<String> = (entries.iter())
        .map(|entry| {
            let expand = match entry.kind {
                EntryKind::Attribute => "expand2",
                EntryKind::Bang | EntryKind::Derive => "expand1",
            };
            format!("{client}::{expand}(crate::{})", entry.function)
        })
        .collect();
    format!(
        "mod {MODULE} {{ pub(crate) extern crate std; extern crate proc_macro; extern crate {SERVER}; \
         static TABLE: [{client}; {}] = [{}]; \
         pub(crate) fn serve() -> self::std::process::ExitCode {{ self::{SERVER}::serve(&TABLE, {identity:?}) }} }} \
         fn {ENTRY}() -> crate::{MODULE}::std::process::ExitCode {{ crate::{MODULE}::serve() }}",
        table.len(),
        table.join(", ")
    )
}
