//! Trait impl headers and conformance: each trait impl's header lowered
//! in its frame and indexed by trait and `Self` head, its parameters
//! constrained by the trait application or associated equalities, and
//! its members mapped to the trait's and checked against them. Library
//! impls get the semantic view's coherence and conformance records.

use super::assoc::{constraining_regions, free_regions_at};
use super::drops::{ImplFrame, SelfInfo};
use super::elab::{Lower, Mode};
use super::features::Feature;
use super::traits::{ARITY, MISSING_METHOD, RECEIVER_PRESENCE, TraitRef, head_key};
use super::ty::{List, Region, TyId, TyKind};
use super::{Cx, TResult};
use crate::names::{FxMap, NONE, Ns, walk};
use crate::syntax::{ItemKind, Kind, ListId, NodeId};

const NOT_MEMBER: &str = "implementation method is not a member of the trait";
const ANONYMOUS: &str = "implementation method anonymous parameters disagree with trait";
const SAFETY: &str = "trait and implementation safety declarations disagree";
const OBJECT_IMPLEMENTS: &str = "object type implements its principal trait and supertraits itself";
const SOURCE_NEGATIVE: &str = "source negative implementations require negative_impls";
const DENIED_IMPL: &str = "explicit implementation is prohibited by its source trait declaration";
const UNCONSTRAINED: &str =
    "impl type and const parameters must constrain Self or the trait application";
const INCOMPATIBLE: &str = super::INCOMPATIBLE;

/// The type uses an impl header writes, and how many of them (the first)
/// its target does; the trait's arguments write the others.
type HeaderUses = (Vec<super::elab::NominalUse>, usize);

/// The parameters of an item that its header or fields, and then the
/// equalities among its predicates, constrain: type and const parameters by
/// definition, lifetimes by index.
#[derive(Default)]
pub(super) struct Constrained {
    pub params: FxMap<u32, ()>,
    pub regions: Vec<u32>,
}

/// An associated equality among an item's predicates: its projection's
/// inputs and then its value, the item's lifetimes that the inputs name, and
/// how many binders the value is under.
pub(super) struct Equated {
    items: List,
    regions: Vec<u32>,
    depth: u32,
}

impl Equated {
    /// Equality predicate `p`.
    pub(super) fn of(types: &super::ty::Types, p: TraitRef) -> Equated {
        let mut regions: Vec<u32> = own_regions(types, p.args).collect();
        let (_, inputs) = types.list(p.targs).split_last().unwrap_or((&NONE, &[]));
        for &t in inputs {
            free_regions_at(types, t, 0, &mut regions);
        }
        Equated {
            items: p.targs,
            regions,
            depth: 0,
        }
    }
}

/// The item's lifetimes among the region arguments `args`.
fn own_regions(types: &super::ty::Types, args: List) -> impl Iterator<Item = u32> + '_ {
    (types.list(args).iter()).filter_map(|&raw| match Region::from_raw(raw).as_bound() {
        Some((0, k)) => Some(k),
        _ => None,
    })
}

impl Cx<'_> {
    /// Checks every trait impl's header and members, in definition order.
    pub fn check_trait_impls(&mut self) -> TResult<()> {
        self.ready.indexed = true;
        self.split_header_projections();
        // The library's impls (iteration) are stated: indexed after the
        // source impls, never checked but as an overlap's other side.
        let sourced: Vec<u32> = (0..self.out.traits.impls.len() as u32)
            .filter(|&at| !self.is_library_impl(at))
            .collect();
        for at in 0..self.out.traits.impls.len() as u32 {
            match self.is_library_impl(at) {
                true => self.index_library_impl(at),
                false => self.check_trait_impl(at)?,
            }
        }
        self.settle_headers()?;
        self.out.traits.all_indexed = true;
        self.note_copy_impls();
        for &at in &sourced {
            self.check_library_orphan(at)?;
        }
        // A library's impls are coherent among themselves: one is compared
        // only where the crate implements its trait. (The semantic view
        // states the library's proofs too.)
        let implemented: FxMap<u32, ()> = (sourced.iter())
            .map(|&at| (self.out.traits.impls[at as usize].tref.def, ()))
            .collect();
        for at in 0..self.out.traits.impls.len() as u32 {
            let trait_def = self.out.traits.impls[at as usize].tref.def;
            if self.semantics || implemented.contains_key(&trait_def) {
                self.check_impl_overlap(at)?;
            }
            if !self.is_library_impl(at) {
                self.check_reference_overlap(at)?;
            }
        }
        if self.features.any(Feature::Specialization)
            || self.features.any(Feature::MinSpecialization)
        {
            self.settle_specialization()?;
        }
        for &at in &sourced {
            let before = self.out.normalize_overflow;
            if let Err(err) = self.check_assoc_overflow(at) {
                let self_def = self.out.traits.impls[at as usize].self_def;
                if self.assoc_overflows_in_env(at, self_def) {
                    return Err(err);
                }
                self.out.normalize_overflow = before;
            }
        }
        for &at in &sourced {
            self.check_assoc_bounds(at)?;
        }
        for &at in &sourced {
            self.check_const_types(at)?;
        }
        if self.semantics {
            for at in 0..self.out.traits.impls.len() as u32 {
                if self.is_library_impl(at) {
                    self.library_conformance_views(at);
                }
            }
        }
        Ok(())
    }

    /// Re-checks impl `at`'s associated type definitions inside its own
    /// parameter environment: a projection assumed by the impl's
    /// where-clauses (`diesel`'s `where Self: OrderDsl<Expr>`) is rigid in
    /// rustc's `param_env` rather than expanding through an inapplicable
    /// blanket impl.
    fn assoc_overflows_in_env(&mut self, at: u32, self_def: u32) -> bool {
        let env = self.assumptions(self_def);
        if env.is_empty() {
            return true;
        }
        let assoc = self.out.traits.impls[at as usize].assoc.clone();
        for (_, own) in assoc {
            let Some(&ty) = self.out.traits.assoc_ty.get(&own) else {
                continue;
            };
            let before = std::mem::replace(&mut self.out.normalize_overflow, false);
            self.out.normalize_kept_under(ty, Some(at), &env);
            let overflow = self.out.normalize_overflow;
            self.out.normalize_overflow |= before;
            if overflow {
                return true;
            }
        }
        false
    }

    /// The semantic view's coherence proof of library trait impl `at`
    /// beside the earlier blanket library impl `other` over a bounded
    /// parameter: `at`'s `Self` proved of the bounds opens their candidates
    /// of its head at fresh regions (`blanket.rs`: `&'1 mut I` of `impl<'a,
    /// I: It> It for &'a mut I` for `impl<'a, T> IntoIt for &'a mut [T]`
    /// beside `impl<I: It> IntoIt for I`).
    pub(super) fn library_overlap_view(&mut self, at: u32, other: u32) {
        if !self.semantics {
            return;
        }
        let o = self.out.traits.impls[other as usize].tref;
        let theirs = self.out.types.list(o.targs).first().copied();
        if !theirs.is_some_and(|t| matches!(self.out.types.kind(t), TyKind::Param { .. })) {
            return;
        }
        let mine = self
            .out
            .types
            .list(self.out.traits.impls[at as usize].tref.targs)[0];
        let Some(key) = head_key(&self.out.types, mine) else {
            return;
        };
        let subject = theirs.unwrap_or(NONE);
        let other_def = self.out.traits.impls[other as usize].self_def;
        let bounds: Vec<u32> = self
            .out
            .traits
            .preds_of(other_def)
            .iter()
            .filter(|p| {
                p.tref.def != o.def
                    && self.out.traits.of_def.contains_key(&p.tref.def)
                    && self.out.types.list(p.tref.targs).first() == Some(&subject)
            })
            .map(|p| p.tref.def)
            .collect();
        let mut heads: Vec<u32> = Vec::new();
        for b in bounds {
            self.out.region_headers_into(b, key, &mut heads, 0);
        }
        for h in heads {
            self.out.open_header(h);
        }
    }

    /// The semantic view's types of impl `at`'s definitions meeting their
    /// bounds, listed before its methods' contracts. A trait with lifetimes
    /// has its views at its first contract instantiation in a body
    /// (`equations/lifetime-result`: `<u8 as A<'^0>>::Out` after `<Self as
    /// A<'1>>::Out`; with an impl's own lifetimes at its conformance,
    /// [`Cx::impl_conformance`]). A family's, and those under an impl's
    /// lifetimes, normalize through every impl: listed here once checked
    /// ([`Cx::definition_equalities`]).
    fn impl_bound_views(&mut self, at: u32) {
        if !self.semantics {
            return;
        }
        let (tref, lifetimes, assoc) = {
            let i = &self.out.traits.impls[at as usize];
            (i.tref, i.lifetimes, i.assoc.clone())
        };
        let lent = self.trait_lifetimes(tref.def) > 0;
        for (decl, own) in assoc {
            let families = &self.out.traits.families;
            let family = families.contains_key(&decl) || families.contains_key(&own);
            if let Some(&defined) = self.out.traits.assoc_ty.get(&own) {
                let bounded = !self.out.traits.preds_of(decl).is_empty();
                self.list_definition(defined, bounded, !family);
            }
            if family || lifetimes > 0 && !lent {
                let extent = self.out.types.len() as u32;
                self.ready.bound_extents.insert(own, extent);
            } else if lifetimes == 0 && !self.out.traits.preds_of(decl).is_empty() {
                match lent {
                    false => self.member_bound_views(at, decl, own),
                    true => self
                        .ready
                        .deferred_members
                        .entry(tref.def)
                        .or_default()
                        .push((at, decl, own)),
                }
            }
        }
    }

    /// The semantic view's conformance of library trait impl `at`, as a
    /// source impl's checks intern it (the reference checks its
    /// library's impls): its members' bound views
    /// ([`Cx::impl_conformance`] under its lifetimes), then its
    /// methods' conformance views. Nothing fails.
    fn library_conformance_views(&mut self, at: u32) {
        let (tref, members, assoc, lifetimes) = {
            let i = &self.out.traits.impls[at as usize];
            (i.tref, i.members.clone(), i.assoc.clone(), i.lifetimes)
        };
        match lifetimes {
            0 => {
                for &(decl, own) in &assoc {
                    if !self.out.traits.preds_of(decl).is_empty() {
                        self.member_bound_views(at, decl, own);
                    }
                }
            }
            _ => self.impl_conformance(at),
        }
        for (declared, own) in members {
            if own == NONE {
                continue;
            }
            let args = self.trait_to_impl(own, tref);
            self.intern_conformance_views(declared, own, tref, &args);
        }
    }

    /// Checks a trait impl's header at its definition (the declaration
    /// order) and keeps its members' frame.
    pub fn trait_impl_header(&mut self, self_def: u32) -> TResult<()> {
        let at = self.out.traits.impl_of[&self_def];
        self.declare_item_params(self_def)?;
        let (file, node, item) = self.item_of(self_def);
        let ItemKind::Impl {
            is_unsafe,
            negative,
            trait_path: Some(path),
            ty: target,
            ..
        } = item.kind
        else {
            unreachable!("a trait impl item");
        };
        let trait_def = self
            .reference(file, path, Ns::Type)
            .expect("a resolved trait");
        // A source trait may prohibit explicit impls, its own crate's
        // too (the reference, before the impl's items: a source core).
        if self.out.traits.deny_explicit.contains_key(&trait_def) {
            return Err(self.error(file, node, DENIED_IMPL));
        }
        let builtin = self.builtin_auto(trait_def);
        let trait_unsafe = match builtin {
            Some(index) => super::autotraits::is_unsafe_auto(index),
            // The library's operator traits are safe; an imported trait
            // is as its record says.
            None if self.library_trait(trait_def).is_some() => false,
            None if let Some(unsafety) = self.imported_unsafety(trait_def) => unsafety,
            None => {
                let (_, _, titem) = self.item_of(trait_def);
                let ItemKind::Trait { is_unsafe, .. } = titem.kind else {
                    unreachable!("a trait item");
                };
                is_unsafe
            }
        };
        // A negative impl needs `negative_impls` and declares nothing
        // (rustc's E0658 and E0749); a source core's gate is the
        // reference's own.
        if negative && !self.feature(file, Feature::NegativeImpls) {
            let message = if self.source_core() {
                SOURCE_NEGATIVE
            } else {
                super::autotraits::NEGATIVE
            };
            return Err(self.error(file, node, message));
        }
        if negative {
            let ItemKind::Impl { items, .. } = item.kind else {
                unreachable!("a trait impl item");
            };
            let source = &self.k.files[file as usize];
            let ast = &source.ast;
            if ast.list(items).iter().any(|&raw| {
                walk::active(ast, &source.configured, NodeId::from_index(raw)).is_some()
            }) {
                return Err(self.error(file, node, super::autotraits::MEMBERS));
            }
        }
        // A negative impl is never unsafe, whatever its trait's safety
        // (rustc E0198); a positive one matches its trait's (E0199/E0200).
        // A `#[may_dangle]` parameter makes a safe trait's impl unsafe
        // (rustc's `dropck_eyepatch`, E0569: alloc's `Drop` impls).
        let eyepatch = is_unsafe && !trait_unsafe && !negative && self.has_may_dangle(file, &item);
        if if negative {
            is_unsafe
        } else {
            is_unsafe != trait_unsafe && !eyepatch
        } {
            return Err(self.error(file, node, SAFETY));
        }
        if builtin.is_some() {
            self.check_auto_impl_syntax(file, node, path, &item)?;
        }
        let (frame, template, tref, (uses, of_target)) =
            self.impl_header(self_def, (file, path, target), &item, trait_def)?;
        if builtin.is_some() {
            self.check_auto_impl_target(file, node, tref)?;
        }
        // An object implements its principal and supertraits itself
        // (rustc E0371, by trait identity whatever the arguments).
        if let Some(&target) = self.out.types.list(tref.targs).first()
            && let TyKind::Dynamic { shape, .. } = self.out.types.kind(target)
        {
            let principal = self.out.types.dyn_shape(shape).principal;
            if principal != NONE && self.written_super_closure(principal).contains(&trait_def) {
                return Err(self.error(file, node, OBJECT_IMPLEMENTS));
            }
        }
        // Only an impl without type or const parameters interns its
        // erased target here (`independent-selections/mixed-arguments`:
        // `impl<'a, T: 'a, const N: usize> A<'a, T, N> for R<'a>`
        // interns `R<'static>` at its first use).
        if self.params_of(self_def).is_empty() {
            self.intern_erased_target(tref.targs);
        }
        // The header's aggregate uses are well formed under the impl's
        // predicates (checked once every predicate is recorded).
        // What one nested in the target or in the trait's arguments needs
        // of a trait is due at that type, as rustc reports it; the
        // target's own application's at the impl.
        for (at, u) in uses.iter().enumerate() {
            let due = match at < of_target {
                true if self.applies(template, u) => node,
                true => target,
                false => path,
            };
            self.obligation_at(self_def, file, (node, due), u)?;
        }
        // Checked again once every aggregate's fields are complete.
        let nominal = self.pending_nominal(&uses);
        if !nominal.is_empty() {
            self.signature_sizes.push(super::sizecheck::SignatureSizes {
                def: self_def,
                file,
                node: node.index(),
                required: true,
                item: false,
                types: Box::new([]),
                nominal,
            });
        }
        // Every impl type and const parameter appears in the header.
        let mut used = FxMap::default();
        for &t in self.out.types.list(tref.targs).to_vec().iter() {
            self.params_in(t, &mut used);
        }
        // A parameter an associated equality's value names may be
        // constrained once the impl's predicates are lowered.
        if self
            .params_of(self_def)
            .iter()
            .any(|p| !used.contains_key(&p.def))
            && !self.has_bounds(file, &item)
        {
            let message = match builtin {
                Some(_) => super::autotraits::UNCONSTRAINED_TARGET,
                None => UNCONSTRAINED,
            };
            return Err(self.error(file, node, message));
        }
        self.out.traits.selfs.insert(
            self_def,
            SelfInfo {
                template,
                count: frame.count,
            },
        );
        {
            let imp = &mut self.out.traits.impls[at as usize];
            imp.tref = tref;
            imp.lifetimes = frame.count;
        }
        let impl_frame = ImplFrame {
            lifetimes: frame.lifetimes.clone(),
            count: frame.count,
            self_def,
            item,
        };
        self.impl_frames.insert(self_def, impl_frame);
        Ok(())
    }

    /// A trait impl's predicates and member mapping, once every member's
    /// signature is elaborated.
    fn check_trait_impl(&mut self, at: u32) -> TResult<()> {
        let self_def = self.out.traits.impls[at as usize].self_def;
        let (file, _, item) = self.item_of(self_def);
        let ItemKind::Impl {
            trait_path: Some(path),
            ..
        } = item.kind
        else {
            unreachable!("a trait impl item");
        };
        let trait_def = self
            .reference(file, path, Ns::Type)
            .expect("a resolved trait");
        let frame = self.impl_frames[&self_def].clone();
        let members = self.impl_members(at);
        // An impl an early evaluation made ready keeps its predicates,
        // constants and index entries (readiness).
        let early = self.ready.impls.contains_key(&at);
        if !early {
            let (done, range) = self.item_bounds(file, &item, &frame.lifetimes);
            done?;
            self.out.traits.pred_range.insert(self_def, range);
        }
        self.check_constrained(at)?;
        self.check_header_projections(at, self_def)?;
        self.map_assoc(at, trait_def, false)?;
        self.check_definition_lifetimes(at)?;
        self.impl_probes(at);
        self.impl_bound_views(at);
        if !members.is_empty() {
            self.impl_contracts(at);
        }
        if self.types_view {
            let next = match self.source_core() {
                true => self.source_header_forms(at),
                false => 0,
            };
            self.bound_equality_forms(at, next);
        }
        self.map_members(at, trait_def, &members)?;
        if !early {
            self.map_consts(at, trait_def)?;
            self.settle_header(at, false)?;
            self.index_impl(at, trait_def);
        }
        Ok(())
    }

    /// A source core's types view interns trait impl `at`'s header under
    /// its lifetimes as fresh regions `region:1..`, then erased, before
    /// its members' conformance forms (`&'1 T`, `&'static T` for `impl<T>
    /// Tr for &T`; an ordinary crate's impls intern neither), each after
    /// its aggregate type arguments (coroutine typing: `&'1 mut T`,
    /// `&'static mut T`, `Pin<&'1 mut T>`). The count of fresh regions
    /// taken.
    fn source_header_forms(&mut self, at: u32) -> u32 {
        let (tref, count) = {
            let i = &self.out.traits.impls[at as usize];
            (i.tref, i.lifetimes)
        };
        if count == 0 {
            return 0;
        }
        let fresh: Vec<super::ty::Region> = (1..=count).map(super::ty::Region::var).collect();
        let items: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        for &t in &items {
            self.aggregate_argument_forms(t, &fresh);
        }
        for &t in &items {
            let s = super::ty::Subst {
                regions: Some(&fresh),
                types: &[],
            };
            self.out.types.subst(t, s);
        }
        for &t in &items {
            self.out.types.static_regions(t);
        }
        // Each direct supertrait's proof of the header's `Self` selects an
        // impl whose header interns at the next fresh regions (`impl<T>
        // Copy for &T` interns `<&T as Clone>`'s `&'2 T`).
        let (Some(&self_ty), trait_def) = (items.first(), tref.def) else {
            return count;
        };
        let (a, b) = self
            .out
            .traits
            .supers
            .get(&trait_def)
            .copied()
            .unwrap_or((0, 0));
        let supers: Vec<u32> = self.out.traits.preds[a as usize..b as usize]
            .iter()
            .map(|p| p.tref.def)
            .collect();
        let mut next = count;
        for sup in supers {
            let candidates = self.out.traits.candidates(&self.out.types, sup, self_ty);
            let [c] = candidates.as_slice() else {
                continue;
            };
            let (header, lifetimes) = {
                let i = &self.out.traits.impls[*c as usize];
                (i.tref, i.lifetimes)
            };
            if lifetimes == 0 {
                continue;
            }
            let fresh: Vec<Region> = (next + 1..=next + lifetimes).map(Region::var).collect();
            next += lifetimes;
            let header_items: Vec<TyId> = self.out.types.list(header.targs).to_vec();
            for t in header_items {
                let s = super::ty::Subst {
                    regions: Some(&fresh),
                    types: &[],
                };
                self.out.types.subst(t, s);
            }
        }
        next
    }

    /// Settles the impl headers whose projections select impls indexed
    /// after them, moving them to their head's index entry.
    fn settle_headers(&mut self) -> TResult<()> {
        // A header's trait arguments too (no index entry moves).
        for at in 0..self.out.traits.impls.len() as u32 {
            let targs = self.out.traits.impls[at as usize].tref.targs;
            let rest = self.out.types.list(targs).get(1..).unwrap_or_default();
            if rest.iter().any(|&t| self.out.types.has_projections(t)) && !self.is_library_impl(at)
            {
                self.settle_header(at, false)?;
            }
        }
        let pending: Vec<(u32, Vec<u32>)> = self
            .out
            .traits
            .blanket
            .iter()
            .map(|(&t, v)| (t, v.clone()))
            .collect();
        for (trait_def, impls) in pending {
            for at in impls {
                let self_ty = self
                    .out
                    .types
                    .list(self.out.traits.impls[at as usize].tref.targs)[0];
                if !self.out.types.has_projections(self_ty) || !self.settle_header(at, false)? {
                    continue;
                }
                let self_ty = self
                    .out
                    .types
                    .list(self.out.traits.impls[at as usize].tref.targs)[0];
                if head_key(&self.out.types, self_ty).is_some() {
                    if let Some(list) = self.out.traits.blanket.get_mut(&trait_def) {
                        list.retain(|&i| i != at);
                    }
                    self.out
                        .traits
                        .index_head(&self.out.types, trait_def, at, self_ty);
                }
            }
        }
        Ok(())
    }

    /// Indexes library impl `at` once: an imported one when it is stated,
    /// so that an early evaluation selects it.
    pub(super) fn index_library_impl(&mut self, at: u32) {
        if self.ready.impls.insert(at, ()).is_none() {
            let trait_def = self.out.traits.impls[at as usize].tref.def;
            self.index_impl(at, trait_def);
        }
    }

    /// Indexes trait impl `at` by trait and `Self` head; a negative impl
    /// is no impl of its trait.
    pub(super) fn index_impl(&mut self, at: u32, trait_def: u32) {
        if self.out.traits.reserved.contains_key(&at) {
            self.out
                .traits
                .reserved_of
                .entry(trait_def)
                .or_default()
                .push(at);
            return;
        }
        if !self.out.traits.negative.contains_key(&at) {
            let impls = self.out.traits.by_trait.entry(trait_def).or_default();
            super::traits::insert_sorted(impls, at);
        }
        let self_ty = self
            .out
            .types
            .list(self.out.traits.impls[at as usize].tref.targs)[0];
        self.out
            .traits
            .index_head(&self.out.types, trait_def, at, self_ty);
    }

    /// Whether impl `item` writes a bound (on a parameter or in its
    /// where-clause), where an associated equality may appear.
    pub(super) fn has_bounds(&self, file: u32, item: &crate::syntax::Item) -> bool {
        let ast = &self.k.files[file as usize].ast;
        item.where_clause != ListId::EMPTY
            || ast.list(item.generics).iter().any(|&raw| {
                matches!(ast.node(NodeId::from_index(raw)).kind, Kind::Generic(id) if ast.generic(id).bounds != ListId::EMPTY)
            })
    }

    /// Rejects trait impl `at` when a type or const parameter is not
    /// constrained by its trait application or by the value of an
    /// associated equality among its predicates whose projection inputs are
    /// constrained (rustc's `setup_constraining_predicates` fixed point; a
    /// projection's parameters constrain nothing).
    fn check_constrained(&mut self, at: u32) -> TResult<()> {
        let imp = &self.out.traits.impls[at as usize];
        let (self_def, tref) = (imp.self_def, imp.tref);
        let mut known = Constrained::default();
        for &t in self.out.types.list(tref.targs) {
            self.params_in(t, &mut known.params);
        }
        if self.constrains_params(self_def, &known) {
            return Ok(());
        }
        self.constrain_header(tref, &mut known);
        let equalities = self.impl_equalities(at);
        self.constrain_by_equalities(&mut known, &equalities);
        if !self.constrains_params(self_def, &known) {
            let (file, node, _) = self.item_of(self_def);
            return Err(self.error(file, node, UNCONSTRAINED));
        }
        Ok(())
    }

    /// Whether `known` has every type and const parameter of `def`.
    pub(super) fn constrains_params(&self, def: u32, known: &Constrained) -> bool {
        (self.params_of(def).iter()).all(|p| known.params.contains_key(&p.def))
    }

    /// Adds to `known` the lifetimes that an impl's trait application `tref`
    /// names.
    pub(super) fn constrain_header(&self, tref: TraitRef, known: &mut Constrained) {
        let types = &self.out.types;
        for &t in types.list(tref.targs) {
            free_regions_at(types, t, 0, &mut known.regions);
        }
        known.regions.extend(own_regions(types, tref.args));
    }

    /// What the predicates of trait impl `at` equate, the outputs of its
    /// callable bounds too.
    pub(super) fn impl_equalities(&mut self, at: u32) -> Vec<Equated> {
        let imp = &self.out.traits.impls[at as usize];
        let (self_def, tref) = (imp.self_def, imp.tref);
        // One projecting out of the impl's own trait application
        // constrains nothing (rustc's "sneaky attempt" case: `impl<I, U>
        // It for Flat<I> where Flat<I>: It<Item = U>` leaves `U` free).
        let traits = &self.out.traits;
        let types = &self.out.types;
        let own = |p: &TraitRef| {
            let owner = traits.decls[traits.assoc_of[&p.def] as usize].def;
            let items = types.list(p.targs);
            owner == tref.def
                && p.args == tref.args
                && items[..items.len().saturating_sub(1)] == *types.list(tref.targs)
        };
        let mut equalities: Vec<Equated> = (traits.preds_of(self_def).iter())
            .map(|p| p.tref)
            .filter(|p| traits.is_equality(p.def) && !own(p))
            .map(|p| Equated::of(types, p))
            .collect();
        equalities.extend(self.callable_equalities(self_def));
        equalities
    }

    /// Each callable bound of impl `self_def` as its `FnOnce::Output`
    /// equality over the subject and inputs (`impl<B, F: FnMut(u8) ->
    /// B>`), with the lifetimes its inputs name under the signature's
    /// binder.
    pub(super) fn callable_equalities(&mut self, self_def: u32) -> Vec<Equated> {
        let mut out = Vec::new();
        for c in self.callables.get(&self_def).cloned().unwrap_or_default() {
            if let TyKind::Function { params, result, .. } = self.out.types.kind(c.sig) {
                let mut items = vec![c.subject];
                items.extend_from_slice(self.out.types.list(params));
                let mut regions = Vec::new();
                for &t in &items[1..] {
                    free_regions_at(&self.out.types, t, 1, &mut regions);
                }
                items.push(result);
                out.push(Equated {
                    items: self.out.types.intern_list(&items),
                    regions,
                    depth: 1,
                });
            }
        }
        out
    }

    /// Extends `known` to the fixed point of `equalities`: what a value
    /// names outside its projections is constrained once its inputs'
    /// parameters and lifetimes are (rustc's
    /// `setup_constraining_predicates`): `T: Iterator<Item = &'a U>`
    /// constrains `'a` and `U`.
    pub(super) fn constrain_by_equalities(&self, known: &mut Constrained, equalities: &[Equated]) {
        let types = &self.out.types;
        let mut open: Vec<&Equated> = equalities.iter().collect();
        let mut stack = Vec::new();
        loop {
            let before = open.len();
            open.retain(|equated| {
                let Some((&value, inputs)) = types.list(equated.items).split_last() else {
                    return false;
                };
                let mut ready = equated.regions.iter().all(|k| known.regions.contains(k));
                stack.clear();
                stack.extend_from_slice(inputs);
                while ready && let Some(t) = stack.pop() {
                    if let TyKind::Param { def, .. } | TyKind::ConstParam { def, .. } =
                        types.kind(t)
                    {
                        ready = known.params.contains_key(&def);
                    }
                    types.parts(t, &mut stack);
                }
                if ready {
                    self.params_in(value, &mut known.params);
                    constraining_regions(types, value, equated.depth, &mut known.regions);
                }
                !ready
            });
            if open.len() == before {
                return;
            }
        }
    }

    /// Whether use `u` is `ty` itself, not one nested in it.
    fn applies(&self, ty: TyId, u: &super::elab::NominalUse) -> bool {
        let types = &self.out.types;
        let TyKind::Adt { def, args, targs } = types.kind(ty) else {
            return false;
        };
        let regions = types.list(args).iter().map(|&raw| Region::from_raw(raw));
        def == u.def && types.list(targs) == u.targs && regions.eq(u.regions.iter().copied())
    }

    /// Lowers an impl's target and trait application in its frame.
    fn impl_header(
        &mut self,
        self_def: u32,
        (file, path, target): (u32, NodeId, NodeId),
        item: &crate::syntax::Item,
        trait_def: u32,
    ) -> TResult<(super::drops::TargetFrame, TyId, TraitRef, HeaderUses)> {
        let lifetimes = self.lifetime_params(file, item.generics)?;
        let mut nodes = Vec::new();
        let (template, tref, mut lifetimes, count, uses) = {
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.nominal = Some(Vec::new());
            lower.push_impl_frame(lifetimes);
            let t = self.lower(&mut lower, target)?;
            let of_target = lower.nominal.as_ref().map_or(0, Vec::len);
            // The trait's arguments may name `Self`, the target in this
            // frame (core's `impl PartialEq<&Self> for CStr`).
            lower.impl_self = t.as_canon().map(|t| (self_def, t));
            let tref = self.trait_ref(&mut lower, path, trait_def, t)?;
            let (lifetimes, count) = lower.pop_frame();
            (
                t.0,
                tref,
                lifetimes,
                count,
                (lower.nominal.take().unwrap_or_default(), of_target),
            )
        };
        self.record_nodes(file, &nodes);
        let mut next = count;
        for slot in &mut lifetimes {
            if slot.1 == NONE {
                slot.1 = next;
                next += 1;
            }
        }
        Ok((
            super::drops::TargetFrame {
                lifetimes,
                count: next,
                uses: Vec::new(),
            },
            template,
            tref,
            uses,
        ))
    }

    /// Maps each trait member to the impl member of its name, checking
    /// the impl's members against the trait's.
    fn map_members(&mut self, at: u32, trait_def: u32, members: &[u32]) -> TResult<()> {
        let t = self.out.traits.of_def[&trait_def];
        let trait_members = self.out.traits.decls[t as usize].members.clone();
        let mut by_name: FxMap<u32, u32> = FxMap::default();
        for &m in &trait_members {
            by_name.insert(self.k.defs[m as usize].name.0, m);
        }
        // A final member's override is reported after every member's
        // name is found ([`super::finals`]).
        if trait_members.iter().any(|&m| self.is_final_member(m)) {
            if let Some(&method) = members
                .iter()
                .find(|&&method| !by_name.contains_key(&self.k.defs[method as usize].name.0))
            {
                let (file, node, _) = self.item_of(method);
                return Err(self.error(file, node, NOT_MEMBER));
            }
            self.check_final_overrides(&by_name, members)?;
        }
        let mut chosen: FxMap<u32, u32> = FxMap::default();
        for &method in members {
            let name = self.k.defs[method as usize].name.0;
            let Some(&declared) = by_name.get(&name) else {
                let (file, node, _) = self.item_of(method);
                return Err(self.error(file, node, NOT_MEMBER));
            };
            self.check_conformance(declared, method)?;
            let tref = self.out.traits.impls[at as usize].tref;
            self.conform_signature(declared, method, tref)?;
            chosen.insert(declared, method);
        }
        let mut mapped = Vec::with_capacity(trait_members.len());
        for &m in &trait_members {
            match chosen.get(&m) {
                Some(&own) => mapped.push((m, own)),
                // A negative impl defines nothing (core's `impl<T:
                // PointeeSized> !Clone for &mut T {}`).
                None if self.has_body(m) || self.out.traits.negative.contains_key(&at) => {
                    mapped.push((m, NONE))
                }
                // A specializing impl's may be its ancestor's.
                None if self.defer_missing(
                    at,
                    m,
                    super::specialize::Item::Member,
                    MISSING_METHOD,
                ) =>
                {
                    mapped.push((m, NONE))
                }
                None => return Err(self.missing_error(at, MISSING_METHOD)),
            }
        }
        self.out.traits.impls[at as usize].members = mapped;
        Ok(())
    }

    /// The impl member's shape against the trait member's: receiver
    /// presence, own generic arity, parameter count.
    fn check_conformance(&mut self, declared: u32, own: u32) -> TResult<()> {
        if self.is_library_trait_member(declared) {
            return self.check_library_conformance(declared, own);
        }
        let (file, node, item) = self.item_of(own);
        let (dfile, _, ditem) = self.item_of(declared);
        let (ItemKind::Function(sig), ItemKind::Function(dsig)) = (item.kind, ditem.kind) else {
            return Ok(());
        };
        let ast = &self.k.files[file as usize].ast;
        let dast = &self.k.files[dfile as usize].ast;
        let has_self = |ast: &crate::syntax::Ast, cx: &Self, f: u32, params: ListId| {
            ast.list(params)
                .first()
                .is_some_and(|&p| match ast.node(NodeId::from_index(p)).kind {
                    Kind::Parameter { pat, .. } => {
                        super::drops::receiver_binding(ast, NodeId::from_index(p)).is_some()
                            || cx.is_self_binding(f, pat)
                    }
                    _ => false,
                })
        };
        if has_self(ast, self, file, sig.params) != has_self(dast, self, dfile, dsig.params) {
            return Err(self.error(file, node, RECEIVER_PRESENCE));
        }
        let own_count = self.own_param_count(own);
        let declared_count = self.own_param_count(declared);
        if own_count != declared_count {
            return Err(self.error(file, node, ARITY));
        }
        if ast.list(sig.params).len() != dast.list(dsig.params).len() {
            return Err(self.error(file, node, INCOMPATIBLE));
        }
        // Each own parameter is synthetic exactly when its trait's is
        // (rustc E0643; `anonymous-inputs/trait-method-mismatch`).
        let (own_params, declared_params) = (self.params_of(own), self.params_of(declared));
        let (a, b) = (
            own_params.len() - own_count,
            declared_params.len() - declared_count,
        );
        let disagree = own_params[a..]
            .iter()
            .zip(&declared_params[b..])
            .any(|(x, y)| self.is_synthetic(x) != self.is_synthetic(y));
        if disagree {
            return Err(self.error(file, node, ANONYMOUS));
        }
        Ok(())
    }
}
