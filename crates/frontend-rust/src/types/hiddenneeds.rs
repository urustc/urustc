//! What an opaque result's trait bounds require of its hidden type's
//! regions (PA21 audit, loop 133).
//!
//! Body selection proves a defining body's opaque bounds on its hidden
//! type up to regions ([`Body::owe_opaque_bounds`]); rustc proves the
//! opaque's item bounds on the hidden type in the defining body, so what
//! the selected impls need of its lifetimes is a borrow-check
//! requirement: `fn f<'a>(x: &'a u8) -> impl Value { x }` under `impl
//! Value for &'static u8` needs `'a: 'static` ("lifetime may not live
//! long enough"; the reference's "required lifetime does not outlive its
//! target" at the body).
//!
//! Once the hidden type is recorded (its free regions erased, the
//! lifetimes its own function types bind kept), the declaration
//! prover proves each unquantified bound again on it with every region a
//! numbered slot `Region::var(k)`, `k` from 1 in the order of a use's
//! type arguments' ([`super::useneeds`]), its erased aggregate lifetimes
//! restored (as [`crate::regions::member`] imports it: each such position
//! is a fresh variable there); `bound(0, j)` is the owner's lifetime `j`. PA15 maps
//! the slots to the defining body's hidden variables and requires the
//! needs at the body. Scratch types roll back; the semantic views check
//! no regions and record nothing.
//!
//! [`Body::owe_opaque_bounds`]: super::body::Body

use super::Cx;
use super::declregions::RNode;
use super::traits::TraitRef;
use super::ty::{Region, TyId};
use super::useneeds::Labels;
use crate::names::NONE;
use crate::syntax::NodeId;

impl Cx<'_> {
    /// Records [`super::Typed::hidden_needs`] of opaque declaration `id`
    /// under its owner's assumptions `env`. A quantified condition an
    /// implementation of an unquantified bound asks for fails here when no
    /// regions meet it (a quantified bound's own is
    /// [`super::body::Body::quantified_opaque_bounds`]').
    pub(super) fn record_hidden_needs(&mut self, env: &[TraitRef], id: u32) -> super::TResult<()> {
        let decl = &self.out.opaques.decls[id as usize];
        let (app, hidden, (file, node)) = (decl.app, decl.bound_hidden, decl.source);
        if hidden == NONE {
            return Ok(());
        }
        let refs: Vec<TraitRef> = decl.refs.clone();
        if refs.is_empty() {
            return Ok(());
        }
        let mut holds = true;
        let mark = self.out.types.mark();
        let mut next = 1;
        let labeled = self.label_with(hidden, 0, &mut next, Labels::ALL);
        let saved = (
            self.proofs.needs.replace(Vec::new()),
            self.proofs.site,
            self.proofs.use_site,
        );
        self.proofs.site = (file, node, "");
        self.proofs.use_site = true;
        self.out.marks_values = true;
        for r in refs {
            let goal: Vec<TyId> = self
                .out
                .types
                .list(r.targs)
                .iter()
                .map(|&t| if t == app { labeled } else { t })
                .collect();
            let regions: Vec<Region> = self
                .out
                .types
                .list(r.args)
                .iter()
                .map(|&a| Region::from_raw(a))
                .collect();
            let before = self.proofs.needs.as_ref().map_or(0, Vec::len);
            // A bound body selection could not prove reports there; its
            // partial needs are none.
            if !matches!(
                self.proves(
                    env,
                    r.def,
                    &goal,
                    &regions,
                    0,
                    file,
                    NodeId::from_index(node)
                ),
                Ok(true)
            ) && let Some(needs) = self.proofs.needs.as_mut()
            {
                needs.truncate(before);
            }
            if !super::quantified::ref_has_local(&self.out.types, &r) {
                let made = self.proofs.needs.as_ref().map_or(&[][..], |n| &n[before..]);
                holds &= nested_holds(made.iter().map(|n| (n.long, n.short)));
            }
        }
        self.out.marks_values = false;
        let needs = std::mem::replace(&mut self.proofs.needs, saved.0).unwrap_or_default();
        (self.proofs.site, self.proofs.use_site) = (saved.1, saved.2);
        self.forget_unnamed(mark, needs.iter().map(|n| n.long));
        let pairs: Vec<(RNode, RNode)> = needs
            .into_iter()
            .map(|n| (n.long, n.short))
            .filter(|&(l, s)| l != s)
            .collect();
        if !pairs.is_empty() {
            self.out.hidden_needs.insert(id, (next - 1, pairs));
        }
        match holds {
            true => Ok(()),
            false => Err(self.error(file, NodeId::from_index(node), super::quantified::REQUIRED)),
        }
    }
}

/// Whether some regions meet the quantified conditions among `needs`, what
/// the proof of an unquantified goal requires of its type's.
pub(super) fn nested_holds(needs: impl Iterator<Item = (RNode, RNode)>) -> bool {
    let regions = needs.filter_map(|need| match need {
        (RNode::Region(a), RNode::Region(b)) => Some((a, b)),
        _ => None,
    });
    let pairs: Vec<(Region, Region)> = regions.collect();
    let local = |&(a, b): &(Region, Region)| {
        super::quantified::is_local(a) || super::quantified::is_local(b)
    };
    !pairs.iter().any(local) || super::quantified::placeholders_hold(&pairs, &[])
}
