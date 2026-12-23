//! `async fn`s: a crate (or its source core) must declare the
//! `future_trait` language trait.
//!
//! One returns a future: an opaque type bound by `Future<Output = T>` for
//! its written result `T` ([`Cx::declare_future`]), whose hidden type is
//! the generated body ([`super::generated`]) that moves every parameter
//! into its environment. A trait's is a trait result its impls' futures
//! replace ([`super::rpitit`]).
//!
//! Core's `async_drop_in_place` is one whose written body is empty: each
//! concrete type's destruction replaces it ([`crate::monomorphization::destroy`]).

use super::elab::Lower;
use super::semantic::Bound;
use super::traits::{Lang, TraitPred, TraitRef};
use super::ty::{self, List, TyId, TyKind};
use super::{Cx, TResult, TypeError};
use crate::names::{DefKind, NONE, node_key};
use crate::syntax::{FnSig, ItemKind, NodeId};

const FUTURE: &str = "async signatures require the actual Future trait";
/// rustc's "functions cannot be both `const` and `async`".
pub(super) const CONST: &str = "async functions cannot be const";
const HELPER: &str = "async_drop_in_place";
const NO_DROP: &str = "AsyncDrop requires a synchronous Drop implementation";
const HELPER_SIGNATURE: &str = "async drop helper requires its unsafe Rust borrow signature";
const HELPER_OUTPUT: &str = "async drop helper requires an actual async unit output";
const HELPER_UNIQUE: &str = "async drop helper requires its actual unique reference";
const HELPER_CONTRACT: &str = "async drop helper changed its actual &mut T contract";
const HELPER_UNSIZED: &str = "async cleanup operation lost its actual unsized target formal";

fn input(message: &'static str) -> TypeError {
    TypeError::new(crate::lower::INPUT, 0, message)
}

/// An `async fn`: what its signature and typing state.
#[derive(Clone, Copy, Debug)]
pub struct AsyncFn {
    /// Its future's declaration ([`super::opaque::Opaques::decls`]).
    pub opaque: u32,
    /// Its written result, the future's `Output`.
    pub output: TyId,
    /// `output` as its typed body gives it: its normal form, and that
    /// with the hidden types of the opaque types it names.
    pub value: TyId,
    pub body_value: TyId,
    /// The closure its body is, once typed ([`NONE`] for a trait's
    /// without one).
    pub closure: u32,
}

/// Core's asynchronous destruction.
#[derive(Clone, Copy, Debug)]
pub struct AsyncDrop {
    /// The function `async_drop_in_place`, whose body the compiler makes
    /// per type ([`crate::monomorphization`]'s `destroy`), or [`NONE`].
    pub helper: u32,
    /// The trait, and its `drop`, where core declares it.
    pub by_trait: Option<(u32, u32)>,
}

impl super::Typed {
    /// Whether closure `id` is the body of `async_drop_in_place`.
    pub fn is_async_drop(&self, id: u32) -> bool {
        let rec = self.closures.recs.get(id as usize);
        self.async_drop
            .is_some_and(|known| rec.is_some_and(|rec| rec.of_fn && rec.def == known.helper))
    }
}

impl Cx<'_> {
    /// Finds core's asynchronous destruction, and checks that each type
    /// with an `AsyncDrop` impl has a `Drop` one (as rustc does:
    /// whatever cannot await destroys the value synchronously).
    pub(super) fn check_async_drops(&mut self) -> TResult<()> {
        self.out.async_drop = self.find_async_drop();
        let Some((trait_def, _)) = self.out.async_drop.and_then(|d| d.by_trait) else {
            return Ok(());
        };
        for imp in &self.out.traits.impls {
            if imp.tref.def != trait_def || self.k.imported.contains(imp.self_def) {
                continue;
            }
            let Some(&self_ty) = self.out.types.list(imp.tref.targs).first() else {
                continue;
            };
            let TyKind::Adt { def, .. } = self.out.types.kind(self_ty) else {
                continue;
            };
            let adt = self.out.records.of_def.get(&def);
            if adt.is_some_and(|&adt| self.out.records.adts[adt as usize].drop == NONE) {
                let (file, node, _) = self.item_of(imp.self_def);
                return Err(self.error(file, node, NO_DROP));
            }
        }
        Ok(())
    }

    /// The declarations of core's asynchronous destruction, the crate's
    /// or its source core's.
    fn find_async_drop(&self) -> Option<AsyncDrop> {
        let spelled = |def: u32, lang: &str| {
            self.item_lang_as(def, |s| (s == lang).then_some(()))
                .is_some()
        };
        let imported = |lang: &str| (self.k.imported).source_role(crate::metadata::LANG_ROLE, lang);
        let decls = &self.out.traits.decls;
        let by_trait = (decls.iter().find(|t| spelled(t.def, "async_drop")))
            .and_then(|t| Some((t.def, t.members.first().copied()?)));
        let helper = (self.out.async_fns.keys().copied())
            .find(|&def| spelled(def, HELPER))
            .or_else(|| imported(HELPER));
        (helper.is_some() || by_trait.is_some()).then(|| AsyncDrop {
            helper: helper.unwrap_or(NONE),
            by_trait,
        })
    }

    /// Checks an `async fn` (`sig`) at its signature: the `future_trait`
    /// language trait is declared, else an input error. A `const async
    /// fn` is rustc's error at the item `node`.
    pub(super) fn async_signature(&self, file: u32, node: NodeId, sig: FnSig) -> TResult<()> {
        if sig.is_const {
            return Err(self.error(file, node, CONST));
        }
        let future = |d: u32| {
            self.item_lang_as(d, |s| (s == "future_trait").then_some(()))
                .is_some()
        };
        let declared = self.out.traits.decls.iter().any(|t| future(t.def))
            || self
                .k
                .imported
                .source_role(crate::metadata::LANG_ROLE, "future_trait")
                .is_some();
        if !declared {
            return Err(input(FUTURE));
        }
        Ok(())
    }

    /// Declares the future `async fn` `def` (its item at `node`) returns
    /// for its written result `output`: an opaque type over every
    /// lifetime and parameter of the function (rustc's desugared `impl
    /// Future<Output = T>`, which captures them in every edition).
    pub(super) fn declare_future(
        &mut self,
        lower: &mut Lower<'_>,
        def: u32,
        node: NodeId,
        output: TyId,
    ) -> TResult<TyId> {
        let file = lower.file;
        let key = node_key(file, node.index());
        if let Some(&id) = self.out.opaques.at.get(&key) {
            return Ok(self.out.opaques.decls[id as usize].app);
        }
        let traits = &self.out.traits;
        let future = traits.lang_trait(Lang::Future).ok_or(input(FUTURE))?;
        let decl = &traits.decls[traits.of_def[&future] as usize];
        let &item = decl.assoc.first().ok_or(input(FUTURE))?;
        let regions = lower.capture_regions();
        let id = self.declare_opaque(lower, (node, key, def), &regions, &[], (None, None))?;
        let app = self.out.opaques.decls[id as usize].app;
        let own = self.out.types.intern_list(&[app]);
        let tref = TraitRef {
            def: future,
            args: List::EMPTY,
            targs: own,
        };
        let equality = TraitRef {
            def: item,
            args: List::EMPTY,
            targs: self.out.types.intern_list(&[app, output]),
        };
        self.open_preds();
        for tref in [tref, equality] {
            self.out.traits.push_pred(TraitPred {
                tref,
                file,
                node: node.index(),
            });
        }
        let range = self.close_preds();
        self.drop_preds(range);
        let projection = self.out.types.intern(TyKind::Projection {
            def: item,
            owner: future,
            args: List::EMPTY,
            targs: own,
        });
        let decl = &mut self.out.opaques.decls[id as usize];
        decl.refs = vec![tref, equality];
        decl.bounds = vec![
            (app, Bound::Trait(tref)),
            (projection, Bound::Equal(output)),
        ];
        decl.foralls = vec![None; 2];
        self.out.async_fns.insert(
            def,
            AsyncFn {
                opaque: id,
                output,
                value: output,
                body_value: output,
                closure: NONE,
            },
        );
        Ok(app)
    }

    /// States the future of `async fn` `def` as its typing completes: the
    /// hidden type is closure `id`, over the function's own parameters
    /// `params`. The types view lists the body's own signature first.
    pub(super) fn finish_future(&mut self, def: u32, id: u32, params: &[TyId], output: TyId) {
        if self.types_view {
            self.out.types.function(0, params, output, false);
        }
        self.out.types.closures[id as usize].fields = self.out.types.intern_list(params);
        let targs = self.identity_targs(def);
        let hidden = self.out.types.intern(TyKind::Closure {
            id,
            args: List::EMPTY,
            targs,
        });
        let future = (self.out.async_fns.get_mut(&def)).expect("an async function's future");
        future.closure = id;
        (future.value, future.body_value) = (output, output);
        let decl = &mut self.out.opaques.decls[future.opaque as usize];
        decl.hidden = hidden;
        decl.bound_hidden = hidden;
        decl.view_hidden = hidden;
    }

    /// Checks a `no_core` crate's `async_drop_in_place` function after
    /// the bodies and their coverage (the reference's order): `unsafe`,
    /// Rust's ABI and a reference first input, then an async unit
    /// output, a single input, and `&mut T` of its type parameter. Its
    /// parameter's `Sized` bound is an input error after the loan checks,
    /// returned to be reported then. The types view checks none of them
    /// (`async-drop-helper/alternate-output`, `safe-unused`).
    pub(super) fn check_async_helper(&self) -> TResult<Option<&'static str>> {
        let k = self.k;
        if !k.no_core || self.types_view {
            return Ok(None);
        }
        for (def, d) in k
            .own_defs()
            .map(|def| (def as usize, &k.defs[def as usize]))
        {
            if d.file == NONE || d.kind != DefKind::Function {
                continue;
            }
            let Some(&wrapper) = self.wrappers.get(&node_key(d.file, d.node)) else {
                continue;
            };
            let source = &k.files[d.file as usize];
            if !crate::sysroot::roles::mentions_lang(&source.ast, &source.text, wrapper)
                || self
                    .item_lang_as(def as u32, |s| (s == HELPER).then_some(()))
                    .is_none()
            {
                continue;
            }
            return self.async_helper(def as u32);
        }
        Ok(None)
    }

    fn async_helper(&self, def: u32) -> TResult<Option<&'static str>> {
        let (file, node, item) = self.item_of(def);
        let ItemKind::Function(sig) = item.kind else {
            return Ok(None);
        };
        let types = &self.out.types;
        let fn_ty = self.out.def_ty[def as usize];
        if fn_ty == NONE {
            return Ok(None);
        }
        let TyKind::Function {
            is_unsafe,
            c_abi,
            params,
            ..
        } = types.kind(super::elab::signature_of(types, fn_ty))
        else {
            return Ok(None);
        };
        let params = types.list(params);
        let first = params.first().map(|&p| types.kind(p));
        let fail = |message| Err(self.error(file, node, message));
        if !is_unsafe || c_abi != ty::Conv::Rust || !matches!(first, Some(TyKind::Reference { .. }))
        {
            return fail(HELPER_SIGNATURE);
        }
        let output = self.out.async_fns.get(&def).map(|f| f.output);
        if !sig.is_async || output != Some(ty::UNIT) {
            return fail(HELPER_OUTPUT);
        }
        if params.len() != 1 {
            return fail(HELPER_UNIQUE);
        }
        let own = self.out.params_of(def).first();
        match first {
            Some(TyKind::Reference {
                mutable: true,
                referent,
                ..
            }) if Some(referent) == own.map(|p| p.term) => {}
            _ => return fail(HELPER_CONTRACT),
        }
        // A written `?Sized` relaxes it, whatever bound sizes it again
        // (`where T: Copy`).
        let written = own.is_some_and(|p| !types.is_sized(p.term) || types.is_resized_param(p.def));
        Ok((!written).then_some(HELPER_UNSIZED))
    }
}
