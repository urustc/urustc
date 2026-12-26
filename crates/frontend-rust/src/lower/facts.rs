//! What a source graph's procedures state of their pointer parameters
//! ([`crate::lowered::ParamFact`]), so that the backend may keep a value it
//! loaded across a store it cannot see through and build a result where
//! it is wanted.
//!
//! - The pointer an aggregate result is written through is the callee's
//!   alone until it returns: every call passes a slot no other operand
//!   and no live reference names ([`super::func`]). The slot holds the
//!   result and nothing else, never a part of a larger object: the
//!   backend takes the call to write all of it.
//! - The object an aggregate argument passes the address of is the
//!   callee's: a copy, or the place it is moved out of
//!   ([`super::direct`]).
//! - `&mut T` is unaliased when `T` is `Unpin` (a pinned value may refer
//!   to itself), and `&T` and such an `&mut T` point to `T`'s bytes while
//!   the callee runs, `&T` when `T` has no interior mutability (another
//!   owner may free a `&T` whose reference count it holds). These are the
//!   conditions rustc states the same to LLVM under.
//!
//! A reference, and what holds one, is never null: a procedure that
//! returns one states it, and so does the payload of an enum whose other
//! variant is null as the enum is made (`Some(&x)`), where the test for
//! that variant looks. An iterator over a slice then has no test of each
//! element's address.
//!
//! `T` is taken to be `Unpin` by its structure: no part of it by value has
//! a negative impl of `Unpin` or `UnsafeUnpin` anywhere in the crate graph
//! (`PhantomPinned`, `UnsafePinned`), is a generated body or is unsized; a
//! pointer is `Unpin` whatever it points to. An impl that states a type
//! with a `PhantomPinned` to be `Unpin` does not make it so: its author
//! asked for aliases.

use super::Lower;
use super::aggr::Repr;
use crate::configuration::Platform;
use crate::lowered::{Inst, Operand, ParamFact, Sym, Ty};
use crate::metadata::{Decl, LANG_ROLE, index::NO_HEAD, section};
use crate::names::FxMap;
use crate::types::traits::Lang;
use crate::types::ty::{TyId, TyKind};

/// How deep a type's parts are looked at.
const DEPTH: u32 = 32;

/// The nominal types with a negative impl of `Unpin` or `UnsafeUnpin`, or
/// `None` when any type may have one.
pub(super) type Pinned = Option<FxMap<u32, ()>>;

impl Lower<'_> {
    /// The parameter an aggregate result of type `t` is written through.
    pub(super) fn push_result(&mut self, t: TyId) {
        let bytes = self.typed.layouts.get(t).size;
        if !self.whole_graph() || !self.rich_lowering() || bytes == 0 {
            return self.push_result_place();
        }
        self.state(ParamFact::Result(bytes));
        self.p.types.push(Ty::Ptr);
    }

    /// The parameter an aggregate result is written through, where nothing
    /// more is stated of it. AArch64 passes it in a register of its own, so
    /// that every signature there has to say which parameter it is.
    pub(super) fn push_result_place(&mut self) {
        if self.platform == Platform::AArch64Linux {
            let at = self.p.types.len() as u32;
            self.p.param_facts.push((at, ParamFact::Place));
        }
        self.p.types.push(Ty::Ptr);
    }

    /// States what the next parameter, of type `t` and held as `repr`,
    /// points to.
    pub(super) fn state_param(&mut self, t: TyId, repr: Repr) {
        if !self.rich_lowering() {
            return;
        }
        let fact = match repr {
            Repr::Obj {
                size, abi: None, ..
            } if self.whole_graph() => ParamFact::Unaliased(size),
            Repr::Scalar(Ty::Ptr) => match self.typed.types.kind(t) {
                TyKind::Reference {
                    referent, mutable, ..
                } => {
                    let layout = *self.typed.layouts.get(referent);
                    match mutable {
                        true if self.moves_freely(referent, 0) => ParamFact::Unaliased(layout.size),
                        false if !layout.interior_mutable() => ParamFact::Readable(layout.size),
                        _ => return,
                    }
                }
                _ => return,
            },
            _ => return,
        };
        self.state(fact);
    }

    /// States `fact` of the next parameter.
    fn state(&mut self, fact: ParamFact) {
        if self.rich_lowering() && fact.bytes() != 0 {
            let at = self.p.types.len() as u32;
            self.p.param_facts.push((at, fact));
        }
    }

    /// States that procedure `sym` returns no null pointer, if its result
    /// type `t` says so.
    pub(super) fn state_result(&mut self, sym: Sym, t: TyId, ret: Option<Ty>) {
        if ret == Some(Ty::Ptr) && self.rich_lowering() && self.points(t, 0) {
            self.p.nonnull_results.insert(sym, ());
        }
    }

    /// Pointer `a`, known not to be null.
    pub(super) fn not_null(&mut self, a: Operand) -> Operand {
        let dst = self.temp();
        self.emit(Inst::NonNull { dst, a });
        Operand::Temp(dst)
    }

    /// Whether a value of type `t` holds a pointer that is not null at
    /// byte `offset`, in whichever variant it is.
    pub(super) fn points(&self, t: TyId, offset: u64) -> bool {
        let types = &self.typed.types;
        let layouts = &self.typed.layouts;
        let within = |fields: &[TyId]| {
            (fields.iter().enumerate()).any(|(at, &f)| {
                (offset.checked_sub(layouts.offset(t, at as u32)))
                    .is_some_and(|rest| rest < layouts.get(f).size && self.points(f, rest))
            })
        };
        match types.kind(t) {
            TyKind::Reference { .. } | TyKind::Function { .. } => offset == 0,
            TyKind::Pattern { base, .. } => {
                offset == 0
                    && matches!(types.kind(base), TyKind::Pointer { .. })
                    && layouts.niches.contains_key(&t)
            }
            TyKind::Tuple(items) => within(types.list(items)),
            TyKind::Adt { .. } => {
                let adts = &self.typed.adts;
                match adts.of_ty(types, t).map(|adt| adts.adts[adt as usize]) {
                    Some(a) if !a.is_enum && !a.is_union => {
                        let fields = adts.variant_fields(a.first).iter().map(|f| f.ty);
                        within(&fields.collect::<Vec<_>>())
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    /// The types that the crate graph's impls pin. The imported impls are
    /// read from their crates' tables: a client states an impl only once
    /// something asks for its trait, and nothing need ask for `Unpin`.
    fn pinned(&self) -> Pinned {
        let traits = &self.typed.traits;
        let types = &self.typed.types;
        let imported = &self.k.imported;
        let unpin = (traits.lang_trait(Lang::Unpin))
            .or_else(|| imported.source_role(LANG_ROLE, "unpin"))?;
        let unsafe_unpin = imported.source_role(LANG_ROLE, "unsafe_unpin");
        let mut pinned = FxMap::default();
        for &at in traits.negative.keys() {
            let tref = traits.impls[at as usize].tref;
            if tref.def == unpin || Some(tref.def) == unsafe_unpin {
                match types.kind(types.list(tref.targs)[0]) {
                    TyKind::Adt { def, .. } => pinned.insert(def, ()),
                    // No object is held by value.
                    TyKind::Dynamic { .. } => None,
                    _ => return None,
                };
            }
        }
        for def in [Some(unpin), unsafe_unpin].into_iter().flatten() {
            let Some((home, ordinal)) = imported.origin(def) else {
                continue;
            };
            for (c, artifact) in (0..).zip(&imported.graph.crates) {
                let Some(krate) = imported
                    .crate_in(c, home)
                    .filter(|_| artifact.source.is_some())
                else {
                    continue;
                };
                let impls = artifact.impls_by(section::IMPLS_BY_TRAIT, krate, ordinal);
                for row in impls {
                    let (head_krate, head) = row.other;
                    if !matches!(
                        artifact.decl(row.ordinal),
                        Decl::Impl { negative: true, .. }
                    ) {
                        continue;
                    }
                    if head_krate == NO_HEAD {
                        return None;
                    }
                    pinned.insert(imported.def_in(c, head_krate, head), ());
                }
            }
        }
        Some(pinned)
    }

    /// Whether `t` is `Unpin` by its structure.
    fn moves_freely(&self, t: TyId, depth: u32) -> bool {
        if let Some(&known) = self.unpinned.borrow().get(&t) {
            return known;
        }
        if depth > DEPTH {
            return false;
        }
        let types = &self.typed.types;
        let all = |items: &[TyId]| items.iter().all(|&t| self.moves_freely(t, depth + 1));
        let free = match types.kind(t) {
            TyKind::Prim(_)
            | TyKind::Never
            | TyKind::Pointer { .. }
            | TyKind::Reference { .. }
            | TyKind::Function { .. }
            | TyKind::FnItem { .. } => return true,
            TyKind::Pattern { base, .. } => self.moves_freely(base, depth + 1),
            TyKind::Tuple(items) => all(types.list(items)),
            // (`PhantomData<[T]>` stands for a slice's elements.)
            TyKind::Array { elem, .. } | TyKind::Slice(elem) => self.moves_freely(elem, depth + 1),
            TyKind::Closure { id, targs, .. } if types.generated(t).is_none() => {
                types.closure_env(id, targs).is_some_and(all)
            }
            TyKind::Adt { def, targs, .. } => {
                let adts = &self.typed.adts;
                let pinned = self.pinned.get_or_init(|| self.pinned());
                (pinned.as_ref()).is_some_and(|pinned| !pinned.contains_key(&def))
                    && match adts.of_ty(types, t).map(|adt| adts.adts[adt as usize]) {
                        _ if def == adts.phantom_data => all(types.list(targs)),
                        Some(a) => (a.first..a.first + a.count).all(|v| {
                            (adts.variant_fields(v).iter())
                                .all(|f| self.moves_freely(f.ty, depth + 1))
                        }),
                        None => false,
                    }
            }
            _ => false,
        };
        self.unpinned.borrow_mut().insert(t, free);
        free
    }
}
