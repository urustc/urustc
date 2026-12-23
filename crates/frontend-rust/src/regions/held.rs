//! What a closure's or an opaque type holds, in a use's requirements.
//!
//! An impl's `F: 'static` at `G(|| v.len())` is about what the closure
//! captured. Type checking names a closure without its environment's
//! regions and records such a requirement of the type itself
//! ([`crate::types::RNode::Held`]); here the type takes the regions the
//! walk gave the closure's value, or will ([`super::walk::Walk`]).

use super::Rx;
use super::graph::Rg;
use super::rty::{self, RTy};
use crate::types::ty::{Region, TyId};

impl Rx<'_> {
    /// Type `ty` of a recorded requirement, its closures with the
    /// environments of their values ([`rty::RTypes::closure_args`]) and
    /// each region it names itself `region`'s, or a fresh one.
    pub(super) fn held_type(
        &mut self,
        ty: TyId,
        region: &mut dyn FnMut(Region, &mut Rx<'_>) -> Option<Rg>,
    ) -> RTy {
        let typed = self.typed;
        let filled = std::mem::replace(&mut self.rt.fill, true);
        let mut named: Vec<Region> = Vec::new();
        self.rt.import(&typed.types, ty, &mut |r, _| {
            if r != Region::AUTOREF && !named.contains(&r) {
                named.push(r);
            }
            r
        });
        self.rt.fill = false;
        let named: Vec<(Region, Rg)> = named
            .into_iter()
            .filter_map(|r| Some((r, region(r, self)?)))
            .collect();
        self.rt.fill = true;
        let g = &mut self.g;
        let ty = self
            .rt
            .import(&typed.types, ty, &mut |r, depth| match r.as_bound() {
                Some((d, _)) if d < depth => r,
                _ => {
                    let known = named.iter().find(|n| n.0 == r);
                    rty::region(known.map_or_else(|| g.var(), |n| n.1))
                }
            });
        self.rt.fill = filled;
        ty
    }
}
