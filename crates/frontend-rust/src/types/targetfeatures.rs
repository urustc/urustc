//! Target features in typing.
//!
//! Each function's `#[target_feature]` requests become its enabled set
//! ([`FnFeatures`]) once, before any signature is elaborated. A function
//! declared safe with target features has an `unsafe` signature (rustc's
//! `HeaderSafety::SafeTargetFeatures`): it is no `Fn` implementor, and
//! its body stays a safe context. A call of one, or its reification to a
//! safe function pointer, is safe only where the body's own set (a
//! closure's or inline constant's is its function's; an item
//! initializer or anonymous constant has none) holds the callee's;
//! otherwise the call is an unsafe operation ([`features::CALL`]) and the
//! reification keeps the `unsafe` signature. An imported function's
//! facts travel in its metadata ([`crate::metadata::Decl::Function`]).
//! For WebAssembly such a function is as safe as any other
//! ([`Table::restrict_calls`]).

use super::Cx;
use super::body::Body;
use crate::attr::AttrKind;
use crate::isa::features::{self, Features, FnFeatures, Table};
use crate::names::{DefKind, NONE, node_key};
use crate::syntax::{ItemKind, Kind, NodeId, Safety};

impl Cx<'_> {
    /// Records the enabled target features of every sourced function
    /// with `#[target_feature]` attributes (after [`Cx::reserve_adts`]
    /// found the attributed items), and the naked functions. The
    /// contracts reported malformed or unknown requests
    /// ([`crate::lints::targetfeatures`]); a view without them ignores
    /// those.
    pub(super) fn collect_fn_features(&mut self) {
        let k = self.k;
        let table = Table::of(self.expansion.config.platform);
        for def in k.own_defs() {
            let d = k.defs[def as usize];
            if d.kind != DefKind::Function || d.file == NONE || d.node == NONE {
                continue;
            }
            let Some(&wrapper) = self.wrappers.get(&node_key(d.file, d.node)) else {
                continue;
            };
            let source = &k.files[d.file as usize];
            let (ast, src) = (&source.ast, source.text.as_str());
            let Ok(attrs) = self.expansion.effective_attrs(ast, src, d.file, wrapper) else {
                continue;
            };
            let forest = ast.attr_forest();
            let mut found = None;
            for effect in attrs.iter() {
                let AttrKind::Normal(item) = effect.attr.kind else {
                    continue;
                };
                // A naked function (its attribute's form is a lint).
                if item.path.is_word(forest, src, "naked") {
                    self.out.naked.insert(def, ());
                    continue;
                }
                if !item.path.is_word(forest, src, "target_feature") {
                    continue;
                }
                let set = found.get_or_insert(Features::EMPTY);
                let captured = |node: &_| self.expansion.captured_str(d.file, src, node);
                let requests = features::requests(forest, src, item.input, &captured);
                for request in requests.unwrap_or_default() {
                    for name in request.value.split(',') {
                        if let Some(at) = table.index(name) {
                            *set = set.union(table.enabled(at));
                        }
                    }
                }
            }
            let Some(set) = found else {
                continue;
            };
            // A foreign function is safe only when declared `safe` (then
            // a safe function with target features, as the reference
            // treats it; `tf/p/g09`-`g12`).
            let foreign = k.foreign.contains_key(&def);
            let safe = table.restrict_calls()
                && matches!(ast.node(NodeId::from_index(d.node)).kind,
                Kind::Item(id) if matches!(ast.item(id).kind,
                    ItemKind::Function(sig) if match foreign {
                        true => sig.safety == Safety::Safe,
                        false => sig.safety != Safety::Unsafe,
                    }));
            self.out.fn_features.insert(def, FnFeatures { set, safe });
        }
    }

    /// Whether function `def` is declared safe with target features: its
    /// signature is `unsafe`, its body a safe context.
    pub(super) fn safe_target_fn(&self, def: u32) -> bool {
        self.out.fn_features.get(&def).is_some_and(|f| f.safe)
    }

    /// The target features a call of function `def` needs when it is a
    /// safe function with target features, the crate's own or an
    /// imported one.
    pub(super) fn needed_features(&self, def: u32) -> Option<Features> {
        if let Some(f) = self.out.fn_features.get(&def) {
            return f.safe.then_some(f.set);
        }
        if !self.k.imported.contains(def) {
            return None;
        }
        match self.k.imported.decl(def) {
            Some((_, crate::metadata::Decl::Function { features, .. })) => {
                features.filter(|f| f.safe).map(|f| f.set)
            }
            _ => None,
        }
    }

    /// Whether function `def` has target features of its own: its item
    /// implements no `Fn` trait then, even where any function may call it.
    pub(super) fn has_features(&self, def: u32) -> bool {
        match self.k.imported.contains(def) {
            false => self.out.fn_features.contains_key(&def),
            true => matches!(
                self.k.imported.decl(def),
                Some((_, crate::metadata::Decl::Function { features, .. })) if features.is_some()
            ),
        }
    }

    /// Whether the body of `owner` (a function's, or [`NONE`]'s) may call
    /// function `def`, whose target features it needs, safely.
    pub(super) fn holds_features(&self, owner: u32, needed: Features) -> bool {
        owner != NONE
            && self
                .out
                .fn_features
                .get(&owner)
                .is_some_and(|f| f.set.holds(needed))
    }
}

impl Body<'_, '_> {
    /// Checks call `node` of a callee whose signature is `is_unsafe`:
    /// function item `def` (else [`NONE`]). An `unsafe` callee outside an
    /// unsafe context is the first unsafe operation's error (reported as
    /// typing ends), unless it is a safe function with target features the
    /// body has. A C-ABI signature's types are classified where the call
    /// is lowered.
    pub(super) fn call_permitted(&mut self, node: NodeId, is_unsafe: bool, def: u32) {
        if !is_unsafe {
            return;
        }
        match (def != NONE)
            .then(|| self.cx.needed_features(def))
            .flatten()
        {
            Some(needed) if self.cx.holds_features(self.def, needed) => {}
            Some(_) => self.unsafe_op(node, features::CALL),
            None if self.unsafe_depth == 0 && self.was_safe(node, def) => {}
            None => self.unsafe_op(node, super::foreign::UNSAFE_CALL),
        }
    }

    /// Whether function `def` was safe before edition 2024
    /// (`#[rustc_deprecated_safe_2024]`: `env::set_var`) and call `node`
    /// is of an earlier one: a future incompatibility, not an error.
    fn was_safe(&self, node: NodeId, def: u32) -> bool {
        let at = self.ast.node(node).span.lo;
        def != NONE
            && !self.cx.edition_at(self.file, at).at_least_2024()
            && (self.cx.item_attribute(def, "rustc_deprecated_safe_2024")
                || self.cx.k.imported.was_safe(def))
    }

    /// Whether function item `def`'s `unsafe` signature reifies to a safe
    /// pointer here: a safe function with target features the body has.
    pub(super) fn reifies_safe(&self, def: u32) -> bool {
        self.cx
            .needed_features(def)
            .is_some_and(|needed| self.cx.holds_features(self.def, needed))
    }
}
