//! Two reference rules on impl conditions whose subject is a family
//! projection (PA21 `assoc-bounds`). The course manifest declares both
//! rejections; rustc 1.98 accepts both programs. Probes:
//! `/tmp/l131/m/{e,f,g,h,c}*.rs` against the pinned reference.
//!
//! - `elaborated-premises/elaborated-projection-argument`: an impl
//!   condition is not met by an assumption only elaborated from a
//!   written one's supertraits when its subject is a family projection
//!   and its trait arguments name projections. `P::Searcher<'a>:
//!   DoubleKeyed<'a, P::Key>` does not meet `impl Walk for Split<'a, P>
//!   where P::Searcher<'a>: Keyed<'a, P::Key>` (`e3`, `e4`, `f2`, `g5`,
//!   a blanket impl's condition `g7`, nominal and nested uses `h1`,
//!   `h3`–`h5`). It does with `u8` for `P::Key`, a parameter `K`, a
//!   non-family subject (`P::It`, `u8`, `Q::Key`), the premise written
//!   (`e1`), and as a direct goal (`f3`, `g1`).
//! - `projection-conditions/cond-method-bound`: an impl method writing
//!   type predicates of its own (`<Q: Copy>`, `<Q: Sized>`, `where Self:
//!   Sized`) cannot validate the impl that normalizes its trait
//!   signature's projection when that impl has a condition on a family
//!   projection, even one the method's environment writes (`c13`); `<Q>`,
//!   lifetime bounds (`c17`, `c18`), a parameter or non-family condition
//!   subject (`c14`, `c15`) and the impl's own trait's projection (`c16`)
//!   can. The reference reports "associated type requires an unambiguous
//!   validated implementation" at the impl method.

use super::traits::TraitRef;
use super::ty::{Region, Subst, TyId, TyKind};
use super::{Cx, TResult};
use crate::syntax::{GenericKind, Kind, NodeId};

impl Cx<'_> {
    /// Whether `t` is a family projection (its associated type declares
    /// arguments of its own).
    pub(super) fn is_family_projection(&self, t: TyId) -> bool {
        match self.out.types.kind(t) {
            TyKind::Projection { def, .. } => self.out.types.family_counts(def) != (0, 0),
            _ => false,
        }
    }

    /// Whether one of `types` names a family projection.
    pub(super) fn names_family_projection(&self, types: impl Iterator<Item = TyId>) -> bool {
        let named = self.projections_in(types.collect());
        named.into_keys().any(|t| self.is_family_projection(t))
    }

    /// Whether assumption `a` meets no impl condition: its subject is a
    /// family projection, its trait arguments name projections, and the
    /// owner being checked does not write it (an elaborated supertrait).
    pub(super) fn elaborated_family_premise(&mut self, a: TraitRef) -> bool {
        let Some(owner) = self.proofs.owner else {
            return false;
        };
        let types = &self.out.types;
        let Some((&subject, rest)) = types.list(a.targs).split_first() else {
            return false;
        };
        if !rest.iter().any(|&t| types.has_projections(t)) || !self.is_family_projection(subject) {
            return false;
        }
        !self.written_assumptions(owner).contains(&a)
    }

    /// Whether impl method `own` writes type predicates of its own: a
    /// bounded type parameter or a where-clause on a type.
    fn writes_type_predicates(&self, own: u32) -> bool {
        let (file, _, item) = self.item_of(own);
        let ast = &self.k.files[file as usize].ast;
        let bounded = ast.list(item.generics).iter().any(|&raw| {
            match ast.node(NodeId::from_index(raw)).kind {
                Kind::Generic(id) => {
                    let g = ast.generic(id);
                    g.kind == GenericKind::Type && !ast.list(g.bounds).is_empty()
                }
                _ => false,
            }
        });
        bounded
            || ast.list(item.where_clause).iter().any(|&raw| {
                match ast.node(NodeId::from_index(raw)).kind {
                    Kind::Where { subject, .. } => !self.is_lifetime(file, subject),
                    _ => false,
                }
            })
    }

    /// The `cond-method-bound` rule for impl method `own` of trait method
    /// `declared` under impl application `tref` (with the trait's
    /// arguments `args` then the method's own).
    pub(super) fn method_condition_rule(
        &mut self,
        declared: u32,
        own: u32,
        tref: TraitRef,
        args: &[TyId],
    ) -> TResult<()> {
        let TyKind::FnItem { sig, .. } = self.out.types.kind(self.out.def_ty[declared as usize])
        else {
            return Ok(());
        };
        if !self.out.types.has_projections(sig) || !self.writes_type_predicates(own) {
            return Ok(());
        }
        let mark = self.out.types.mark();
        let checked = self.method_conditions_hold(own, tref, sig, args);
        self.out.types.rollback(mark);
        match checked {
            Ok(true) => Ok(()),
            Ok(false) => {
                let (file, node, _) = self.item_of(own);
                Err(self.error(file, node, super::declproof::PROJECTION_VALIDATED))
            }
            Err(e) => Err(e),
        }
    }

    /// Whether every projection of the trait signature `sig` (under
    /// `args`) that holds in `own`'s environment still holds with impl
    /// conditions on family projections unprovable.
    fn method_conditions_hold(
        &mut self,
        own: u32,
        tref: TraitRef,
        sig: TyId,
        args: &[TyId],
    ) -> TResult<bool> {
        let theirs = self.out.types.subst(
            sig,
            Subst {
                regions: None,
                types: args,
            },
        );
        let mut projections = Vec::new();
        let mut stack = vec![theirs];
        while let Some(t) = stack.pop() {
            if !self.out.types.has_projections(t) {
                continue;
            }
            if let TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } = self.out.types.kind(t)
            {
                projections.push((def, owner, args, targs));
            }
            self.out.types.parts(t, &mut stack);
        }
        if projections.is_empty() {
            return Ok(true);
        }
        let head: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        let own_head: Vec<TyId> = head
            .into_iter()
            .map(|t| self.out.types.erase_regions(t))
            .collect();
        let env = self.assumptions(own);
        let (file, node, _) = self.item_of(own);
        let needs = self.proofs.needs.take();
        let mut held = Ok(true);
        for (def, owner, pargs, ptargs) in projections {
            let (ra, ta) = self.out.types.family_split(def, pargs, ptargs);
            let goal: Vec<TyId> = self.out.types.list(ptargs)[..ta].to_vec();
            let regions: Vec<Region> = self.out.types.list(pargs)[..ra]
                .iter()
                .map(|&r| Region::from_raw(r))
                .collect();
            // The impl's own trait's projection is its definition, taken
            // without validation (`c16`).
            let erased: Vec<TyId> = goal
                .iter()
                .map(|&t| self.out.types.erase_regions(t))
                .collect();
            if owner == tref.def && erased == own_head {
                continue;
            }
            self.proofs.method_predicates = true;
            let strict = self.proves(&env, owner, &goal, &regions, 0, file, node);
            self.proofs.method_predicates = false;
            held = match strict {
                Ok(true) => continue,
                Ok(false) => self
                    .proves(&env, owner, &goal, &regions, 0, file, node)
                    .map(|plain| !plain),
                Err(e) => Err(e),
            };
            if !matches!(held, Ok(true)) {
                break;
            }
        }
        self.proofs.needs = needs;
        held
    }
}
