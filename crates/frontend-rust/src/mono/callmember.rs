//! The callable traits' members for built-in callables (PA44).
//!
//! No impl gives a closure, a function item or a function pointer
//! `Fn::call` or `AsyncFn::async_call`: a call of one through a bound
//! names the callable itself. A member that is named, by core's own impls
//! for references (`F::async_call(*self, args)`) or by a call through an
//! async bound, is an instance whose body is made here, over the receiver
//! and the arguments' tuple (rustc's closure and function pointer shims):
//!
//! - an async closure's future that owns it ([`crate::types::asyncclosure`])
//!   is the tuple's elements and the closure, moved, or copied where the
//!   receiver borrows it;
//! - any other result is a call of the receiver with those elements.
//!
//! An async closure's table slots for the ordinary callable traits are
//! made here too ([`Walk::owning_slot`]), and so is a function pointer's
//! `FnPtr::addr` (PA45), through which core compares, hashes and prints
//! one: the pointer as its declared result.

use super::{Frame, Walk};
use crate::bodies::{
    Block, BodyKind, BodyRecord, Local, Place, ProjKind, Projection, Role, Rvalue, Stmt, StmtKind,
    Term, Value,
};
use crate::lower::{LResult, LowerError};
use crate::names::NONE;
use crate::types::CastKind;
use crate::types::traits::Lang;
use crate::types::ty::{self, List, Region, TyId, TyKind};

/// The [`Walk::adapter_items`] kind of an async closure's slot for a call
/// trait, past those of the closures' adapters.
const OWNING: u8 = 8;

/// The [`Walk::callable_member`] kind of `FnPtr::addr`.
const ADDRESS: u8 = 3;

impl Walk<'_> {
    /// The receiver kind (`&self` 0, `&mut self` 1, `self` 2) of callable
    /// trait member `def` over `targs`, where `Self` is a built-in
    /// callable, or [`ADDRESS`].
    pub(super) fn callable_member(&self, def: u32, targs: List) -> Option<u8> {
        let traits = &self.typed.traits;
        let &at = traits.member_of.get(&def)?;
        let lang = traits.lang_of(traits.decls[at as usize].def)?;
        let types = &self.typed.types;
        let &subject = types.list(targs).first()?;
        if lang == Lang::FnPtr {
            return matches!(types.kind(subject), TyKind::Function { .. }).then_some(ADDRESS);
        }
        let kind = lang.callable_kind().or(lang.async_callable_kind())?;
        let built_in = match types.kind(subject) {
            TyKind::Closure { .. } => types.generated(subject).is_none(),
            TyKind::FnItem { .. } | TyKind::Function { .. } => true,
            _ => false,
        };
        built_in.then_some(kind)
    }

    /// Callee `item` itself where it is callable trait member `def` of a
    /// built-in callable: its instance is made here.
    pub(super) fn callable_item_member(&self, def: u32, item: TyId) -> Option<TyId> {
        let TyKind::FnItem { targs, .. } = self.typed.types.kind(item) else {
            return None;
        };
        self.callable_member(def, targs).map(|_| item)
    }

    /// Whether call `call` (a crate value index) of an async closure of
    /// type `closure` gives the future that owns it.
    fn gives_owning(&self, call: usize, closure: TyId) -> bool {
        let types = &self.typed.types;
        let Some(futures) = types.futures(closure) else {
            return false;
        };
        matches!(types.kind(self.b.values[call].ty), TyKind::Closure { id, .. } if id == futures.owning)
    }

    /// Demands the ordinary callable trait's member for call `call` of
    /// callee value `v`, an async closure of type `closure`, where the
    /// call gives the owning future: the closure's own body gives the
    /// other.
    pub(super) fn owning_call(
        &mut self,
        (call, v): (usize, usize),
        closure: TyId,
    ) -> LResult<Option<Option<Frame>>> {
        if call == v || !self.gives_owning(call, closure) {
            return Ok(None);
        }
        Ok(Some(self.impl_call(call, v)?))
    }

    /// Appends the body of callable trait member `def` of receiver kind
    /// `kind` over `targs`.
    pub(super) fn callable_body(&mut self, def: u32, targs: List, kind: u8) -> LResult<u32> {
        let args = self.typed.types.list(targs).to_vec();
        let member = self.callee(def, &args)?;
        let (params, result) = self.signature(member.signature);
        let source = self.k.defs[def as usize];
        let source = (source.file, source.node);
        let mut maker = Straight::new(self.b, (def, source), (member.signature, &params, result));
        if kind == ADDRESS {
            let value = maker.value(params[0], Rvalue::Read(Place::Local(0)));
            let kind = CastKind::PointerToPointer;
            let address = maker.value(result, Rvalue::Cast { kind, value });
            return Ok(maker.finish(address));
        }
        let (subject, tuple) = (args[0], params[1]);
        let items = match self.typed.types.kind(tuple) {
            TyKind::Tuple(items) => self.typed.types.list(items).to_vec(),
            _ => Vec::new(),
        };
        let inputs: Vec<u32> = (0..)
            .zip(&items)
            .map(|(at, &ty)| {
                let place = maker.project(ty, Place::Local(1), ProjKind::Field(at));
                maker.value(ty, Rvalue::Read(place))
            })
            .collect();
        let receiver = Place::Local(0);
        let place = match kind {
            2 => receiver,
            _ => {
                let deref = ProjKind::Deref {
                    region: Region::STATIC.raw(),
                    mutable: kind == 1,
                };
                maker.project(subject, receiver, deref)
            }
        };
        let owning = self.typed.types.futures(subject).map(|f| f.owning);
        let owns = matches!(self.typed.types.kind(result), TyKind::Closure { id, .. } if Some(id) == owning);
        let value = match owns {
            true => maker.owning((subject, place), inputs, result),
            false => {
                let callee = match kind {
                    2 => maker.value(subject, Rvalue::Read(place)),
                    _ => maker.value(params[0], Rvalue::Borrow(place)),
                };
                let signature = self.typed.types.function(0, &items, result, false);
                let args = maker.args(&inputs);
                let call = Rvalue::Call {
                    signature,
                    callee,
                    args,
                };
                maker.value(result, call)
            }
        };
        Ok(maker.finish(value))
    }

    /// The slot of callable trait member `method` over `targs` in the
    /// object table of an async closure, or of references to one, and the
    /// body to walk first; `None` for another callable. The call gives the
    /// future that owns the closure, which the closure's own body does not
    /// ([`Self::owning_call`]). As that body does, the slot takes the
    /// closure by the object's data address and the inputs as arguments;
    /// `call_once` moves the closure out of the data.
    pub(super) fn owning_slot(
        &mut self,
        method: u32,
        targs: &[TyId],
        kind: u8,
    ) -> LResult<Option<(u32, Option<Frame>)>> {
        let mut places = vec![targs[0]];
        while let TyKind::Reference { referent, .. } =
            self.typed.types.kind(places[places.len() - 1])
        {
            places.push(referent);
        }
        let closure = places[places.len() - 1];
        if self.typed.types.futures(closure).is_none() {
            return Ok(None);
        }
        let key = (OWNING + kind, self.typed.types.erase_regions(targs[0]));
        if let Some(&i) = self.adapter_items.get(&key) {
            return Ok(Some((crate::lowir::SYM_INST + i, None)));
        }
        if self.out.instances.len() >= self.bounds.instances {
            return Err(LowerError::new(0, 0, super::TOO_MANY));
        }
        let member = self.callee(method, targs)?;
        let (params, result) = self.signature(member.signature);
        let data = self.typed.types.intern(TyKind::Reference {
            mutable: kind != 0,
            region: Region::STATIC,
            referent: targs[0],
        });
        let mut inputs = vec![data];
        if let TyKind::Tuple(items) = self.typed.types.kind(params[1]) {
            inputs.extend_from_slice(self.typed.types.list(items));
        }
        let signature = self.typed.types.function(0, &inputs, result, false);
        let source = self.k.defs[method as usize];
        let source = (source.file, source.node);
        let mut maker = Straight::new(self.b, (method, source), (signature, &inputs, result));
        let values: Vec<u32> = (0..)
            .zip(&inputs)
            .skip(1)
            .map(|(at, &ty)| maker.value(ty, Rvalue::Read(Place::Local(at))))
            .collect();
        let mut place = Place::Local(0);
        for (at, &ty) in places.iter().enumerate() {
            let deref = ProjKind::Deref {
                region: Region::STATIC.raw(),
                mutable: at == 0 && kind != 0,
            };
            place = maker.project(ty, place, deref);
        }
        let value = maker.owning((closure, place), values, result);
        let body = maker.finish(value);
        let i = self.out.instances.len() as u32;
        self.adapter_items.insert(key, i);
        self.out.body_instances.push(i);
        self.out.instances.push(super::Instance {
            def: method,
            body,
            index: self.ordinary + i,
            item: member.item,
            ident: List::EMPTY,
        });
        *self.active.entry(method).or_insert(0) += 1;
        self.plan_copy(List::EMPTY)?;
        Ok(Some((
            crate::lowir::SYM_INST + i,
            Some(Frame::new(body, i)),
        )))
    }
}

/// A body of one block.
struct Straight<'b> {
    b: &'b mut crate::bodies::Bodies,
    record: BodyRecord,
}

impl<'b> Straight<'b> {
    /// A body of `def` at `source` with signature `signature`, its
    /// parameters `params` the first locals.
    fn new(
        b: &'b mut crate::bodies::Bodies,
        (def, source): (u32, (u32, u32)),
        (signature, params, result): (TyId, &[TyId], TyId),
    ) -> Self {
        let record = BodyRecord {
            kind: BodyKind::Function { signature },
            def,
            result,
            source,
            locals: b.locals.len() as u32,
            values: b.values.len() as u32,
            stmts: b.stmts.len() as u32,
            blocks: b.blocks.len() as u32,
            projections: b.projections.len() as u32,
            closure: NONE,
            inline: NONE,
        };
        let mut maker = Straight { b, record };
        for (at, &ty) in (0..).zip(params) {
            maker.parameter(at, ty);
        }
        maker
    }

    /// The future `result` that owns the async closure of type `closure`
    /// at `place`, over the call's `inputs`.
    fn owning(
        &mut self,
        (closure, place): (TyId, Place),
        mut inputs: Vec<u32>,
        result: TyId,
    ) -> u32 {
        inputs.push(self.value(closure, Rvalue::Read(place)));
        let args = self.args(&inputs);
        let variant = NONE;
        self.value(result, Rvalue::Aggregate { variant, args })
    }

    fn push(&mut self, kind: StmtKind) {
        let source = self.record.source.1;
        self.b.stmts.push(Stmt { kind, source });
    }

    fn parameter(&mut self, at: u32, ty: TyId) {
        self.b.locals.push(Local {
            ty,
            role: Role::Parameter(at),
            def: NONE,
            parent: at.checked_sub(1).unwrap_or(NONE),
            source: self.record.source.1,
            mutable: false,
        });
        self.push(StmtKind::Live(at));
    }

    fn value(&mut self, ty: TyId, rvalue: Rvalue) -> u32 {
        let id = self.b.values.len() as u32 - self.record.values;
        self.b.values.push(Value { ty, rvalue });
        self.push(StmtKind::Value(id));
        id
    }

    fn project(&mut self, ty: TyId, base: Place, kind: ProjKind) -> Place {
        let id = self.b.projections.len() as u32 - self.record.projections;
        self.b.projections.push(Projection { ty, base, kind });
        self.push(StmtKind::Project(id));
        Place::Projection(id)
    }

    fn args(&mut self, inputs: &[u32]) -> u32 {
        let at = self.b.args.len() as u32;
        self.b.args.push(inputs.len() as u32);
        self.b.args.extend_from_slice(inputs);
        at
    }

    /// Ends the body, which gives `value`.
    fn finish(self, value: u32) -> u32 {
        let term = match self.record.result {
            ty::NEVER => Term::Unreachable,
            _ => Term::Return(value),
        };
        self.b.blocks.push(Block {
            first: self.record.stmts,
            end: self.b.stmts.len() as u32,
            term,
            source: self.record.source.1,
        });
        self.b.bodies.push(self.record);
        self.b.bodies.len() as u32 - 1
    }
}
