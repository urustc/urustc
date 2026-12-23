//! Type-alias `impl Trait` (`type_alias_impl_trait`; std's
//! `backtrace::helper::LazyResolve` and `sys::paths::unix::SplitPaths`).
//!
//! An `impl Bounds` node in a type alias's target is an opaque
//! declaration ([`super::opaque::Opaque`]) over the alias's lifetimes. Its
//! defining function is the one whose `#[define_opaque(Alias)]` names the
//! alias (rustc 1.98's rule: only such a function constrains it). That
//! function owns the declaration as it owns its result's opaque types, so
//! its body checks against the hidden type and every other use sees the
//! bounds. Alias uses substitute the alias's lifetimes into the
//! application, as for any alias target.
//!
//! The profile keeps the declaration's application free of type
//! parameters: the alias and its defining function have none.

use super::Cx;
use crate::attr::{AttrInput, AttrKind};
use crate::lexer::Punct;
use crate::names::{DefKind, FxMap, NONE, Ns, ScopeKind, node_key};
use crate::tree::ident_name;

/// The defining function of each alias a `#[define_opaque(..)]` names,
/// found once on the first type-alias `impl Trait`.
#[derive(Default)]
pub struct Taits {
    built: bool,
    owner: FxMap<u32, u32>,
}

impl Cx<'_> {
    /// The function whose `#[define_opaque]` names alias `alias`, or
    /// [`NONE`].
    pub(super) fn tait_owner(&mut self, alias: u32) -> u32 {
        if !self.taits.built {
            self.taits.built = true;
            self.taits.owner = self.define_opaque_owners();
        }
        self.taits.owner.get(&alias).copied().unwrap_or(NONE)
    }

    /// One pass over the attributed functions: those whose attributes
    /// spell `define_opaque` list single-segment alias names, resolved
    /// from the function's scope outward to its module.
    fn define_opaque_owners(&self) -> FxMap<u32, u32> {
        let mut out = FxMap::default();
        for def in self.k.own_defs() {
            let d = self.k.defs[def as usize];
            if d.kind != DefKind::Function || d.file == NONE {
                continue;
            }
            let Some(&wrapper) = self.wrappers.get(&node_key(d.file, d.node)) else {
                continue;
            };
            let source = &self.k.files[d.file as usize];
            let (ast, src) = (&source.ast, source.text.as_str());
            if !src[ast.node(wrapper).span.range()].contains("define_opaque") {
                continue;
            }
            let Ok(attrs) = self.expansion.effective_attrs(ast, src, d.file, wrapper) else {
                continue;
            };
            let forest = ast.attr_forest();
            for effect in attrs.iter() {
                let AttrKind::Normal(item) = effect.attr.kind else {
                    continue;
                };
                let AttrInput::Group(group) = item.input else {
                    continue;
                };
                if !item.path.is_word(forest, src, "define_opaque") {
                    continue;
                }
                let children = forest.children(group);
                let mut at = children.start;
                while at < children.end {
                    let end = forest.find_sibling(at, children.end, Punct::Comma);
                    if end == at + 1
                        && let Some((name, _)) = ident_name(src, forest.node(at))
                        && let Some(alias) = self.alias_named(d.scope, name)
                    {
                        out.insert(alias, def);
                    }
                    at = end + 1;
                }
            }
        }
        out
    }

    /// The type alias `name` names from `scope`, looking outward to the
    /// enclosing module.
    fn alias_named(&self, mut scope: u32, name: &str) -> Option<u32> {
        let name = self.k.names.find(name)?;
        loop {
            if let Some(binding) = self.k.binding(scope, Ns::Type, name) {
                return (self.k.defs[binding.def as usize].kind == DefKind::Alias)
                    .then_some(binding.def);
            }
            let s = &self.k.scopes[scope as usize];
            if s.kind == ScopeKind::Module || s.parent == NONE {
                return None;
            }
            scope = s.parent;
        }
    }
}
