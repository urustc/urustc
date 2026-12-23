//! A `provided-contracts-v1` client's uses of its provider's traits
//! (PA29 `provided-profile`). The reference elaborates such a trait's
//! callables only through trait-qualified paths, resolving their
//! implementation after typing: the first body whose callable no
//! implementation meets is reported at its root once every body is
//! typed (a typing error anywhere comes first, the constant checks and
//! ownership after). A language or diagnostic item trait's callable is
//! refused there outright. Before any body is typed, the client's own
//! nominal types, its traits' associated types and its functions' bounds
//! naming such a trait are refused (the profile carries no role graph a
//! client declaration could elaborate against).

use super::body::Body;
use super::solve::Goal;
use super::{Cx, TResult};
use crate::names::{DefKind, Ns, node_key, walk};
use crate::syntax::{ItemKind, Kind, NodeId};

/// A deferred trait-qualified callable no implementation meets.
const CALLABLE: &str = "trait callable requires an unambiguous concrete implementation";
/// A trait-qualified callable of a language or diagnostic item trait.
const ROLE: &str = "source trait role requires completed declaration validation";
/// A function's bound naming a provided trait.
const BOUND: &str = "trait bound requires an elaborated trait declaration";
/// A nominal type of the client's own.
const NOMINAL: &str = "imported role lacks its exact canonical header graph";
/// A trait's associated type declaration.
const ASSOCIATED: &str = "unsupported type declaration";

impl Cx<'_> {
    /// Refuses the declarations the reference's profile cannot elaborate
    /// for a `provided-contracts-v1` client: first any nominal type of
    /// its own (`struct L;`, at the item); then, in definition order, a
    /// trait's associated type (`trait M { type A; }`) or a function's
    /// bound naming a provided trait ([`Cx::contract_bound`]).
    pub(super) fn check_contract_declarations(&self) -> TResult<()> {
        let k = self.k;
        let graph = &k.imported.graph.crates;
        if !graph
            .iter()
            .any(|a| a.source.as_deref() == Some(crate::metadata::profiles::PROVIDED_CONTRACTS))
        {
            return Ok(());
        }
        let own =
            |def: u32| k.defs[def as usize].file != crate::names::NONE && self.is_item_def(def);
        let nominal = k.own_defs().find(|&def| {
            matches!(k.defs[def as usize].kind, DefKind::Struct | DefKind::Enum) && own(def)
        });
        if let Some(def) = nominal {
            let (file, node, _) = self.item_of(def);
            return Err(self.error(file, node, NOMINAL));
        }
        for def in k.own_defs().filter(|&def| own(def)) {
            match k.defs[def as usize].kind {
                DefKind::Alias if self.out.traits.assoc_of.contains_key(&def) => {
                    let (file, node, _) = self.item_of(def);
                    return Err(self.error(file, node, ASSOCIATED));
                }
                DefKind::Function => self.contract_bound(def)?,
                _ => {}
            }
        }
        Ok(())
    }

    /// Rejects function `def`'s first bound (in source order: its
    /// generics, where-clauses, parameter and result types, never its
    /// body) naming a `provided-contracts-v1` trait, at the trait's path
    /// (`fn g<T: base::Holder<u8>>()`, `fn g(v: impl base::Copy)`).
    fn contract_bound(&self, def: u32) -> TResult<()> {
        let (file, _, item) = self.item_of(def);
        let ItemKind::Function(sig) = item.kind else {
            return Ok(());
        };
        let ast = &self.k.files[file as usize].ast;
        let lists = [item.generics, item.where_clause, sig.params];
        let mut stack: Vec<NodeId> = lists
            .iter()
            .flat_map(|&list| ast.list(list).iter().map(|&n| NodeId::from_index(n)))
            .chain(sig.result)
            .collect();
        stack.reverse();
        let mut children = Vec::new();
        while let Some(node) = stack.pop() {
            if let Kind::Bound {
                value,
                maybe: false,
                ..
            } = ast.node(node).kind
                && self
                    .reference(file, value, Ns::Type)
                    .is_some_and(|t| self.k.imported.provided_contract(t))
            {
                return Err(self.error(file, value, BOUND));
            }
            children.clear();
            walk::children(ast, node, &mut children);
            stack.extend(children.iter().rev());
        }
        Ok(())
    }
}

impl Body<'_, '_> {
    /// Records value path `node` to a member of `def`'s imported
    /// `provided-contracts-v1` trait, refusing a language or diagnostic
    /// item trait's at the body's root (`<u8 as base::Clone>::clone(&1u8)`,
    /// whether or not an implementation meets it).
    pub(super) fn contract_path(&mut self, node: NodeId, def: u32) {
        let traits = &self.cx.out.traits;
        let Some(&t) = traits.member_of.get(&def) else {
            return;
        };
        let trait_def = traits.decls[t as usize].def;
        let imported = &self.cx.k.imported;
        if !imported.provided_contract(trait_def) {
            return;
        }
        let role = [crate::metadata::LANG_ROLE, crate::metadata::DIAGNOSTIC_ROLE]
            .into_iter()
            .any(|tag| imported.role_of(tag, trait_def).is_some());
        let key = node_key(self.file, node.index());
        self.cx.contract_paths.insert(key, trait_def);
        if role && self.cx.deferred_callable.is_none() {
            self.cx.deferred_callable = Some(self.error(self.root, ROLE));
        }
    }

    /// Whether failed goal `goal` is a recorded trait-qualified path's
    /// own goal on its trait ([`Body::contract_path`]): the body's root
    /// reports it after typing, and the goal is dropped.
    pub(super) fn defer_callable(&mut self, goal: &Goal) -> bool {
        let key = node_key(self.file, goal.node.index());
        if !goal.top() || self.cx.contract_paths.get(&key) != Some(&goal.def) {
            return false;
        }
        if self.cx.deferred_callable.is_none() {
            self.cx.deferred_callable = Some(self.error(self.root, CALLABLE));
        }
        true
    }
}
