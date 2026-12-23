//! Callable object tables (PA24): the slots of a concrete callable's
//! table for a `dyn Fn`/`FnMut`/`FnOnce` object.
//!
//! A closure with an environment (a capture, even a zero-sized one)
//! fills its own kind's slot with its body (the body's receiver is the
//! slot's), a weaker kind's `FnMut` slot with an adapter, and leaves
//! `FnOnce`'s vacant (a `FnOnce` closure's own too) but for a source
//! core's, an indirect owned adapter (PA33); a reference to a closure
//! fills its `Fn` and `FnMut` slots with adapters. Any other callable (a function item or
//! pointer, a closure capturing nothing, a reference to an object) fills
//! every slot with the callable target the lowering builds for it
//! ([`CALLABLE_SLOT`]); its body is walked here.

use super::{Frame, Walk};
use crate::lower::{LResult, LowerError};
use crate::names::NONE;
use crate::types::ty::{List, TyId, TyKind};

/// A slot the lowering fills with the concrete type's callable target.
pub const CALLABLE_SLOT: u32 = u32::MAX - 2;

/// The adapter key kind of an indirect `FnOnce` object slot adapter
/// ([`Walk::call_once_slot`]), apart from a direct one's `2`.
const INDIRECT_ONCE: u8 = 3;

impl Walk<'_> {
    /// The callable of slot kind `kind` (`Fn` 0, `FnMut` 1, `FnOnce` 2)
    /// of `concrete`'s table, and the body to walk first.
    pub(super) fn callable_slot(
        &mut self,
        concrete: TyId,
        kind: u8,
    ) -> LResult<(u32, Option<Frame>)> {
        match self.typed.types.kind(concrete) {
            TyKind::Closure { id, targs, .. }
                if !self.typed.closures.recs[id as usize].captures.is_empty() =>
            {
                let own = self.typed.types.closures[id as usize].kind;
                // A weaker kind's `FnMut` slot calls through an adapter;
                // `FnOnce`'s would move the environment out of the object,
                // even the closure's own (`erased-callables/once-object`).
                if kind == 1 && own == 0 {
                    let split = !self.ordinary_closure(id, targs) && self.table_split(concrete);
                    return self.adapter(concrete, kind, split);
                }
                if kind != own || kind == 2 {
                    return Ok((NONE, None));
                }
                if self.ordinary_closure(id, targs) {
                    let at = self.closure_body[id as usize];
                    return Ok((crate::lowir::SYM_CLOSURE + id, self.ordinary_frame(at)));
                }
                let (i, frame) = self.closure_instance(None, id, concrete, false)?;
                Ok((crate::lowir::SYM_INST + i, frame))
            }
            TyKind::Closure { id, targs, .. } => {
                if self.ordinary_closure(id, targs) {
                    let at = self.closure_body[id as usize];
                    return Ok((CALLABLE_SLOT, self.ordinary_frame(at)));
                }
                let (_, frame) = self.closure_instance(None, id, concrete, false)?;
                Ok((CALLABLE_SLOT, frame))
            }
            TyKind::FnItem { .. } => Ok((CALLABLE_SLOT, self.item_frame(concrete)?)),
            // A reference to a closure calls the closure through adapters
            // (`<&C as Fn>::call`); its `FnOnce` slot is vacant.
            TyKind::Reference { .. } if self.referenced_closure(concrete).is_some() => match kind {
                2 => Ok((NONE, None)),
                _ => self.adapter(concrete, kind, false),
            },
            _ => Ok((CALLABLE_SLOT, None)),
        }
    }

    /// The callable of a source core's `FnOnce` slot of `concrete`'s
    /// table (PA33): a capturing closure's is an owned `FnOnce` adapter
    /// taking the environment by the object's data address, which the
    /// call moves out of (rustc's vtable `call_once` shim: alloc's
    /// `<Box<F> as FnOnce>::call_once` of `Box<dyn FnOnce()>`); an
    /// environment the closure borrows is destroyed after the call.
    pub(super) fn call_once_slot(&mut self, concrete: TyId) -> LResult<(u32, Option<Frame>)> {
        let TyKind::Closure { id, targs, .. } = self.typed.types.kind(concrete) else {
            return self.callable_slot(concrete, 2);
        };
        if self.typed.closures.recs[id as usize].captures.is_empty() {
            return self.callable_slot(concrete, 2);
        }
        let erased = self.typed.types.erase_regions(concrete);
        if let Some(&i) = self.adapter_items.get(&(INDIRECT_ONCE, erased)) {
            return Ok((crate::lowir::SYM_INST + i, None));
        }
        let (closure, frame) = match self.ordinary_closure(id, targs) {
            true => (
                crate::lowir::SYM_CLOSURE + id,
                self.ordinary_frame(self.closure_body[id as usize]),
            ),
            false => {
                let (i, frame) = self.closure_instance(None, id, concrete, false)?;
                (crate::lowir::SYM_INST + i, frame)
            }
        };
        if self.out.instances.len() >= self.bounds.instances {
            return Err(LowerError::new(0, 0, super::TOO_MANY));
        }
        let drop = match self.typed.types.closures[id as usize].kind != 2 {
            true => self.recipe_of(erased)?,
            false => NONE,
        };
        let i = self.out.instances.len() as u32;
        self.adapter_items.insert((INDIRECT_ONCE, erased), i);
        let def = crate::lowir::ADAPTER_DEF + 2;
        self.out.instances.push(super::Instance {
            def,
            body: NONE,
            index: self.ordinary + i,
            item: erased,
            ident: List::EMPTY,
        });
        let adapter = super::Adapter {
            trait_kind: 2,
            subject: erased,
            closure,
            depth: 0,
            drop,
            indirect: true,
        };
        self.out.adapters.insert(i, adapter);
        Ok((crate::lowir::SYM_INST + i, frame))
    }

    /// Whether closure `id` under `targs` is its ordinary body, as a call
    /// of it is: else an instance (a generic closure's, or one of a
    /// function lowered only as instances, which defines an opaque
    /// result: `fn mk(n: u8) -> impl Fn() -> u8 { move || n }`).
    fn ordinary_closure(&self, id: u32, targs: List) -> bool {
        let at = self.closure_body[id as usize];
        targs == List::EMPTY && at != NONE && !self.templated(at)
    }

    /// Whether a table's `FnMut` adapter of generic closure type `ty`
    /// demands the closure under a key of its own, after the adapter
    /// ([`Walk::closure_instance`]'s split key): its inherited type
    /// arguments or its environment name a region (the reference:
    /// `run::<u8>`'s `move |a|` capturing `x: <T as Pick<'a>>::Out` as
    /// `&dyn Fn(&u8) -> u8` fills the `Fn` slot with `closure.0.i4`, the
    /// key a direct call `f(&8)` shares, and its adapter `i5` calls
    /// `closure.0.i6`; `run::<&u8>` too; `run::<u8>` capturing a `T = u8`
    /// does not; probes `/tmp/l145/pl`).
    fn table_split(&mut self, ty: TyId) -> bool {
        let TyKind::Closure { id, targs, .. } = self.typed.types.kind(ty) else {
            return false;
        };
        let types = &self.typed.types;
        if types.list(targs).iter().any(|&t| names_region(types, t)) {
            return true;
        }
        self.normalize_env(ty);
        let types = &self.typed.types;
        types
            .closure_env(id, targs)
            .is_some_and(|fields| fields.iter().any(|&f| names_region(types, f)))
    }

    /// The closure type `ty` refers to through one or more references.
    fn referenced_closure(&self, mut ty: TyId) -> Option<TyId> {
        while let TyKind::Reference { referent, .. } = self.typed.types.kind(ty) {
            ty = referent;
        }
        matches!(self.typed.types.kind(ty), TyKind::Closure { .. }).then_some(ty)
    }

    /// The call adapter ([`super::Adapter`]) of call trait `kind` for
    /// subject `subject` (a closure or references to one), shared with
    /// the calls' adapters by call trait and erased subject; the
    /// closure's body (or instance) walked first.
    /// With `split` ([`Walk::table_split`]) it demands the closure under
    /// the split key after itself, as a use's split adapter demands the
    /// other key ([`Walk::closure_adapter`]).
    fn adapter(&mut self, subject: TyId, kind: u8, split: bool) -> LResult<(u32, Option<Frame>)> {
        let erased = self.typed.types.erase_regions(subject);
        if let Some(&i) = self.adapter_items.get(&(kind, erased)) {
            return Ok((crate::lowir::SYM_INST + i, None));
        }
        let (mut closure, mut depth) = (erased, 0u32);
        while let TyKind::Reference { referent, .. } = self.typed.types.kind(closure) {
            closure = referent;
            depth += 1;
        }
        let TyKind::Closure { id, targs, .. } = self.typed.types.kind(closure) else {
            unreachable!("an adapted closure");
        };
        let (closure, frame) = match self.ordinary_closure(id, targs) {
            true => (
                crate::lowir::SYM_CLOSURE + id,
                self.ordinary_frame(self.closure_body[id as usize]),
            ),
            false if split => (closure, None),
            false => {
                let (i, frame) = self.closure_instance(None, id, closure, false)?;
                (crate::lowir::SYM_INST + i, frame)
            }
        };
        if self.out.instances.len() >= self.bounds.instances {
            return Err(LowerError::new(0, 0, super::TOO_MANY));
        }
        let i = self.out.instances.len() as u32;
        if split {
            self.out.instances.push(super::Instance {
                def: crate::lowir::ADAPTER_DEF + u32::from(kind),
                body: NONE,
                index: self.ordinary + i,
                item: erased,
                ident: List::EMPTY,
            });
            self.adapter_items.insert((kind, erased), i);
            let (second, frame) = self.closure_instance(None, id, closure, true)?;
            let closure = crate::lowir::SYM_INST + second;
            self.out.adapters.insert(
                i,
                super::Adapter {
                    trait_kind: kind,
                    subject: erased,
                    closure,
                    depth,
                    drop: NONE,
                    indirect: false,
                },
            );
            return Ok((crate::lowir::SYM_INST + i, frame));
        }
        self.adapter_items.insert((kind, erased), i);
        let def = crate::lowir::ADAPTER_DEF + u32::from(kind);
        self.out.instances.push(super::Instance {
            def,
            body: NONE,
            index: self.ordinary + i,
            item: erased,
            ident: List::EMPTY,
        });
        self.out.adapters.insert(
            i,
            super::Adapter {
                trait_kind: kind,
                subject: erased,
                closure,
                depth,
                drop: NONE,
                indirect: false,
            },
        );
        Ok((crate::lowir::SYM_INST + i, frame))
    }

    /// States the normal form of closure type `ty`'s environment field
    /// types: an instance's projections select their definitions, which
    /// the layout, cleanup and lowering read.
    pub(super) fn normalize_env(&mut self, ty: TyId) {
        let types = &self.typed.types;
        let TyKind::Closure { id, targs, .. } = types.kind(ty) else {
            return;
        };
        let Some(fields) = types.closure_env(id, targs) else {
            return;
        };
        if !fields.iter().any(|&f| types.has_projections(f)) {
            return;
        }
        let mut fields = fields.to_vec();
        for f in &mut fields {
            let normal = self.typed.normalize(*f);
            *f = self.typed.types.erase_regions(normal);
        }
        let list = self.typed.types.intern_list(&fields);
        self.typed.types.state_closure_env(id, targs, list);
    }

    /// Lays out the types made since the last layout pass when `ty` is
    /// among them, after their aggregate instance records (PA33: a drop
    /// glue's `RcInner<u32>` laid out from its template's record was
    /// unsized for good).
    pub(super) fn lay_out(&mut self, ty: TyId) -> LResult<()> {
        if (ty as usize) < self.typed.layouts.layouts.len() {
            return Ok(());
        }
        crate::drops::settle::extend(self.k, self.typed)
            .map_err(|e| LowerError::new(e.file, e.offset, e.message))
    }

    /// The frame walking ordinary body `at` once (a later demand is
    /// traced as a revisit).
    pub(super) fn ordinary_frame(&mut self, at: u32) -> Option<Frame> {
        if at == NONE || self.templated(at) {
            return None;
        }
        if self.visited[at as usize] {
            self.revisit(at);
            return None;
        }
        self.visited[at as usize] = true;
        Some(Frame::new(at, NONE))
    }

    /// The body function item type `item` names, walked once: an
    /// ordinary body, or its instance (recorded by type).
    fn item_frame(&mut self, item: TyId) -> LResult<Option<Frame>> {
        let resolved = match self.resolve_member(item)? {
            Some(resolved) => resolved,
            None => item,
        };
        let TyKind::FnItem { def, targs, .. } = self.typed.types.kind(resolved) else {
            return Ok(None);
        };
        // An imported template's use is an instance, as a call's.
        if targs == List::EMPTY
            && !self.typed.defines_opaque(def)
            && !self.imported_template(def)?
        {
            let at = self.body(def)?;
            return Ok(self.ordinary_frame(at));
        }
        let ident = self.id.erased(self.typed, resolved);
        if let Some(&i) = self.items.get(&ident) {
            self.out.of_type.entry(item).or_insert(i);
            return Ok(None);
        }
        let i = self.out.instances.len() as u32;
        self.out.of_type.entry(resolved).or_insert(i);
        self.out.of_type.entry(item).or_insert(i);
        self.items.insert(ident, i);
        let (_, next) = self.reserve(def, targs, resolved)?;
        Ok(next)
    }
}

/// Whether erased type `ty` has a region position, as a region identity's
/// first region would find one ([`crate::regions::ident::Idents`]'s
/// `first_region`): a reference, or an aggregate with lifetime arguments,
/// through tuples, arrays and slices.
fn names_region(types: &crate::types::ty::Types, ty: TyId) -> bool {
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        match types.kind(t) {
            TyKind::Reference { .. } => return true,
            TyKind::Adt { args, .. } if args != List::EMPTY => return true,
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().copied()),
            TyKind::Array { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => stack.push(elem),
            _ => {}
        }
    }
    false
}
