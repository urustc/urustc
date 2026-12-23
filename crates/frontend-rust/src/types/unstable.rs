//! Uses of another crate's unstable library items that only typing finds:
//! methods and associated paths (PA33), and calls in const contexts
//! (PA46). Paths that names resolve and imports are checked before typing
//! ([`crate::sysroot::stability`]).
//!
//! Method lookup prefers the stable candidates of every receiver step, as
//! rustc's pick does: an unstable method is selected, and refused, only
//! where no stable one applies (`text.replace_first("an", "AN")`), so a
//! crate's own trait keeps the name.
//!
//! A `rustc_const_unstable` function, and a member of a const-unstable
//! trait, may be called in a const context only by a crate that requests
//! the feature (`u32::from(1u8)` in a constant). A `Box`'s dereference is
//! no such call: it is built in.
//!
//! A policy is looked up for the item named: an imported one's in its
//! artifact, a whole-graph guest's by its attributes, read once.

use super::body::Body;
use super::method::Cand;
use super::ty::{TyId, TyKind};
use super::{Cx, TResult, Typed};
use crate::expand::State;
use crate::names::{Crate, NONE};
use crate::syntax::NodeId;
use crate::sysroot::stability::{Policies, Unstable};
use std::rc::Rc;

impl Typed {
    /// Whether the crate of unit `file` may not use what `policy` marks at
    /// `offset`: it does not request the feature, nor does the macro that
    /// wrote the use allow it.
    fn denies(&self, k: &Crate, expansion: &State, policy: &Unstable, at: (u32, u32)) -> bool {
        let requested = &self.requests[k.crate_of_file(at.0) as usize];
        !policy.granted(requested) && !expansion.allows_library(at.0, at.1, &policy.feature)
    }

    /// The error of a const context's call at `(file, offset)` of imported
    /// `callee` when it, or its trait, is const only behind a feature the
    /// crate lacks. The call ends the checks.
    pub(super) fn const_denial(
        &self,
        k: &Crate,
        expansion: &State,
        callee: TyId,
        at: (u32, u32),
    ) -> Option<&'static str> {
        let TyKind::FnItem { def, .. } = self.types.kind(callee) else {
            return None;
        };
        let traits = &self.traits;
        let member = traits.member_of.get(&def);
        let owner = member.map_or(def, |&t| traits.decls[t as usize].def);
        let policy = k.imported.const_unstable(owner)?;
        (self.denies(k, expansion, policy, at)).then(|| &*policy.denial().leak())
    }

    /// Whether `callee` is `Deref::deref` or `DerefMut::deref_mut` of a
    /// `Box`, whose dereference is built in.
    pub(super) fn derefs_box(&self, k: &Crate, callee: TyId) -> bool {
        let TyKind::FnItem { targs, .. } = self.types.kind(callee) else {
            return false;
        };
        let subject = self.types.list(targs).first();
        subject.is_some_and(
            |&t| matches!(self.types.kind(t), TyKind::Adt { def, .. } if def == k.owned_box_def()),
        )
    }
}

impl Cx<'_> {
    /// Whether the crate of unit `file` requests feature `name`.
    pub(super) fn requests(&self, file: u32, name: &str) -> bool {
        self.out.requests[self.k.crate_of_file(file) as usize].contains_key(name)
    }

    /// The error of naming `def` at `offset` of unit `file` when it is
    /// another crate's unstable item whose feature is not granted there.
    fn denial(&mut self, def: u32, at: (u32, u32)) -> Option<&'static str> {
        let k = self.k;
        if let Some(policy) = k.imported.unstable(def) {
            let denied = self.out.denies(k, self.expansion, policy, at);
            return denied.then(|| &*policy.denial().leak());
        }
        if k.guests.is_empty()
            || k.defs[def as usize].file == NONE
            || k.crate_of_def(def) == k.crate_of_file(at.0)
        {
            return None;
        }
        let policies = self.sourced_policies(def);
        let policy = policies.used.as_ref()?;
        let denied = self.out.denies(k, self.expansion, policy, at);
        denied.then(|| &*policy.denial().leak())
    }

    /// Refuses a constant initializer's call at `node` of const-unstable
    /// `callee` ([`NONE`] for none).
    pub(super) fn const_stable_call(&self, file: u32, node: NodeId, callee: TyId) -> TResult<()> {
        if callee == NONE {
            return Ok(());
        }
        let at = (file, self.k.files[file as usize].ast.node(node).span.lo);
        match self.out.const_denial(self.k, self.expansion, callee, at) {
            Some(message) => Err(self.error(file, node, message)),
            None => Ok(()),
        }
    }

    /// The policies guest item `def`'s attributes state.
    fn sourced_policies(&mut self, def: u32) -> Rc<Policies> {
        if let Some(known) = self.policies.get(&def) {
            return Rc::clone(known);
        }
        let read = self.item_attributes(def).map(|(source, attrs)| {
            Policies::of(source.ast.attr_forest(), source.text.as_str(), &attrs)
        });
        let read = Rc::new(read.unwrap_or_default());
        self.policies.insert(def, Rc::clone(&read));
        read
    }
}

/// A call's candidates of its name: inherent methods, object methods,
/// bounds' and those of the traits in scope.
#[derive(Default)]
pub(super) struct Named {
    pub(super) inherent: Vec<(u32, u32)>,
    pub(super) objects: Vec<(u32, u32)>,
    pub(super) bounds: Vec<Cand>,
    pub(super) lexical: Vec<(u32, u32)>,
}

/// The unstable candidates a call sets aside, and the refusal of the first
/// of them that applied.
#[derive(Default)]
pub(super) struct Unready {
    named: Option<Box<Named>>,
    refused: Option<&'static str>,
}

impl Named {
    /// Keeps the candidates whose method `keeps` holds for.
    pub(super) fn retain(&mut self, mut keeps: impl FnMut(u32) -> bool) {
        self.inherent.retain(|c| keeps(c.0));
        self.objects.retain(|c| keeps(c.1));
        self.bounds.retain(|c| keeps(c.method));
        self.lexical.retain(|c| keeps(c.1));
    }

    fn methods(&self) -> impl Iterator<Item = u32> {
        let inherent = self.inherent.iter().map(|c| c.0);
        let traits = self.objects.iter().chain(&self.lexical).map(|c| c.1);
        inherent
            .chain(traits)
            .chain(self.bounds.iter().map(|c| c.method))
    }
}

impl Body<'_, '_> {
    /// Refuses value path `node` to unstable associated item `def`.
    pub(super) fn stable_path(&mut self, node: NodeId, def: u32) -> TResult<()> {
        let at = (self.file, self.ast.node(node).span.lo);
        match self.cx.denial(def, at) {
            Some(message) => Err(self.error(node, message)),
            None => Ok(()),
        }
    }

    /// Whether item `def` value path `node` names, inherent or a bound's,
    /// is unstable, and so waits for a stable trait member of its name.
    pub(super) fn sets_aside(&mut self, node: NodeId, def: u32) -> bool {
        let at = (self.file, self.ast.node(node).span.lo);
        let Some(message) = self.cx.denial(def, at) else {
            return false;
        };
        self.unready_path = Some((node, message));
        true
    }

    /// Drops the unstable ones of the members `hits` that value path `node`
    /// may name, unless all are.
    pub(super) fn prefer_stable(&mut self, node: NodeId, hits: &mut Vec<u32>) {
        let at = (self.file, self.ast.node(node).span.lo);
        let stable: Vec<u32> = (hits.iter().copied())
            .filter(|&m| self.cx.denial(m, at).is_none())
            .collect();
        if !stable.is_empty() {
            *hits = stable;
        }
    }

    /// Moves the unstable candidates of a call at `node`, usually none, to
    /// `unready`.
    pub(super) fn split_unstable(
        &mut self,
        node: NodeId,
        named: &mut Named,
        unready: &mut Unready,
    ) {
        let at = (self.file, self.ast.node(node).span.lo);
        unready.named = None;
        let denied: Vec<u32> = (named.methods())
            .filter(|&m| self.cx.denial(m, at).is_some())
            .collect();
        if denied.is_empty() {
            return;
        }
        let mut apart = Named {
            inherent: named.inherent.clone(),
            objects: named.objects.clone(),
            bounds: named.bounds.clone(),
            lexical: named.lexical.clone(),
        };
        apart.retain(|m| denied.contains(&m));
        named.retain(|m| !denied.contains(&m));
        unready.named = Some(Box::new(apart));
    }

    /// Probes `step` under `borrow` for the first unstable candidate that
    /// applies, after no stable one did.
    pub(super) fn probe_unstable(
        &mut self,
        node: NodeId,
        (step, borrow): (super::infer::T, u8),
        unready: &mut Unready,
    ) {
        if unready.refused.is_none()
            && let Some(named) = &unready.named
            && let Ok(Some(c)) = self.probe_adjusted(node, step, borrow, named)
        {
            let at = (self.file, self.ast.node(node).span.lo);
            unready.refused = self.cx.denial(c.method, at);
        }
    }

    /// The refusal of the unstable method a call without a stable one
    /// selects.
    pub(super) fn refuse_unstable(&self, node: NodeId, unready: &Unready) -> TResult<()> {
        match unready.refused {
            Some(message) => Err(self.error(node, message)),
            None => Ok(()),
        }
    }
}
