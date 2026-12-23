//! `async_drop_in_place::<T>`'s body (PA44).
//!
//! Core writes the function with an empty body: the compiler makes each
//! concrete `T`'s, rustc's async drop elaboration. Here it is BodyIR of
//! the helper's generated closure, made where its instance is reserved, so
//! planning, the walk, the frame analysis and lowering read it as any
//! async body's. For `*p`, the value its one capture points to:
//!
//! - a type whose destruction runs no code has none;
//! - one that reaches no `AsyncDrop` impl is destroyed in place, at the
//!   first poll;
//! - any other runs its own destructor, `AsyncDrop::drop` awaited or
//!   `Drop::drop` called, then destroys its components in order, each
//!   that reaches an impl by an awaited `async_drop_in_place` of its own
//!   and the others in place: an enum's of its active variant, an array's
//!   or slice's elements by a loop over what is left of it, a `Box`'s
//!   contents before the box frees them.
//!
//! An object's and a generated body's destruction is synchronous.
//!
//! A step that unwinds leaves the components after it, which the edge's
//! cleanup destroys synchronously, never the failed one again. A pending
//! helper that is dropped destroys nothing more (its cancellation is
//! empty), as rustc's: what it had begun stays as it was. Polled again
//! once complete, it is complete again ([`crate::lower`]'s `generated`).

use super::Walk;
use crate::bodies::{
    Block, BodyKind, BodyRecord, Local, Place, ProjKind, Projection, Role, Rvalue, Stmt, StmtKind,
    Term, Value,
};
use crate::drops::{Op, Part, Recipes};
use crate::lower::{LResult, LowerError};
use crate::names::{FxMap, NONE};
use crate::types::Scalar;
use crate::types::ty::{self, List, Region, TyId, TyKind};

/// Marks a block number that counts the cleanup chains until the body
/// ends ([`Maker::finish`]).
const CHAIN: u32 = 1 << 31;

/// A component: its field ordinal and its type.
type Field = (u32, TyId);

/// What is left of the value where a step may unwind.
#[derive(Clone, Copy)]
enum Rest<'f> {
    Nothing,
    /// These fields.
    Fields(&'f [Field]),
    /// The active variant's fields.
    Variant,
    /// The elements the slice reference held in this local has.
    Elements(u32),
    /// A `Box` without its contents.
    Shell,
}

/// A drop statement's destruction the planner does not decide: part of
/// its place's value, or an unsized one.
#[derive(Clone, Copy)]
pub(super) enum Partial {
    Variant,
    Shell,
    Slice(TyId),
}

/// A function a step calls: its item type and its signature.
#[derive(Clone, Copy)]
pub(super) struct Callee {
    pub(super) item: TyId,
    pub(super) signature: TyId,
}

/// A value's own destructor: `AsyncDrop::drop` or `Drop::drop`.
enum Own {
    Async(Callee),
    Sync(Callee),
}

/// The destruction being made.
struct Maker<'w, 'a> {
    w: &'w mut Walk<'a>,
    /// The destroyed type.
    subject: TyId,
    /// The body's first local, value and projection.
    bases: [usize; 3],
    node: u32,
    blocks: Vec<(Vec<StmtKind>, Term)>,
    chains: Vec<(Vec<StmtKind>, Term)>,
    /// The block (or chain) statements go to.
    at: u32,
    /// The resume block, in an unwinding session.
    resume: u32,
    /// The suspensions' cancellation.
    cancel: u32,
    partial: Vec<(u32, u32, Partial)>,
}

impl Walk<'_> {
    /// Appends the body of `async_drop_in_place::<T>` for the arguments
    /// `targs`, `t` its template, and the statements whose planned
    /// destruction is partial.
    pub(super) fn destroying_body(
        &mut self,
        t: usize,
        targs: List,
    ) -> LResult<(u32, Vec<(u32, Partial)>)> {
        self.memo.clear();
        let args = self.typed.types.list(targs).to_vec();
        let &[subject] = args.as_slice() else {
            return Err(self.body_error(t, super::UNRESOLVED_MEMBER));
        };
        self.lay_out(subject)?;
        let template = self.b.bodies[t];
        let mut record = template;
        record.result = self.ty(record.result, &args);
        if let BodyKind::Function { signature } = record.kind {
            record.kind = BodyKind::Function {
                signature: self.ty(signature, &args),
            };
        }
        record.locals = self.b.locals.len() as u32;
        record.values = self.b.values.len() as u32;
        record.stmts = self.b.stmts.len() as u32;
        record.blocks = self.b.blocks.len() as u32;
        record.projections = self.b.projections.len() as u32;
        // Its environment and context, as any async body's.
        for l in template.locals as usize..template.locals as usize + 2 {
            let mut local = self.b.locals[l];
            local.ty = self.ty(local.ty, &args);
            self.b.locals.push(local);
        }
        self.memo.clear();
        let mut maker = Maker {
            bases: [record.locals, record.values, record.projections].map(|n| n as usize),
            node: record.source.1,
            w: self,
            subject,
            blocks: Vec::new(),
            chains: Vec::new(),
            at: 0,
            resume: NONE,
            cancel: NONE,
            partial: Vec::new(),
        };
        maker.body()?;
        Ok(maker.finish(record))
    }

    /// States the destructions of the body planned last, `at`, that its
    /// statements `partial` run, for a value of type `subject`.
    pub(super) fn plan_partial(
        &mut self,
        at: u32,
        partial: &[(u32, Partial)],
        subject: TyId,
    ) -> LResult<()> {
        for &(stmt, what) in partial {
            let op = match what {
                Partial::Slice(slice) => Op::Whole {
                    recipe: self.recipe_of(slice)?,
                    flag: NONE,
                },
                Partial::Shell => {
                    let recipe = self.recipe_of(subject)?;
                    let first = self.plan.parts.len() as u32;
                    self.plan.parts.push(Part {
                        offset: 0,
                        op: Op::Nothing,
                    });
                    Op::Box {
                        first,
                        recipe,
                        flag: NONE,
                    }
                }
                Partial::Variant => self.variant_op(subject)?,
            };
            let lo = self.plan.bodies[at as usize].drops.0 as usize;
            match self.plan.drops[lo..].binary_search_by_key(&stmt, |d| d.0) {
                Ok(found) => self.plan.drops[lo + found].1 = op,
                Err(found) => self.plan.drops.insert(lo + found, (stmt, op)),
            }
            self.plan.bodies[at as usize].drops.1 = self.plan.drops.len() as u32;
        }
        Ok(())
    }

    /// The recipe destroying a `ty` value, [`NONE`] when that runs no
    /// code.
    pub(super) fn recipe_of(&mut self, ty: TyId) -> LResult<u32> {
        self.lay_out(ty)?;
        if !Recipes::destroys(self.typed, ty) {
            return Ok(NONE);
        }
        self.plan.settled.ty(self.k, self.typed, ty)?;
        let recipes = &mut self.plan.recipes;
        Ok(recipes.construct(self.typed, &mut self.id, ty, NONE))
    }

    /// The destruction of the active variant's fields of enum `subject`.
    fn variant_op(&mut self, subject: TyId) -> LResult<Op> {
        let mut variants = Vec::new();
        for (variant, fields) in self.variants(subject) {
            let mut parts = Vec::new();
            for (ordinal, ty) in fields {
                let recipe = self.recipe_of(ty)?;
                parts.push(Part {
                    offset: self.typed.layouts.offset(subject, ordinal),
                    op: Op::Whole { recipe, flag: NONE },
                });
            }
            let first = self.plan.parts.len() as u32;
            self.plan.parts.extend(parts);
            variants.push(Part {
                offset: u64::from(variant),
                op: Op::Fields {
                    first,
                    end: self.plan.parts.len() as u32,
                },
            });
        }
        let first = self.plan.parts.len() as u32;
        self.plan.parts.extend(variants);
        Ok(Op::Variants {
            first,
            end: self.plan.parts.len() as u32,
            flag: NONE,
        })
    }

    /// The variants of enum type `ty` with fields whose destruction runs
    /// code, and those fields.
    fn variants(&self, ty: TyId) -> Vec<(u32, Vec<Field>)> {
        let adts = &self.typed.adts;
        let Some(adt) = adts.of_ty(&self.typed.types, ty) else {
            return Vec::new();
        };
        let a = adts.adts[adt as usize];
        let start = adts.variants[a.first as usize].first;
        let mut out = Vec::new();
        for v in a.first..a.first + a.count {
            let first = adts.variants[v as usize].first - start;
            let fields = (adts.variant_fields(v).iter().enumerate())
                .map(|(at, f)| (first + at as u32, self.erased(f.ty)))
                .filter(|&(_, t)| self.destroys(t))
                .collect::<Vec<Field>>();
            if !fields.is_empty() {
                out.push((v, fields));
            }
        }
        out
    }

    /// The form of `ty` its layout is of.
    fn erased(&self, ty: TyId) -> TyId {
        self.typed.types.find_erased(ty).unwrap_or(ty)
    }

    /// Whether destroying a value of type `ty` runs code.
    fn destroys(&self, ty: TyId) -> bool {
        Recipes::destroys(self.typed, ty)
    }

    /// The field types of aggregate type `ty`.
    fn variant_types(&self, ty: TyId) -> Vec<TyId> {
        let adts = &self.typed.adts;
        let Some(adt) = adts.of_ty(&self.typed.types, ty) else {
            return Vec::new();
        };
        let a = adts.adts[adt as usize];
        (a.first..a.first + a.count)
            .flat_map(|v| adts.variant_fields(v))
            .map(|f| self.erased(f.ty))
            .collect()
    }

    /// The contents' type of `Box` type `ty`.
    fn boxed(&self, ty: TyId) -> Option<TyId> {
        let TyKind::Adt { def, targs, .. } = self.typed.types.kind(ty) else {
            return None;
        };
        (Some(def) == self.plan.recipes.box_def)
            .then(|| self.typed.types.list(targs).first().copied())?
    }

    /// The fields of struct, tuple or closure type `ty` whose destruction
    /// runs code.
    fn fields(&self, ty: TyId) -> Vec<Field> {
        let types = &self.typed.types;
        let fields = match types.kind(ty) {
            TyKind::Tuple(list) => types.list(list).to_vec(),
            TyKind::Closure { id, targs, .. } => types
                .closure_env(id, targs)
                .map_or(Vec::new(), <[TyId]>::to_vec),
            TyKind::Adt { .. } => self.variant_types(ty),
            _ => Vec::new(),
        };
        (0..)
            .zip(fields)
            .map(|(at, t)| (at, self.erased(t)))
            .filter(|&(_, t)| self.destroys(t))
            .collect()
    }

    /// Whether the destruction of `ty` reaches an `AsyncDrop` impl.
    fn is_async(&mut self, ty: TyId) -> LResult<bool> {
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        let mut pending = vec![ty];
        let mut found = false;
        while let Some(t) = pending.pop() {
            if seen.insert(t, ()).is_some() {
                continue;
            }
            self.lay_out(t)?;
            match self.async_drops.get(&t) {
                Some(true) => found = true,
                Some(false) => continue,
                None => found = self.async_impl(t),
            }
            if found {
                break;
            }
            let types = &self.typed.types;
            match types.kind(t) {
                TyKind::Array { elem, .. } | TyKind::Slice(elem) => pending.push(elem),
                _ if types.generated(t).is_some() || !self.destroys(t) => {}
                _ => {
                    pending.extend(self.boxed(t));
                    pending.extend(self.fields(t).into_iter().map(|f| f.1));
                }
            }
        }
        match found {
            true => {
                self.async_drops.insert(ty, true);
            }
            false => (self.async_drops).extend(seen.into_keys().map(|t| (t, false))),
        }
        Ok(found)
    }

    fn async_impl(&mut self, ty: TyId) -> bool {
        let Some((trait_def, _)) = self.typed.async_drop.and_then(|d| d.by_trait) else {
            return false;
        };
        matches!(self.typed.types.kind(ty), TyKind::Adt { .. })
            && self.typed.select_concrete(trait_def, &[ty]).is_some()
    }

    /// Function `def` over `targs`. (Its item's signature keeps a trait's
    /// result unselected: the signature is made on its own.)
    pub(super) fn callee(&mut self, def: u32, targs: &[TyId]) -> LResult<Callee> {
        let found = (self.typed.def_type(def)).and_then(|item| match self.typed.types.kind(item) {
            TyKind::FnItem { sig, .. } => Some((item, sig)),
            _ => None,
        });
        let Some((item, signature)) = found else {
            return Err(LowerError::new(0, 0, super::UNRESOLVED_MEMBER));
        };
        Ok(Callee {
            item: self.applied(item, targs),
            signature: self.applied(signature, targs),
        })
    }

    /// Template type `template` over `targs`, as a copied body's.
    pub(super) fn applied(&mut self, template: TyId, targs: &[TyId]) -> TyId {
        self.memo.clear();
        let ty = self.ty(template, targs);
        self.memo.clear();
        ty
    }

    /// The own destructor of aggregate type `ty`.
    fn own_destructor(&mut self, ty: TyId) -> LResult<Option<Own>> {
        if self.async_impl(ty) {
            let known = self.typed.async_drop.and_then(|d| d.by_trait);
            let (_, member) = known.expect("an impl's trait");
            return Ok(Some(Own::Async(self.callee(member, &[ty])?)));
        }
        let adts = &self.typed.adts;
        let Some(adt) = adts.of_ty(&self.typed.types, ty) else {
            return Ok(None);
        };
        let method = adts.adts[adt as usize].drop;
        if method == NONE {
            return Ok(None);
        }
        let TyKind::Adt { targs, .. } = self.typed.types.kind(ty) else {
            return Ok(None);
        };
        let args = self.typed.types.list(targs);
        let order = adts.drop_args.get(&adts.template_of(adt));
        let args: Vec<TyId> = order.map_or(Vec::new(), |order| {
            order.iter().map(|&o| args[o as usize]).collect()
        });
        Ok(Some(Own::Sync(self.callee(method, &args)?)))
    }
}

impl Maker<'_, '_> {
    /// Makes the body.
    fn body(&mut self) -> LResult<()> {
        self.at = self.block();
        if self.w.unwind {
            self.resume = self.block();
            self.blocks[self.resume as usize].1 = Term::Resume;
        }
        self.cancel = self.block();
        self.blocks[self.cancel as usize].1 = Term::Cancelled;
        self.push(StmtKind::Live(0));
        self.push(StmtKind::Live(1));
        let subject = self.subject;
        if self.w.destroys(subject) {
            match self.w.is_async(subject)? {
                true => self.destroy()?,
                false => self.in_place()?,
            }
        }
        // A completed body polled again continues here alone.
        let done = self.block();
        self.end(Term::Jump(done));
        self.at = done;
        let unit = self.value(ty::UNIT, Rvalue::Unit);
        self.end(Term::Return(unit));
        Ok(())
    }

    /// The synchronous destruction of the whole value.
    fn in_place(&mut self) -> LResult<()> {
        let root = self.root();
        self.destroy_place(root, self.subject, Rest::Nothing)
    }

    /// The destruction of a value that reaches an `AsyncDrop` impl.
    fn destroy(&mut self) -> LResult<()> {
        let subject = self.subject;
        let types = &self.w.typed.types;
        if let TyKind::Array { elem, .. } | TyKind::Slice(elem) = types.kind(subject) {
            return self.elements(elem);
        }
        if let Some(contents) = self.w.boxed(subject) {
            let root = self.root();
            let place = self.project(contents, root, deref());
            self.component(place, contents, Rest::Shell)?;
            let root = self.root();
            self.partial(Partial::Shell);
            self.push(drop_of(root));
            self.cleanup_point(Rest::Nothing);
            return Ok(());
        }
        // (An enum without a tag is the product of its variant's fields.)
        let typed = &*self.w.typed;
        let is_enum = (typed.adts.of_ty(&typed.types, subject))
            .is_some_and(|a| typed.adts.adts[a as usize].is_enum);
        if is_enum && typed.layouts.get(subject).tag != NONE {
            let variants = self.w.variants(subject);
            self.own(match variants.is_empty() {
                true => Rest::Nothing,
                false => Rest::Variant,
            })?;
            return self.active_variant(variants);
        }
        let fields = self.w.fields(subject);
        self.own(Rest::Fields(&fields))?;
        self.components(&fields)
    }

    /// Runs the value's own destructor, if it has one.
    fn own(&mut self, rest: Rest<'_>) -> LResult<()> {
        let Some(own) = self.w.own_destructor(self.subject)? else {
            return Ok(());
        };
        let root = self.root();
        match own {
            Own::Sync(method) => {
                let inputs = self.w.signature(method.signature).0;
                let receiver = self.value(inputs[0], Rvalue::Borrow(root));
                self.call(method, &[receiver], rest);
            }
            Own::Async(method) => {
                let (inputs, future) = self.w.signature(method.signature);
                let receiver = self.pinned(inputs[0], root);
                let future = (self.call(method, &[receiver], rest), future);
                self.wait(future, rest)?;
            }
        }
        Ok(())
    }

    /// Destroys `fields` of the value in order.
    fn components(&mut self, fields: &[Field]) -> LResult<()> {
        for (at, &(ordinal, ty)) in fields.iter().enumerate() {
            let root = self.root();
            let place = self.project(ty, root, ProjKind::Field(ordinal));
            let rest = Rest::Fields(&fields[at + 1..]);
            // A packed field below its alignment moves to a local, whose
            // address its destructor takes (rustc's drop elaboration; a
            // synchronous one's glue moves it).
            let layouts = &self.w.typed.layouts;
            if layouts.get(self.subject).align >= layouts.get(ty).align || !self.w.is_async(ty)? {
                self.component(place, ty, rest)?;
                continue;
            }
            let held = self.local(ty);
            let value = self.value(ty, Rvalue::Read(place));
            self.store(held, value);
            self.component(Place::Local(held), ty, rest)?;
            self.push(StmtKind::Dead(held));
        }
        Ok(())
    }

    /// Destroys the fields of the value's active variant, one of
    /// `variants` or one that owns nothing.
    fn active_variant(&mut self, variants: Vec<(u32, Vec<Field>)>) -> LResult<()> {
        let done = self.block();
        for (variant, fields) in variants {
            let place = self.root();
            let cond = self.value(ty::BOOL, Rvalue::IsVariant { variant, place });
            let (then, els) = (self.block(), self.block());
            self.end(Term::Branch { cond, then, els });
            self.at = then;
            self.components(&fields)?;
            self.end(Term::Jump(done));
            self.at = els;
        }
        self.end(Term::Jump(done));
        self.at = done;
        Ok(())
    }

    /// Destroys the elements, of type `elem`, of the array or slice: a
    /// slice reference holds those left.
    fn elements(&mut self, elem: TyId) -> LResult<()> {
        let slice = self.w.typed.types.intern(TyKind::Slice(elem));
        let held = self.reference(slice);
        let rest = self.local(held);
        let root = self.root();
        let all = self.value(held, Rvalue::Borrow(root));
        self.store(rest, all);
        let header = self.block();
        self.end(Term::Jump(header));
        self.at = header;
        let place = self.project(slice, Place::Local(rest), deref());
        let left = self.value(ty::USIZE, Rvalue::Len(place));
        let scalars = &mut self.w.b.scalars;
        scalars.push(Scalar::Integer(crate::types::Bits::new(0)));
        let zero = Rvalue::Scalar(scalars.len() as u32 - 1);
        let zero = self.value(ty::USIZE, zero);
        let op = crate::syntax::BinOp::Eq;
        let cond = Rvalue::Binary {
            op,
            left,
            right: zero,
        };
        let cond = self.value(ty::BOOL, cond);
        let (done, next) = (self.block(), self.block());
        self.end(Term::Branch {
            cond,
            then: done,
            els: next,
        });
        self.at = next;
        let place = self.project(slice, Place::Local(rest), deref());
        let first = self.project(elem, place, ProjKind::Element(0));
        let one = self.reference(elem);
        let first = self.value(one, Rvalue::Borrow(first));
        let tail = ProjKind::Subslice {
            prefix: 1,
            suffix: 0,
        };
        let tail = self.project(slice, place, tail);
        let tail = self.value(held, Rvalue::Borrow(tail));
        self.store(rest, tail);
        self.nested(first, elem, Rest::Elements(rest))?;
        self.end(Term::Jump(header));
        self.at = done;
        self.push(StmtKind::Dead(rest));
        Ok(())
    }

    /// Destroys the component of type `ty` at `place`.
    fn component(&mut self, place: Place, ty: TyId, rest: Rest<'_>) -> LResult<()> {
        if !self.w.is_async(ty)? {
            return self.destroy_place(place, ty, rest);
        }
        let reference = self.reference(ty);
        let address = self.value(reference, Rvalue::Borrow(place));
        self.nested(address, ty, rest)
    }

    /// Awaits `async_drop_in_place(address)` for a component of type
    /// `ty`.
    fn nested(&mut self, address: u32, ty: TyId, rest: Rest<'_>) -> LResult<()> {
        let TyKind::Closure { id, .. } = self.w.typed.types.kind(self.env()) else {
            unreachable!("a generated body's environment");
        };
        let template = self.w.typed.types.closures[id as usize].ty;
        let future = self.w.applied(template, &[ty]);
        let value = self.made(future, NONE, &[address]);
        self.wait((value, future), rest)
    }

    /// Destroys the value of type `ty` at `place` synchronously.
    fn destroy_place(&mut self, place: Place, ty: TyId, rest: Rest<'_>) -> LResult<()> {
        if self.w.typed.types.is_sized(ty) {
            self.push(drop_of(place));
            self.cleanup_point(rest);
            return Ok(());
        }
        // An unsized one by core's drop glue, whose call knows its tail.
        let glue = self.w.callee(self.w.typed.drop_glue, &[ty])?;
        let inputs = self.w.signature(glue.signature).0;
        let pointer = self.value(inputs[0], Rvalue::Borrow(place));
        self.call(glue, &[pointer], rest);
        Ok(())
    }

    /// Awaits `future`, a value and its type: polls it in a local of its
    /// own until it is ready. The completed future is not dropped.
    fn wait(&mut self, (future, ty): (u32, TyId), rest: Rest<'_>) -> LResult<()> {
        let held = self.local(ty);
        self.store(held, future);
        let header = self.block();
        self.end(Term::Jump(header));
        self.at = header;
        let known = (self.w.typed.suspension.future).expect("an async body's protocol");
        let poll = self.w.callee(known.poll, &[ty])?;
        let (inputs, result) = self.w.signature(poll.signature);
        let receiver = self.pinned(inputs[0], Place::Local(held));
        let context = self.w.b.locals[self.bases[0] + 1].ty;
        let TyKind::Reference { referent, .. } = self.w.typed.types.kind(context) else {
            unreachable!("`poll` takes `&mut Context`");
        };
        let place = self.project(referent, Place::Local(1), deref());
        let input = self.value(inputs[1], Rvalue::Borrow(place));
        let polled = self.call(poll, &[receiver, input], rest);
        let ready = Rvalue::IsVariant {
            variant: self.w.typed.adts.variant_in(result, known.ready),
            place: Place::Temporary(polled),
        };
        let cond = self.value(ty::BOOL, ready);
        let (then, els, next) = (self.block(), self.block(), self.block());
        self.end(Term::Branch { cond, then, els });
        self.at = els;
        self.end(Term::Suspend {
            value: NONE,
            next,
            cancel: self.cancel,
        });
        self.at = next;
        let input = self.value(context, Rvalue::Resumed);
        self.store(1, input);
        self.end(Term::Jump(header));
        self.at = then;
        self.push(StmtKind::Dead(held));
        Ok(())
    }

    /// `Pin { pointer: &mut place }` of type `pin`.
    fn pinned(&mut self, pin: TyId, place: Place) -> u32 {
        let TyKind::Adt { targs, .. } = self.w.typed.types.kind(pin) else {
            unreachable!("a pinned receiver");
        };
        let pointer = self.w.typed.types.list(targs)[0];
        let pointer = self.value(pointer, Rvalue::Borrow(place));
        let adts = &self.w.typed.adts;
        let variant = adts
            .template_of_ty(&self.w.typed.types, pin)
            .map_or(NONE, |a| adts.adts[a as usize].first);
        self.made(pin, variant, &[pointer])
    }

    /// The call of `callee` on `inputs`; its unwinding leaves `rest`.
    fn call(&mut self, callee: Callee, inputs: &[u32], rest: Rest<'_>) -> u32 {
        let Callee { item, signature } = callee;
        let TyKind::FnItem { def, .. } = self.w.typed.types.kind(item) else {
            unreachable!("a function item");
        };
        let result = self.w.signature(signature).1;
        let callee = self.value(item, Rvalue::Function(def));
        let args = self.args(inputs);
        let call = Rvalue::Call {
            signature,
            callee,
            args,
        };
        let value = self.value(result, call);
        if self.resume != NONE {
            let cleanup = self.chain(rest);
            let next = self.block();
            self.end(Term::Unwind {
                next,
                cleanup,
                resume: self.resume,
            });
            self.at = next;
        }
        value
    }

    /// Ends the block after a destruction whose unwinding leaves `rest`.
    fn cleanup_point(&mut self, rest: Rest<'_>) {
        if self.resume == NONE {
            return;
        }
        let cleanup = self.chain(rest);
        let next = self.block();
        self.end(Term::Cleanup {
            next,
            cleanup,
            resume: self.resume,
        });
        self.at = next;
    }

    /// The cleanup chain destroying `rest`, or the resume block.
    fn chain(&mut self, rest: Rest<'_>) -> u32 {
        if matches!(rest, Rest::Nothing | Rest::Fields([])) {
            return self.resume;
        }
        let was = self.at;
        self.at = CHAIN | self.chains.len() as u32;
        self.chains.push((Vec::new(), Term::Jump(self.resume)));
        let chain = self.at;
        match rest {
            Rest::Nothing => {}
            Rest::Fields(fields) => {
                let root = self.root();
                for &(ordinal, ty) in fields {
                    let place = self.project(ty, root, ProjKind::Field(ordinal));
                    if let TyKind::Slice(_) = self.w.typed.types.kind(ty) {
                        self.partial(Partial::Slice(ty));
                    }
                    self.push(drop_of(place));
                }
            }
            Rest::Variant | Rest::Shell => {
                let root = self.root();
                self.partial(match rest {
                    Rest::Shell => Partial::Shell,
                    _ => Partial::Variant,
                });
                self.push(drop_of(root));
            }
            Rest::Elements(local) => {
                let held = self.w.b.locals[self.bases[0] + local as usize].ty;
                let TyKind::Reference { referent, .. } = self.w.typed.types.kind(held) else {
                    unreachable!("a slice reference");
                };
                let place = self.project(referent, Place::Local(local), deref());
                self.partial(Partial::Slice(referent));
                self.push(drop_of(place));
            }
        }
        self.at = was;
        chain
    }

    /// The type of the body's environment.
    fn env(&self) -> TyId {
        self.w.b.locals[self.bases[0]].ty
    }

    /// The destroyed value's place, formed in this block.
    fn root(&mut self) -> Place {
        let pointer = self.reference(self.subject);
        let held = self.project(pointer, Place::Local(0), ProjKind::Field(0));
        self.project(self.subject, held, deref())
    }

    fn reference(&mut self, referent: TyId) -> TyId {
        self.w.typed.types.intern(TyKind::Reference {
            region: Region::STATIC,
            mutable: true,
            referent,
        })
    }

    fn block(&mut self) -> u32 {
        self.blocks.push((Vec::new(), Term::Open));
        self.blocks.len() as u32 - 1
    }

    fn end(&mut self, term: Term) {
        self.blocks[self.at as usize].1 = term;
    }

    fn push(&mut self, stmt: StmtKind) {
        match self.at & CHAIN {
            0 => self.blocks[self.at as usize].0.push(stmt),
            _ => self.chains[(self.at & !CHAIN) as usize].0.push(stmt),
        }
    }

    /// Marks the next statement's destruction as partial.
    fn partial(&mut self, what: Partial) {
        let stmts = match self.at & CHAIN {
            0 => &self.blocks[self.at as usize].0,
            _ => &self.chains[(self.at & !CHAIN) as usize].0,
        };
        self.partial.push((self.at, stmts.len() as u32, what));
    }

    fn local(&mut self, ty: TyId) -> u32 {
        let locals = &mut self.w.b.locals;
        let id = (locals.len() - self.bases[0]) as u32;
        locals.push(Local {
            ty,
            role: Role::Binding,
            def: NONE,
            parent: id - 1,
            source: self.node,
            mutable: true,
        });
        self.push(StmtKind::Live(id));
        id
    }

    fn value(&mut self, ty: TyId, rvalue: Rvalue) -> u32 {
        let values = &mut self.w.b.values;
        let id = (values.len() - self.bases[1]) as u32;
        values.push(Value { ty, rvalue });
        self.push(StmtKind::Value(id));
        id
    }

    fn store(&mut self, local: u32, value: u32) {
        self.push(StmtKind::Store {
            place: Place::Local(local),
            value,
        });
    }

    fn project(&mut self, ty: TyId, base: Place, kind: ProjKind) -> Place {
        let projections = &mut self.w.b.projections;
        let id = (projections.len() - self.bases[2]) as u32;
        projections.push(Projection { ty, base, kind });
        self.push(StmtKind::Project(id));
        Place::Projection(id)
    }

    fn args(&mut self, inputs: &[u32]) -> u32 {
        let args = &mut self.w.b.args;
        let at = args.len() as u32;
        args.push(inputs.len() as u32);
        args.extend_from_slice(inputs);
        at
    }

    fn made(&mut self, ty: TyId, variant: u32, fields: &[u32]) -> u32 {
        let args = self.args(fields);
        self.value(ty, Rvalue::Aggregate { variant, args })
    }

    /// Appends the blocks, the chains after the others, and the body;
    /// its partial destructions' statements.
    fn finish(self, record: BodyRecord) -> (u32, Vec<(u32, Partial)>) {
        let first = self.blocks.len() as u32;
        let number = |block: u32| match block != NONE && block & CHAIN != 0 {
            true => first + (block & !CHAIN),
            false => block,
        };
        let b = &mut *self.w.b;
        let mut starts = Vec::new();
        for (stmts, term) in self.blocks.into_iter().chain(self.chains) {
            let term = match term {
                Term::Unwind {
                    next,
                    cleanup,
                    resume,
                } => Term::Unwind {
                    next,
                    cleanup: number(cleanup),
                    resume,
                },
                Term::Cleanup {
                    next,
                    cleanup,
                    resume,
                } => Term::Cleanup {
                    next,
                    cleanup: number(cleanup),
                    resume,
                },
                term => term,
            };
            let start = b.stmts.len() as u32;
            starts.push(start);
            let source = self.node;
            b.stmts
                .extend(stmts.into_iter().map(|kind| Stmt { kind, source }));
            b.blocks.push(Block {
                first: start,
                end: b.stmts.len() as u32,
                term,
                source,
            });
        }
        let at = b.bodies.len() as u32;
        b.bodies.push(record);
        let partial = self.partial.into_iter();
        let partial = partial
            .map(|(block, stmt, what)| (starts[number(block) as usize] + stmt, what))
            .collect();
        (at, partial)
    }
}

impl Walk<'_> {
    /// The inputs and the result of `signature`.
    pub(super) fn signature(&self, signature: TyId) -> (Vec<TyId>, TyId) {
        let types = &self.typed.types;
        let TyKind::Function { params, result, .. } = types.kind(signature) else {
            unreachable!("a signature");
        };
        (types.list(params).to_vec(), result)
    }
}

fn drop_of(place: Place) -> StmtKind {
    StmtKind::Drop {
        place,
        replace: false,
    }
}

fn deref() -> ProjKind {
    ProjKind::Deref {
        region: Region::STATIC.raw(),
        mutable: true,
    }
}
