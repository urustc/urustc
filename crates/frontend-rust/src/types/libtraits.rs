//! The library operator traits (PA26): `ops`'s arithmetic, bitwise and
//! shift traits, `Neg`, `Not`, the compound assignment traits, `Index`
//! and `IndexMut`, which PA6 publishes at their first lookup without
//! syntax ([`crate::names::library::OP_TRAITS`]).
//!
//! Each is a trait declaration as a source trait's, stated here instead
//! of elaborated from syntax: its `Self` (the definition after the trait)
//! and `Rhs` (defaulting to `Self`) parameters, its `Output` declaration
//! (a formal projection) and its method's signature:
//!
//! - `Add<Rhs = Self>`: `fn add(self, rhs: Rhs) -> Self::Output`, and so
//!   `Sub`, `Mul`, `Div`, `Rem`, `BitAnd`, `BitOr`, `BitXor`, `Shl` and
//!   `Shr`;
//! - `Neg` and `Not`: `fn neg(self) -> Self::Output`;
//! - `AddAssign<Rhs = Self>`: `fn add_assign(&mut self, rhs: Rhs)`;
//! - `Index<Rhs>`: `fn index(&self, index: Rhs) -> &Self::Output`;
//! - `IndexMut<Rhs>: Index<Rhs>`: `fn index_mut(&mut self, index: Rhs)
//!   -> &mut <Self as Index<Rhs>>::Output`.
//!
//! A source impl of one is checked, selected and normalized as any trait
//! impl (PA19, PA20), and its members found by the same qualified,
//! lexical and bound lookups. The library's own implementations for the
//! primitives are rules ([`Cx::primitive_op_impl`]): a goal or projection
//! whose `Self` is a primitive decides by them; an instance of the
//! trait's method over primitives is lowered as the builtin operator
//! ([`crate::lower`]'s library procedures, the reference's instance of
//! the trait method).

use super::generics::ParamDecl;
use super::traits::{TraitDecl, TraitPred, TraitRef};
use super::ty::{self, List, Region, TyId, TyKind};
use super::{Cx, LifetimeParam};
use crate::names::NONE;
use crate::names::library::{LibTrait, LibTraitKind, OP_INDEX, OP_INDEX_MUT, OP_NEG, OP_NOT};

/// A marker default node: the parameter defaults to `Self`, whose
/// lowered template [`Cx::declare_library_trait`] states.
const STATED_DEFAULT: u32 = 0;

impl Cx<'_> {
    /// The published library trait `def`, if it is one.
    pub fn library_trait(&self, def: u32) -> Option<LibTrait> {
        if let Some(t) = self.k.library.lib_trait_of(def) {
            return Some(t);
        }
        // A typed comparison trait ([`super::cmplib`]): named, or typed
        // at its first use.
        let lib = &self.k.library;
        let bit = lib.cmp_trait_bit(def)?;
        let named = super::cmplib::with_supers(lib.cmp_named) & bit != 0;
        (named || self.out.library_traits.contains_key(&def))
            .then(|| lib.cmp_trait(bit))
            .flatten()
    }

    /// Whether `def` is a published library trait's method.
    pub fn is_library_trait_member(&self, def: u32) -> bool {
        self.out.traits.member_of.get(&def).is_some_and(|&t| {
            let d = &self.k.defs[self.out.traits.decls[t as usize].def as usize];
            d.file == NONE
        })
    }

    /// Registers published library trait `t` as a trait declaration with
    /// its method and `Output` (called in definition order).
    pub(super) fn find_library_trait(&mut self, t: LibTrait) {
        self.out.library_traits.insert(t.def, t);
        let traits = &mut self.out.traits;
        let at = traits.decls.len() as u32;
        traits.of_def.insert(t.def, at);
        traits.of_self.insert(t.self_def, at);
        traits.decls.push(TraitDecl {
            def: t.def,
            self_def: t.self_def,
            self_term: NONE,
            members: vec![t.method],
            assoc: if t.output != NONE {
                vec![t.output]
            } else {
                Vec::new()
            },
            consts: Vec::new(),
            lifetimes: 0,
            checked: true,
            auto: false,
            lang: None,
        });
        let name = self.k.defs[t.method as usize].name.0;
        traits.member_of.insert(t.method, at);
        traits.member_named.entry((t.def, name)).or_insert(t.method);
        traits
            .members_by_name
            .entry(name)
            .or_default()
            .push(t.method);
        if t.output != NONE {
            let name = self.k.defs[t.output as usize].name.0;
            traits.assoc_of.insert(t.output, at);
            traits.assoc_named.entry((t.def, name)).or_insert(t.output);
        }
    }

    /// The `Self` parameter of library trait `t` (unsized, as a trait's
    /// `Self` without a `Sized` supertrait).
    pub(super) fn library_self(&mut self, t: LibTrait) -> ParamDecl {
        // `Clone: Sized`.
        let term = self
            .out
            .types
            .param(t.self_def, 0, t.kind == LibTraitKind::Clone);
        self.out.param_terms.insert(t.self_def, term);
        ParamDecl {
            def: t.self_def,
            term,
            ty: NONE,
            node: NONE,
            default: NONE,
        }
    }

    /// States library trait `t`'s parameters (`Self`, then `Rhs`
    /// defaulting to `Self`), `Output` declaration, supertrait and
    /// method signature.
    pub(super) fn declare_library_trait(&mut self, t: LibTrait, own: ParamDecl) {
        let first = self.out.params.len() as u32;
        let self_term = own.term;
        self.out.params.push(own);
        self.out.param_defaults.push(NONE);
        let mut terms = vec![self_term];
        if t.rhs != NONE {
            // `Index<Idx: ?Sized>` has no default; the others' `Rhs` is
            // `Self`.
            let defaulted = !matches!(t.kind, LibTraitKind::Op(OP_INDEX | OP_INDEX_MUT));
            let term = self.out.types.param(t.rhs, 1, defaulted);
            self.out.param_terms.insert(t.rhs, term);
            self.out.params.push(ParamDecl {
                def: t.rhs,
                term,
                ty: NONE,
                node: NONE,
                default: if defaulted { STATED_DEFAULT } else { NONE },
            });
            self.out
                .param_defaults
                .push(if defaulted { self_term } else { NONE });
            terms.push(term);
        }
        let end = self.out.params.len() as u32;
        self.out.generics.entry(t.def).or_default().params = (first, end);
        self.out.traits.selfs.insert(
            t.self_def,
            super::drops::SelfInfo {
                template: self_term,
                count: 0,
            },
        );
        let targs = self.out.types.intern_list(&terms);
        // Its `Output`: the formal projection over its parameters.
        let projection = |cx: &mut Self, output: u32, owner: u32| {
            cx.out.types.intern(TyKind::Projection {
                def: output,
                owner,
                args: List::EMPTY,
                targs,
            })
        };
        if t.output != NONE {
            self.out.def_ty[t.output as usize] = projection(self, t.output, t.def);
            // `Index::Output: ?Sized` (`index-mut/unsized`: `[u8]`); the
            // others' `Output` is sized.
            let bits = if t.kind == LibTraitKind::Op(OP_INDEX) {
                0
            } else {
                super::generics::SIZED_BOUND
            };
            self.out.records.assoc_bits.insert(t.output, bits);
        }
        // `IndexMut`'s supertrait `Index<Rhs>`: one predicate.
        if t.kind == LibTraitKind::Op(OP_INDEX_MUT)
            && let Some(index) = self.k.library.op_trait(OP_INDEX)
        {
            let tref = TraitRef {
                def: index.def,
                args: List::EMPTY,
                targs,
            };
            let at = self.out.traits.push_pred(TraitPred {
                tref,
                file: NONE,
                node: NONE,
            });
            self.out.traits.supers.insert(t.def, (at, at + 1));
            self.out.traits.pred_range.insert(t.def, (at, at + 1));
        }
        // The method's own signature.
        let types = &mut self.out.types;
        let receiver = |types: &mut super::ty::Types, mutable: bool| {
            types.intern(TyKind::Reference {
                mutable,
                region: Region::bound(0, 0),
                referent: self_term,
            })
        };
        let (binders, params, result) = match t.kind {
            LibTraitKind::Assign(_) => (1, vec![receiver(types, true), terms[1]], ty::UNIT),
            LibTraitKind::Op(OP_NEG | OP_NOT) => (0, vec![self_term], NONE),
            LibTraitKind::Op(OP_INDEX) => (1, vec![receiver(types, false), terms[1]], NONE),
            LibTraitKind::Op(OP_INDEX_MUT) => (1, vec![receiver(types, true), terms[1]], NONE),
            LibTraitKind::Op(_) => (0, vec![self_term, terms[1]], NONE),
            LibTraitKind::Cmp(_) | LibTraitKind::Iter(_) | LibTraitKind::Clone => return,
        };
        let result = match t.kind {
            LibTraitKind::Op(OP_INDEX) | LibTraitKind::Op(OP_INDEX_MUT) => {
                let index = self
                    .k
                    .library
                    .op_trait(OP_INDEX)
                    .expect("published before IndexMut");
                let output = projection(self, index.output, index.def);
                self.out.types.intern(TyKind::Reference {
                    mutable: t.kind == LibTraitKind::Op(OP_INDEX_MUT),
                    region: Region::bound(0, 0),
                    referent: output,
                })
            }
            _ if result == NONE => projection(self, t.output, t.def),
            _ => result,
        };
        let types = &mut self.out.types;
        let params = types.intern_list(&params);
        let sig = types.intern(TyKind::Function {
            binders,
            is_unsafe: false,
            c_abi: super::ty::Conv::Rust,
            params,
            result,
        });
        self.out.def_ty[t.method as usize] = types.intern(TyKind::FnItem {
            def: t.method,
            sig,
            args: List::EMPTY,
            targs,
        });
        // The method's parameters are its trait's; its receiver lifetime
        // is late-bound.
        let at = self.out.params.len() as u32;
        for i in first..end {
            let p = self.out.params[i as usize];
            let default = self.out.param_defaults[i as usize];
            self.out.params.push(p);
            self.out.param_defaults.push(default);
        }
        let g = self.out.generics.entry(t.method).or_default();
        g.params = (at, at + (end - first));
        if binders == 1 {
            let lifetime = self.out.lifetimes.len() as u32;
            self.out.lifetimes.push(LifetimeParam {
                def: NONE,
                early: false,
            });
            self.out.generics.entry(t.method).or_default().lifetimes = (lifetime, lifetime + 1);
        }
    }

    /// [`Cx::check_conformance`] against library trait method `declared`
    /// (PA26): it has a receiver, no own parameters and its signature's
    /// parameter count.
    pub(super) fn check_library_conformance(
        &mut self,
        declared: u32,
        own: u32,
    ) -> super::TResult<()> {
        let (file, node, item) = self.item_of(own);
        let crate::syntax::ItemKind::Function(sig) = item.kind else {
            return Ok(());
        };
        let ast = &self.k.files[file as usize].ast;
        let has_self = ast.list(sig.params).first().is_some_and(|&p| {
            let p = crate::syntax::NodeId::from_index(p);
            match ast.node(p).kind {
                crate::syntax::Kind::Parameter { pat, .. } => {
                    super::drops::receiver_binding(ast, p).is_some()
                        || self.is_self_binding(file, pat)
                }
                _ => false,
            }
        });
        // An imported trait's member declares a receiver as its record
        // says (PA31); a library trait's does.
        let flags = self.imported_member_flags(declared);
        if has_self != flags.is_none_or(|f| f & crate::metadata::MEMBER_RECEIVER != 0) {
            return Err(self.error(file, node, super::traits::RECEIVER_PRESENCE));
        }
        let declared_count = if flags.is_some() {
            self.own_param_count(declared)
        } else {
            0
        };
        if self.own_param_count(own) != declared_count {
            return Err(self.error(file, node, super::traits::ARITY));
        }
        let count = match self.out.types.kind(self.out.def_ty[declared as usize]) {
            TyKind::FnItem { sig, .. } => match self.out.types.kind(sig) {
                TyKind::Function { params, .. } => self.out.types.list(params).len(),
                _ => 0,
            },
            _ => 0,
        };
        if ast.list(sig.params).len() != count {
            return Err(self.error(file, node, super::INCOMPATIBLE));
        }
        Ok(())
    }
}

/// The orphan class of an implementation input ([`Cx::check_library_orphan`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Orphan {
    Local,
    Uncovered,
    Foreign,
}

impl Cx<'_> {
    /// rustc's orphan rule for an impl of a library trait (RFC 2451,
    /// E0117 and E0210): its inputs, `Self` first, must name a local
    /// type (a crate aggregate or object, behind references, which are
    /// fundamental) before any uncovered type parameter (one behind
    /// references only). A tuple, array, primitive or library aggregate
    /// is not local whatever it holds (PA26 `primitive-assignment/
    /// orphan`, `tuple-local`, `library-wrapper`, `uncovered`). Its
    /// header is settled: a projection is its normal form
    /// (`projected-local`: `<() as Pick>::Out` for `Out = C`).
    pub(super) fn check_library_orphan(&mut self, at: u32) -> super::TResult<()> {
        let (self_def, tref) = {
            let i = &self.out.traits.impls[at as usize];
            (i.self_def, i.tref)
        };
        // An imported crate's trait is as foreign as the library's (PA31;
        // the reference reports its uncovered parameter as an orphan).
        let imported = self.library_trait(tref.def).is_none();
        if imported && !self.k.imported.contains(tref.def) {
            return Ok(());
        }
        let inputs = self.out.types.list(tref.targs).iter().copied();
        let message = match self.first_input(inputs) {
            Orphan::Local => return Ok(()),
            Orphan::Uncovered if !imported => UNCOVERED,
            _ => ORPHAN,
        };
        let (file, node, _) = self.item_of(self_def);
        Err(self.error(file, node, message))
    }

    /// The class of the first of a trait application's `inputs` that is
    /// local or uncovered, if one is.
    fn first_input(&self, inputs: impl Iterator<Item = TyId>) -> Orphan {
        inputs
            .map(|t| self.orphan_class(t))
            .find(|&class| class != Orphan::Foreign)
            .unwrap_or(Orphan::Foreign)
    }

    /// Whether the orphan rule lets the crate implement a foreign trait
    /// for `inputs`, so no other crate may.
    pub(super) fn local_header(&self, inputs: impl Iterator<Item = TyId>) -> bool {
        self.first_input(inputs) == Orphan::Local
    }

    /// Whether implementation input `t` is local, an uncovered parameter
    /// or neither.
    fn orphan_class(&self, mut t: TyId) -> Orphan {
        loop {
            match self.out.types.kind(t) {
                TyKind::Reference { referent, .. } => t = referent,
                // A `#[fundamental]` type (`Pin`, `Box`) is as local as
                // its first argument.
                TyKind::Adt { def, targs, .. } => match self.out.types.list(targs).first() {
                    Some(&inner) if self.k.imported.fundamental(def) => t = inner,
                    _ => return self.local_def(def),
                },
                TyKind::Dynamic { shape, .. } => {
                    return self.local_def(self.out.types.dyn_shape(shape).principal);
                }
                TyKind::Param { .. } => return Orphan::Uncovered,
                _ => return Orphan::Foreign,
            }
        }
    }

    fn local_def(&self, def: u32) -> Orphan {
        match def != NONE && self.k.defs[def as usize].file != NONE {
            true => Orphan::Local,
            false => Orphan::Foreign,
        }
    }
}

impl Cx<'_> {
    /// The supertrait application of library trait application `r`
    /// (`IndexMut<R>`'s `Index<R>`), if it has one.
    pub(super) fn library_super(&self, r: TraitRef) -> Option<TraitRef> {
        let t = self.library_trait(r.def)?;
        if t.kind != LibTraitKind::Op(OP_INDEX_MUT) {
            return None;
        }
        let index = self.k.library.op_trait(OP_INDEX)?;
        Some(TraitRef {
            def: index.def,
            args: List::EMPTY,
            targs: r.targs,
        })
    }

    /// Whether the library's primitive operator implementations hold
    /// library trait `def` over complete `targs` (`Self` first).
    pub(super) fn library_primitive_holds(&self, def: u32, targs: &[TyId]) -> bool {
        self.library_primitive_output(def, targs).is_some()
    }

    /// The `Output` of the library's primitive operator implementation
    /// of library trait `def` over complete `targs` (`Self` first), if
    /// one applies (`()` for a compound assignment's).
    pub(super) fn library_primitive_output(&self, def: u32, targs: &[TyId]) -> Option<TyId> {
        let t = self.library_trait(def)?;
        let &self_ty = targs.first()?;
        let rhs = (t.rhs != NONE).then(|| targs.get(1).copied()).flatten();
        if !matches!(self.out.types.kind(self_ty), TyKind::Prim(_)) {
            return None;
        }
        primitive_op_output(&self.out.types, t.kind, self_ty, rhs)
    }
}

/// E0117: no input of a library trait's impl is local.
pub(super) const ORPHAN: &str = "library trait implementation requires a local type";
/// E0210: an uncovered type parameter precedes the first local input.
pub(super) const UNCOVERED: &str =
    "uncovered parameter precedes the first local implementation type";

/// The `Output` of the library's implementation of operator trait `kind`
/// for primitive `self_ty` with right operand `rhs` (`None` for `Neg`
/// and `Not`), if the library has one (the reference's: probes
/// `/tmp/l151/p/e4.rs`, PA26 `primitive-binary`): `u8: Add<u8>` and
/// `u8: Add<&u8>` give `u8`; a shift takes any integer right operand;
/// `bool` has the bitwise ones; `i8: Neg` and `bool: Not` give
/// themselves; a compound assignment's gives `()`. A reference `Self`
/// has none, nor has a mutable reference right operand.
pub fn primitive_op_output(
    types: &super::ty::Types,
    kind: LibTraitKind,
    self_ty: TyId,
    rhs: Option<TyId>,
) -> Option<TyId> {
    use LibTraitKind::{Assign, Cmp, Iter, Op};
    if let Cmp(_) | Iter(_) = kind {
        return None;
    }
    let rhs = match rhs.map(|r| types.kind(r)) {
        Some(TyKind::Reference {
            mutable: false,
            referent,
            ..
        }) => Some(referent),
        _ => rhs,
    };
    let base = self_ty;
    let int = ty::as_int(base).is_some();
    let float = ty::as_float(base).is_some();
    let holds = match kind {
        Op(OP_NEG) => ty::as_int(base).is_some_and(|i| i.is_signed()) || float,
        Op(OP_NOT) => int || base == ty::BOOL,
        Op(OP_INDEX | OP_INDEX_MUT) => false,
        // Shifts take any integer right operand.
        Op(8 | 9) | Assign(8 | 9) => int && rhs.is_some_and(|r| ty::as_int(r).is_some()),
        // Bitwise operators: integers and `bool`.
        Op(5..=7) | Assign(5..=7) => (int || base == ty::BOOL) && rhs == Some(base),
        // Arithmetic: integers and floats.
        Op(_) | Assign(_) => (int || float) && rhs == Some(base),
        Cmp(_) | Iter(_) | LibTraitKind::Clone => false,
    };
    holds.then_some(match kind {
        Assign(_) => ty::UNIT,
        Op(_) | Cmp(_) | Iter(_) | LibTraitKind::Clone => base,
    })
}

/// What the library's primitive operator implementations say of a goal
/// or projection ([`Body::primitive_op`]).
pub(super) enum PrimOp {
    /// One applies, with this `Output`.
    Holds(TyId),
    /// Its arguments do not decide among them yet.
    Wait,
    /// Not a library operator trait over a primitive, or none of the
    /// library's implementations applies: impls decide.
    NotLibrary,
}

impl super::body::Body<'_, '_> {
    /// [`Body::primitive_op`] as a goal's outcome, if it decides one.
    pub(super) fn primitive_outcome(
        &mut self,
        trait_def: u32,
        targs: &[super::infer::T],
    ) -> Option<super::solve::Outcome> {
        match self.primitive_op(trait_def, targs) {
            PrimOp::Holds(_) => Some(super::solve::Outcome::Proved),
            PrimOp::Wait => Some(super::solve::Outcome::Ambiguous),
            PrimOp::NotLibrary => None,
        }
    }

    /// The library's operator implementations for trait `trait_def` over
    /// `targs` (`Self` first) in a body: a primitive `Self` decides by
    /// [`primitive_op_output`] once the right operand is known; an
    /// integer or float variable right operand of a non-shift operator
    /// is `Self` (its only candidate besides `&Self`); a numeric `Self`
    /// or another variable waits (rustc's ambiguity until fallback).
    pub(super) fn primitive_op(&mut self, trait_def: u32, targs: &[super::infer::T]) -> PrimOp {
        use super::infer::{T, VarKind, View};
        let Some(t) = self.cx.out.library_traits.get(&trait_def).copied() else {
            return PrimOp::NotLibrary;
        };
        if let LibTraitKind::Cmp(_) = t.kind {
            return PrimOp::NotLibrary;
        }
        let Some(&self_ty) = targs.first() else {
            return PrimOp::NotLibrary;
        };
        // A right operand no library implementation takes (an aggregate,
        // tuple, ...) leaves the impls to decide, whatever `Self` is
        // (`mixed-unsuffixed`: `c += R(4)` for `c: {integer}` selects
        // `impl AddAssign<R> for u32`).
        let foreign_rhs = |b: &mut Self, r: T| match b.view(r) {
            View::Prim | View::Var(_) | View::Never => false,
            View::Reference(false, _, inner) => !matches!(b.view(inner), View::Prim | View::Var(_)),
            _ => true,
        };
        if t.rhs != NONE && targs.get(1).is_some_and(|&r| foreign_rhs(self, r)) {
            return PrimOp::NotLibrary;
        }
        let base = match self.view(self_ty) {
            View::Prim => match self.complete(self_ty) {
                Some(c) => c,
                None => return PrimOp::NotLibrary,
            },
            View::Var(var) if self.inf.var_kind(var) != VarKind::General => return PrimOp::Wait,
            _ => return PrimOp::NotLibrary,
        };
        let shift = matches!(
            t.kind,
            LibTraitKind::Op(8 | 9) | LibTraitKind::Assign(8 | 9)
        );
        let rhs = match targs.get(1) {
            Some(&r) if t.rhs != NONE => match self.view(r) {
                View::Var(var) => match self.inf.var_kind(var) {
                    VarKind::General => return PrimOp::Wait,
                    _ if shift => return PrimOp::Wait,
                    // `{integer}` can only be `Self` here (not `&Self`).
                    _ => {
                        if self
                            .inf
                            .unify(r, T::canon(base), &self.cx.out.types)
                            .is_err()
                        {
                            return PrimOp::NotLibrary;
                        }
                        Some(base)
                    }
                },
                View::Reference(false, _, inner) if matches!(self.view(inner), View::Var(_)) => {
                    return PrimOp::Wait;
                }
                _ => match self.complete(r) {
                    Some(c) => Some(c),
                    None => return PrimOp::Wait,
                },
            },
            _ => None,
        };
        match primitive_op_output(&self.cx.out.types, t.kind, base, rhs) {
            Some(output) => PrimOp::Holds(output),
            None => PrimOp::NotLibrary,
        }
    }
}
