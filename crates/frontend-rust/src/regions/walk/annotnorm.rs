//! Annotation normal forms: a `let` annotation whose projections type
//! checking normalized keeping regions ([`crate::types::AnnotationNorm`])
//! reads as that type, and what its selections require of its regions
//! (equations both ways, the selected impls' where-clauses under the body's
//! assumptions) is required at the projection, a bound region of an enclosing
//! function pointer a placeholder of a fresh universe
//! (`inferred-parents/direct-static`: `for<'a> fn(&'a u8) -> <W<_> as Q<'a,
//! _>>::Out` with `impl Q<'static, u16>` asks `'a: 'static`).

use super::{Walk, map_region};
use crate::names::{FxMap, node_key};
use crate::regions::graph::{self, Rg};
use crate::regions::rty::{self, RTy};
use crate::syntax::NodeId;
use crate::types::NeedRegion;

impl Walk<'_, '_> {
    /// The normal form type checking recorded for annotation `node`, its
    /// equations required; `None` without one.
    pub(super) fn annotation_norm(&mut self, node: NodeId) -> Option<RTy> {
        let typed = self.rx.typed;
        let norm = typed
            .annotation_norms
            .get(&node_key(self.file, node.index()))?;
        // An open projection's goal gives the lifetimes it names regions
        // of its own, which equal the body's once a value has met them.
        let from = self.rx.g.edges.len();
        let mut own: FxMap<u32, Rg> = FxMap::default();
        let universals = self.rx.g.universals;
        for &(id, index) in norm.aliased.iter().filter(|a| a.1 < universals) {
            let g = &mut self.rx.g;
            let rg = *own.entry(index).or_insert_with(|| {
                let (rg, universal) = (g.var(), graph::universal(index));
                g.require(rg, universal, node.index());
                g.require(universal, rg, node.index());
                rg
            });
            self.annotated.insert(id, rg);
        }
        let annotated = &mut self.annotated;
        let g = &mut self.rx.g;
        let ty = self.rx.rt.import(&typed.types, norm.ty, &mut |r, d| {
            map_region(r, d, annotated, g)
        });
        // One universe per binder of each projection, one placeholder per
        // bound region.
        let mut placeholders: FxMap<(u32, u32, u32), Rg> = FxMap::default();
        let mut universes: FxMap<(u32, u32), u32> = FxMap::default();
        let mut rg = |this: &mut Self, r: NeedRegion| match r {
            NeedRegion::Free(r) => rty::rg(map_region(r, 0, &mut this.annotated, &mut this.rx.g)),
            NeedRegion::Placeholder {
                group,
                level,
                index,
            } => Some(
                *placeholders
                    .entry((group, level, index))
                    .or_insert_with(|| {
                        let universe = *universes.entry((group, level)).or_insert_with(|| {
                            this.rx.universe += 1;
                            this.rx.universe
                        });
                        this.rx.g.hidden(universe, true)
                    }),
            ),
        };
        for (at, &(a, b, source)) in norm.needs.iter().enumerate() {
            let (Some(a), Some(b)) = (rg(self, a), rg(self, b)) else {
                continue;
            };
            let edge = self.rx.g.edges.len() as u32;
            self.rx.g.require(a, b, source);
            // A closed projection's own requirement under a fn pointer.
            if (at as u32) < norm.projected && self.rx.g.edges.len() as u32 > edge {
                self.rx.projection_tests.push(edge);
            }
        }
        if !norm.aliased.is_empty() {
            self.rx.g.bound_from(from);
        }
        Some(ty)
    }
}
