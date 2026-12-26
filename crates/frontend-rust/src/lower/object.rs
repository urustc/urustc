//! Trait objects: object references, vtables and virtual calls.
//!
//! An object reference is the course's 16-byte wide reference: the data
//! address, then the vtable address at byte 8 ([`super::wide`]). A vtable
//! is a read-only global `@rg.vtable.N`: the concrete type's destructor
//! glue (or `zero 8`), its size and alignment, one entry per method slot
//! of the object ([`crate::monomorphization`]'s layout and selections; `zero 8` for a
//! slot without a callable), then the address of each upcast table the
//! object's upcasts demand, in demand order.
//!
//! Tables are identified by their concrete type and object (regions
//! erased) and numbered as reserved: an unsizing borrow reserves its
//! table where it is lowered. When the function ends, each upcast it
//! first demanded (the latest first) reserves its target's table for
//! each table of its source (the latest first), then each table it
//! unsized to (the latest first) reserves its upcast tables; a table
//! reserved there reserves its own upcast tables at once, the latest
//! demanded first. Tables are built once the procedure worklist drains,
//! breadth first from the unsizing ones in reservation order through
//! their upcast tables; building demands the slot callables and the
//! destructor glue.
//!
//! A table unsized to takes its place among the globals there (data
//! globals are numbered by their places); any other when it is built.
//! A constant's data names a table by its object table selection
//! ([`Target::Table`]): reserved when the function using the constant
//! ends (before its upcasts; the latest built global's first, each
//! global's in its data's order), placed when the relocation is resolved.
//!
//! A call through an object is a call of the shim `@rg.virtual.S.K` (`S`
//! numbers the objects in first-call order, `K` is the slot): it loads the
//! data address and the slot's procedure from the vtable and calls it
//! indirectly with the data address as the receiver. A method whose `self`
//! is a struct (`Box<Self>`, `Pin<&mut Self>`) takes that struct over the
//! data address alone: such a struct is its one pointer, so the call's
//! holds the wide one at its start and the method's the thin one.

use std::collections::VecDeque;

use super::aggr::{Addr, At};
use super::consteval::{EResult, Eval, Stop};
use super::data::{Target, meta_table};
use super::func::Frame;
use super::{LResult, Lower, UNSUPPORTED};
use crate::bodies::Place;
use crate::lowered::{
    BinOp, DataItem, Global, Inst, Operand, Pred, SYM_INST, SYM_VIRTUAL, Sym, TABLE, Term, Ty, UnOp,
};
use crate::monomorphization::ObjectUse;
use crate::names::{FxMap, NONE};
use crate::types::Bits;
use crate::types::ty::{TyId, TyKind};

/// The vtable entries before the method slots: destructor, size, align.
pub(super) const HEADER: u64 = 3;

/// One reserved vtable.
#[derive(Clone, Copy, Debug)]
struct Table {
    concrete: TyId,
    object: TyId,
    /// The selected table whose slot callables it takes (an upcast
    /// table's are its source's).
    source: u32,
    /// Which view of the source's object it is, in a crate compiled
    /// apart ([`super::views`]).
    view: u32,
    state: u8,
    /// Its place among the globals, taken where it is first unsized to
    /// or else when it is built; [`NONE`] before.
    global: u32,
}

/// A table's states: reserved, queued to be built, built.
const RESERVED: u8 = 0;
const QUEUED: u8 = 1;
const BUILT: u8 = 2;

/// How a table is reserved: unsized to, named by a constant's data, or
/// an upcast's.
const COERCED: u8 = 0;
const REQUESTED: u8 = 1;
const UPCAST: u8 = 2;

/// The lowering's vtables and shims.
#[derive(Default)]
pub struct Objects {
    tables: Vec<Table>,
    ids: FxMap<(TyId, TyId), u32>,
    /// The tables of a crate compiled apart, by concrete type and trait
    /// application ([`super::views`]).
    pub(super) views: FxMap<(TyId, u32, crate::types::ty::List), u32>,
    /// Per object, its tables in reservation order.
    by_object: FxMap<TyId, Vec<u32>>,
    /// Per object, the objects its upcasts demand, in demand order.
    upcasts: FxMap<TyId, Vec<TyId>>,
    /// The unsizing tables to build, in reservation order.
    queue: VecDeque<u32>,
    /// The current function's first upcast demands and new unsizing
    /// tables, in lowering order.
    demands: Vec<(TyId, TyId)>,
    fresh: Vec<u32>,
    /// The tables the current function's constants' data name, each
    /// global's in reverse data order, the globals in build order:
    /// `(selected table, object)`.
    requests: Vec<(u32, TyId)>,
    requested: FxMap<(TyId, TyId), ()>,
    /// Per object, its shim number.
    shapes: FxMap<TyId, u32>,
    shims: FxMap<(TyId, u32), Sym>,
    /// Per shim, its call signature and slot.
    pub(super) signatures: Vec<(TyId, u32)>,
    /// Per shim, the references its receiver's pointer is loaded through
    /// to reach the object reference, for a callable object's shim (its
    /// signature then has no receiver); [`NONE`] for a method's.
    pub(super) depths: Vec<u32>,
    /// A callable object's shims by object shape, arguments and depth,
    /// numbered in demand order.
    callable_shims: FxMap<(crate::types::ty::List, crate::types::ty::List, u32), Sym>,
    callable_count: u32,
    /// Per concrete callable, its target shim, and per target shim its
    /// concrete callable ([`super::callable`]).
    pub(super) targets: FxMap<TyId, Sym>,
    pub(super) target_of: FxMap<u32, TyId>,
    /// The method shims of a source core's callable trait method: each
    /// spreads its rust-call argument tuple into the slot's inputs.
    spread: crate::names::FxSet<u32>,
    /// Per shim of a method that takes `self` by a struct, that struct
    /// over a sized type ([`crate::monomorphization::Mono::receivers`]).
    receivers: FxMap<u32, TyId>,
    /// Per shim of a tracked trait method, the method: the shim takes the
    /// caller location after its arguments and passes it on.
    pub(super) tracked: FxMap<u32, u32>,
    /// Per tracked procedure, its reification shim, and per shim its
    /// target and signature ([`super::caller`]).
    pub(super) reified: FxMap<Sym, Sym>,
    pub(super) reified_of: FxMap<u32, (Sym, TyId)>,
}

/// A struct or tuple around an unsized tail: the tail's static offset, the
/// static alignment around it, and the packing (0 for none).
pub(super) struct TailLayer {
    pub(super) offset: u64,
    pub(super) align: u32,
    pub(super) packed: u32,
}

impl Lower<'_> {
    /// The wide reference an unsizing or upcasting borrow value `value` of
    /// `place` (address `data`) builds, if `value` is one.
    pub(super) fn object_borrow(
        &mut self,
        frame: Frame,
        (value, place): (u32, Place),
        data: Operand,
        node: u32,
    ) -> LResult<Option<u32>> {
        if self.mono.objects.is_empty() {
            return Ok(None);
        }
        let Some(&usage) = self.mono.objects.get(&(frame.values as u32 + value)) else {
            return Ok(None);
        };
        let meta = match usage {
            ObjectUse::Coerce(_) => self.object_meta(frame, value).expect("an unsizing"),
            // The reborrow's pair, then its upcast table's.
            ObjectUse::Upcast { from, to } => {
                let pair = self.wide_borrow(frame, place, data, node)?;
                return Ok(Some(self.upcast_pair(frame, pair, (from, to))));
            }
            ObjectUse::Virtual { .. } => return Err(self.error(frame, node, UNSUPPORTED)),
        };
        Ok(Some(self.wide_with(frame, data, meta, Ty::Ptr)))
    }

    /// The object pointer an upcasting raw pointer conversion `value`
    /// builds from the pair in slot `pair` (`upcast-raw`), if it is
    /// one.
    pub(super) fn object_cast_upcast(
        &mut self,
        frame: Frame,
        value: u32,
        pair: u32,
    ) -> Option<u32> {
        if self.mono.objects.is_empty() || pair == NONE {
            return None;
        }
        let &ObjectUse::Upcast { from, to } =
            self.mono.objects.get(&(frame.values as u32 + value))?
        else {
            return None;
        };
        Some(self.upcast_pair(frame, pair, (from, to)))
    }

    /// A fresh object reference of the data address in slot `pair` and
    /// the upcast table its vtable holds for `from` to `to`.
    fn upcast_pair(&mut self, frame: Frame, pair: u32, (from, to): (TyId, TyId)) -> u32 {
        let data = self.load(Ty::Ptr, pair);
        let at = self.slot_field(pair, self.word_align(), self.word_size());
        let table = self.load_at(frame, Ty::Ptr, at);
        let table = self.upcast_table(table, (from, to));
        self.wide_with(frame, data, table, Ty::Ptr)
    }

    /// The table an object pointer's struct unsizing `value` gives its
    /// source's vtable `table` (alloc's `Box<dyn Error + Send + Sync>` to
    /// `Box<dyn Error>`): its upcast table when `value` upcasts, else
    /// `table` itself.
    pub(super) fn struct_upcast_table(
        &mut self,
        frame: Frame,
        value: u32,
        table: Operand,
    ) -> Operand {
        match self.mono.objects.get(&(frame.values as u32 + value)) {
            Some(&ObjectUse::Upcast { from, to }) => self.upcast_table(table, (from, to)),
            _ => table,
        }
    }

    /// The upcast table for `to` that vtable `table` of object `from`
    /// holds.
    fn upcast_table(&mut self, table: Operand, (from, to): (TyId, TyId)) -> Operand {
        if self.k.separate() {
            return self.view_upcast(table, (from, to));
        }
        let offset = self.upcast_offset(from, to);
        let at = self.temp();
        let offset = self.p.int(u128::from(offset));
        self.emit(Inst::Index {
            dst: at,
            base: table,
            offset,
        });
        let dst = self.temp();
        self.emit(Inst::LoadPtr {
            dst,
            ty: Ty::Ptr,
            ptr: Operand::Temp(at),
        });
        Operand::Temp(dst)
    }

    /// The address of field `ordinal` of a struct place of `base_ty` at
    /// `base` when the field (of type `field`) is unsized with an object
    /// tail whose vtable is `table`: the end of the fields before it
    /// rounded up to the vtable's alignment, or to the field's own static
    /// one when larger, recomputed at each projection (`storage/tails`).
    /// `None` for any other field; the base itself when no field precedes
    /// it.
    pub(super) fn object_field(
        &mut self,
        frame: Frame,
        base: At,
        (base_ty, ordinal, field): (TyId, u32, TyId),
        table: Operand,
    ) -> Option<At> {
        let layout = self.typed.layouts.get(field);
        if layout.is_sized() || self.meta_ty(field) != Ty::Ptr {
            return None;
        }
        let at = At {
            align: layout.align.max(1),
            ..base
        };
        let end = self.fields_end(base_ty, ordinal)?;
        if end == 0 {
            return Some(at);
        }
        let offset = self.object_tail_offset(table, end, (base_ty, field));
        let p = self.ptr(frame, base);
        let dst = self.temp();
        self.emit(Inst::Index {
            dst,
            base: p,
            offset,
        });
        Some(At {
            addr: Addr::Ptr(Operand::Temp(dst)),
            ..at
        })
    }

    /// The end of the fields before the last, field `ordinal`, of struct
    /// `ty`.
    pub(super) fn fields_end(&self, ty: TyId, ordinal: u32) -> Option<u64> {
        if ordinal == 0 {
            return Some(0);
        }
        let adts = &self.typed.adts;
        let first = adts.adts[adts.of_ty(&self.typed.types, ty)? as usize].first;
        let fields = adts.variant_fields(first).iter().map(|f| f.ty);
        Some(self.typed.layouts.prefix_end(ty, fields))
    }

    /// The offset of object tail `tail` of struct `base_ty` after `end`
    /// bytes of fields: `end` rounded up to the alignment vtable `table`
    /// records, or to the tail's own static one when larger, at most what
    /// the structs around the object pack to.
    pub(super) fn object_tail_offset(
        &mut self,
        table: Operand,
        end: u64,
        (base_ty, tail): (TyId, TyId),
    ) -> Operand {
        let slot = self.temp();
        let header = self.p.int(u128::from(2 * self.word_size()));
        self.emit(Inst::Index {
            dst: slot,
            base: table,
            offset: header,
        });
        let dst = self.temp();
        self.emit(Inst::LoadPtr {
            dst,
            ty: self.word,
            ptr: Operand::Temp(slot),
        });
        let mut align = Operand::Temp(dst);
        let (layers, _) = self.tail_layers(tail);
        let static_align = self.typed.layouts.get(tail).align;
        if layers.iter().any(|l| l.packed != 0) {
            for l in layers.iter().rev() {
                align = self.layer_align(align, l.packed, l.align);
            }
        } else if static_align > 1 {
            // The larger alignment, branch-free: `a ^ ((a ^ s) & -(a < s))`.
            let s = self.p.int(u128::from(static_align));
            let below = self.cmp(Pred::Ult, self.word, align, s);
            let below = self.truth_word(below);
            let zero = self.p.int(0);
            let mask = self.bin(BinOp::Sub, self.word, zero, below);
            let s = self.p.int(u128::from(static_align));
            let differ = self.bin(BinOp::Xor, self.word, align, s);
            let pick = self.bin(BinOp::And, self.word, differ, mask);
            align = self.bin(BinOp::Xor, self.word, align, pick);
        }
        let adts = &self.typed.adts;
        let base = adts.of_ty(&self.typed.types, base_ty);
        if let Some(packed @ 1..) = base.map(|a| adts.adts[a as usize].repr.packed) {
            align = self.layer_align(align, packed, 0);
        }
        let one = self.p.int(1);
        let less = self.bin(BinOp::Sub, self.word, align, one);
        let end = self.p.int(u128::from(end));
        let up = self.bin(BinOp::Add, self.word, end, less);
        let mask = self.unary_op(UnOp::BitNot, self.word, less);
        self.bin(BinOp::And, self.word, up, mask)
    }

    /// The structs and tuples around the unsized end of `ty`, outermost
    /// first, and that end.
    pub(super) fn tail_layers(&self, ty: TyId) -> (Vec<TailLayer>, TyId) {
        let (types, adts, layouts) = (&self.typed.types, &self.typed.adts, &self.typed.layouts);
        let (mut layers, mut tail) = (Vec::new(), ty);
        loop {
            // The position and type of the last field, and the packing.
            let last = match types.kind(tail) {
                TyKind::Tuple(items) => {
                    let items = types.list(items);
                    items.last().map(|&t| (items.len() - 1, t, 0))
                }
                _ => adts.of_ty(types, tail).and_then(|a| {
                    let a = &adts.adts[a as usize];
                    let fields = adts.variant_fields(a.first);
                    let last = fields.last().filter(|_| !a.is_enum && !a.is_union)?;
                    Some((fields.len() - 1, last.ty, a.repr.packed))
                }),
            };
            let Some((at, inner, packed)) = last else {
                return (layers, tail);
            };
            layers.push(TailLayer {
                offset: layouts.offset(tail, at as u32),
                align: layouts.get(tail).align.max(1),
                packed,
            });
            tail = types.find_erased(inner).unwrap_or(inner);
        }
    }

    /// The vtable address an unsizing value `value` builds its object
    /// reference or pointer with, if it is one.
    pub(super) fn object_meta(&mut self, frame: Frame, value: u32) -> Option<Operand> {
        if self.mono.objects.is_empty() {
            return None;
        }
        let &ObjectUse::Coerce(table) = self.mono.objects.get(&(frame.values as u32 + value))?
        else {
            return None;
        };
        let object = self.mono.tables[table as usize].object;
        let global = self.materialize_table(table, object);
        let dst = self.temp();
        self.emit(Inst::DataAddr { dst, data: global });
        Some(Operand::Temp(dst))
    }

    /// Reserves the table of `(concrete, object)` taking selected table
    /// `source`'s callables. An unsizing one (`coerced`) is queued to be
    /// built and, like one a constant's data names (`requested`),
    /// reserves its upcast tables when its function ends; any other new
    /// one reserves them now, the latest demanded first.
    fn reserve_table(
        &mut self,
        (concrete, object): (TyId, TyId),
        source: u32,
        coerced: bool,
    ) -> u32 {
        self.reserve_as(
            (concrete, object),
            source,
            if coerced { COERCED } else { UPCAST },
        )
    }

    fn reserve_as(&mut self, (concrete, object): (TyId, TyId), source: u32, how: u8) -> u32 {
        let id = match self.objects.ids.get(&(concrete, object)) {
            Some(&id) => id,
            None => {
                let id = self.objects.tables.len() as u32;
                self.objects.tables.push(Table {
                    concrete,
                    object,
                    source,
                    view: 0,
                    state: RESERVED,
                    global: NONE,
                });
                self.objects.ids.insert((concrete, object), id);
                self.objects.by_object.entry(object).or_default().push(id);
                if how == UPCAST {
                    self.reserve_upcasts(id);
                } else {
                    self.objects.fresh.push(id);
                }
                id
            }
        };
        if how == COERCED && self.objects.tables[id as usize].state == RESERVED {
            self.objects.tables[id as usize].state = QUEUED;
            self.objects.queue.push_back(id);
        }
        id
    }

    /// Adds a table to be built, its place among the globals open.
    pub(super) fn push_table(&mut self, pair: (TyId, TyId), source: u32, view: u32) -> u32 {
        let id = self.objects.tables.len() as u32;
        self.objects.tables.push(Table {
            concrete: pair.0,
            object: pair.1,
            source,
            view,
            state: QUEUED,
            global: NONE,
        });
        self.objects.queue.push_back(id);
        id
    }

    /// The global of the table of selected table `source`'s concrete type
    /// for `object`, reserved (to be built) and placed among the globals
    /// here if new.
    pub(super) fn materialize_table(&mut self, source: u32, object: TyId) -> u32 {
        let concrete = self.mono.tables[source as usize].concrete;
        let id = match self.k.separate() {
            true => self.view_table(source, self.view_for(source, object)),
            false => self.reserve_table((concrete, object), source, true),
        };
        let align = self.word_align();
        let t = &mut self.objects.tables[id as usize];
        if t.global == NONE {
            t.global = self.p.globals.len() as u32;
            self.p.globals.push(Global {
                size: 0,
                align,
                items: 0,
                items_end: 0,
                writable: false,
                thread_local: false,
                table: id,
                name: u32::MAX,
                declare: false,
                weak: false,
            });
        }
        t.global
    }

    /// Notes the table of selected table `source`'s concrete type for
    /// `object` that a constant's data names: reserved when the function
    /// ends (the latest named first), placed among the globals when its
    /// relocation is resolved.
    pub(super) fn request_table(&mut self, source: u32, object: TyId) {
        if self.k.separate() {
            return;
        }
        let concrete = self.mono.tables[source as usize].concrete;
        if !self.objects.ids.contains_key(&(concrete, object))
            && self
                .objects
                .requested
                .insert((concrete, object), ())
                .is_none()
        {
            self.objects.requests.push((source, object));
        }
    }

    /// The number of table requests so far: a data global's are those
    /// after its mark ([`Lower::order_requests`]).
    pub(super) fn request_mark(&self) -> usize {
        self.objects.requests.len()
    }

    /// Orders the table requests a data global made since `mark` so that
    /// the function's end reserves them in data order (reference: `static
    /// XS: [&dyn A; 3] = [&5u8, &7u16, &1u32]` numbers the `u8`, `u16`
    /// and `u32` tables 0, 1, 2; two constants, the latest named first).
    pub(super) fn order_requests(&mut self, mark: usize) {
        self.objects.requests[mark..].reverse();
    }

    /// The global of the table of selected table `source`'s concrete type
    /// for `object`, if placed.
    pub(super) fn table_global(&self, source: u32, object: TyId) -> Option<u32> {
        let selected = &self.mono.tables[source as usize];
        let id = match self.k.separate() {
            true => {
                let view = self.view_for(source, object) as usize;
                let view = &self.mono.views[&selected.object][view];
                let key = (selected.concrete, view.trait_def, view.args);
                *self.objects.views.get(&key)?
            }
            false => *self.objects.ids.get(&(selected.concrete, object))?,
        };
        Some(self.objects.tables[id as usize].global).filter(|&g| g != NONE)
    }

    /// The vtable relocation target constant value `v` of `e`'s body of
    /// type `t` holds, if it is an object reference or pointer: its
    /// unsizing's table, its upcast's target table from the source's
    /// (`meta` holds the source's target), or the source's own.
    pub(super) fn ev_table(
        &mut self,
        e: &Eval,
        v: u32,
        t: TyId,
        meta: u64,
    ) -> EResult<Option<u32>> {
        if self.mono.objects.is_empty() || !self.is_wide(t) {
            return Ok(None);
        }
        let (TyKind::Reference { referent, .. }
        | TyKind::Pointer {
            pointee: referent, ..
        }) = self.typed.types.kind(t)
        else {
            return Ok(None);
        };
        if self.meta_ty(referent) != Ty::Ptr {
            return Ok(None);
        }
        let source = || match meta_table(meta).map(|t| &self.data.targets[t as usize]) {
            Some(&Target::Table(source, object)) => Ok((source, object)),
            _ => Err(Stop::Unsupported),
        };
        let (source, object) = match self.mono.objects.get(&(e.frame.values as u32 + v)) {
            Some(&ObjectUse::Coerce(table)) => (table, self.mono.tables[table as usize].object),
            Some(&ObjectUse::Upcast { to, .. }) => (source()?.0, to),
            _ => source()?,
        };
        Ok(Some(self.target(Target::Table(source, object))))
    }

    /// Reserves table `id`'s upcast tables, the latest demanded first.
    fn reserve_upcasts(&mut self, id: u32) {
        let t = self.objects.tables[id as usize];
        let targets = self
            .objects
            .upcasts
            .get(&t.object)
            .cloned()
            .unwrap_or_default();
        for &to in targets.iter().rev() {
            self.reserve_table((t.concrete, to), t.source, false);
        }
    }

    /// The vtable offset of object `from`'s pointer to its upcast table
    /// for `to`, numbered in demand order.
    fn upcast_offset(&mut self, from: TyId, to: TyId) -> u64 {
        let slots = self.mono.layouts.get(&from).map_or(0, Vec::len) as u64;
        let targets = self.objects.upcasts.entry(from).or_default();
        let at = match targets.iter().position(|&o| o == to) {
            Some(at) => at,
            None => {
                targets.push(to);
                self.objects.demands.push((from, to));
                targets.len() - 1
            }
        };
        self.word_size() * (HEADER + slots + at as u64)
    }

    /// Ends a function's table reservations: each upcast it first
    /// demanded, the latest first, reserves its target's table for each
    /// table of its source, the latest first; then each table it unsized
    /// to, the latest first, reserves its upcast tables.
    pub(super) fn end_tables(&mut self) {
        if self.objects.demands.is_empty()
            && self.objects.fresh.is_empty()
            && self.objects.requests.is_empty()
        {
            return;
        }
        let requests = std::mem::take(&mut self.objects.requests);
        self.objects.requested.clear();
        for &(source, object) in requests.iter().rev() {
            let concrete = self.mono.tables[source as usize].concrete;
            self.reserve_as((concrete, object), source, REQUESTED);
        }
        let demands = std::mem::take(&mut self.objects.demands);
        for &(from, to) in demands.iter().rev() {
            let sources = self
                .objects
                .by_object
                .get(&from)
                .cloned()
                .unwrap_or_default();
            for &id in sources.iter().rev() {
                let t = self.objects.tables[id as usize];
                self.reserve_table((t.concrete, to), t.source, false);
            }
        }
        let fresh = std::mem::take(&mut self.objects.fresh);
        for &id in fresh.iter().rev() {
            self.reserve_upcasts(id);
        }
    }

    /// The shim symbol of a call value `callee` through an object, if it
    /// is one; `signature` is the call's.
    pub(super) fn virtual_callee(
        &mut self,
        frame: Frame,
        callee: u32,
        signature: TyId,
    ) -> Option<Sym> {
        if self.mono.objects.is_empty() {
            return None;
        }
        let &ObjectUse::Virtual { object, slot } =
            self.mono.objects.get(&(frame.values as u32 + callee))?
        else {
            return None;
        };
        if let Some(&sym) = self.objects.shims.get(&(object, slot)) {
            return Some(sym);
        }
        let next = self.objects.shapes.len() as u32;
        let shape = *self.objects.shapes.entry(object).or_insert(next);
        let sym = SYM_VIRTUAL + self.p.symbols.virtuals.len() as u32;
        if self.rust_call_slot(object, slot) {
            self.objects
                .spread
                .insert(self.objects.signatures.len() as u32);
        }
        self.p.symbols.virtuals.push((shape, slot));
        if let Some(&receiver) = self.mono.receivers.get(&(object, slot)) {
            let n = self.objects.signatures.len() as u32;
            self.objects.receivers.insert(n, receiver);
        }
        let method = self.mono.layouts[&object][slot as usize].method;
        if self.typed.callers.tracked.contains_key(&method) {
            let n = self.objects.signatures.len() as u32;
            self.objects.tracked.insert(n, method);
        }
        self.objects.signatures.push((signature, slot));
        self.objects.depths.push(NONE);
        self.objects.shims.insert((object, slot), sym);
        self.demand.queue.push_back(sym);
        Some(sym)
    }

    /// The shim of a call of callable object `object` whose receiver is
    /// `borrows` references to it: an object reference is passed by
    /// address and a reference to one as itself, both reaching the
    /// object reference; each further reference is loaded through. The
    /// shim calls the slot of the object's strongest callable kind
    /// `kind`.
    pub(super) fn callable_virtual(
        &mut self,
        object: TyId,
        borrows: u32,
        (signature, kind): (TyId, u8),
    ) -> Sym {
        let depth = borrows.saturating_sub(2);
        let TyKind::Dynamic { shape, targs, .. } = self.typed.types.kind(object) else {
            unreachable!("a callable object");
        };
        if let Some(&sym) = self.objects.callable_shims.get(&(shape, targs, depth)) {
            return sym;
        }
        let sym = SYM_VIRTUAL + self.p.symbols.virtuals.len() as u32;
        self.p.symbols.virtuals.push((
            crate::lowered::CALLABLE_VIRTUAL,
            self.objects.callable_count,
        ));
        self.objects.callable_count += 1;
        let slot = self.callable_slot_of(object, kind);
        self.objects.signatures.push((signature, slot));
        self.objects.depths.push(depth);
        self.objects
            .callable_shims
            .insert((shape, targs, depth), sym);
        self.demand.queue.push_back(sym);
        sym
    }

    /// The address of the shim an object's method item value `item`
    /// reifies to as a function pointer of type `signature`, if it is one.
    pub(super) fn virtual_address(
        &mut self,
        frame: Frame,
        item: u32,
        signature: TyId,
    ) -> Option<Operand> {
        let sym = self.virtual_callee(frame, item, signature)?;
        // A function pointer passes no location.
        let item = self.val(frame, item).0;
        let sym = self.reified_shim(sym, item).unwrap_or(sym);
        let dst = self.temp();
        self.emit(Inst::Addr { dst, sym });
        Some(Operand::Temp(dst))
    }

    /// Builds the queued tables breadth first through their upcast
    /// tables, demanding their callables.
    pub(super) fn build_tables(&mut self) {
        while let Some(id) = self.objects.queue.pop_front() {
            let t = self.objects.tables[id as usize];
            if t.state == BUILT {
                continue;
            }
            self.objects.tables[id as usize].state = BUILT;
            let items = self.p.data.len() as u32;
            let selected = &self.mono.tables[t.source as usize];
            let drop = selected.drop;
            // An upcast table's callables are its source's, by method and
            // trait arguments.
            let separate = self.k.separate();
            let callables: Vec<(u32, u32)> = match self.mono.layouts.get(&t.object) {
                // (Listed by the source's slots: a target is its slot's.)
                _ if separate => {
                    let view = &self.mono.views[&t.object][t.view as usize];
                    (view.slots.iter())
                        .map(|&slot| selected.slots[slot as usize])
                        .collect()
                }
                _ if selected.object == t.object => selected.slots.clone(),
                Some(layout) => {
                    let source = self
                        .mono
                        .layouts
                        .get(&selected.object)
                        .map_or(&[][..], Vec::as_slice);
                    let by_slot: FxMap<(u32, crate::types::ty::List), u32> = source
                        .iter()
                        .zip(&selected.slots)
                        .map(|(s, &(_, sym))| ((s.method, s.args), sym))
                        .collect();
                    layout
                        .iter()
                        .map(|s| {
                            let sym = by_slot.get(&(s.method, s.args)).copied();
                            (s.method, sym.unwrap_or(NONE))
                        })
                        .collect()
                }
                None => Vec::new(),
            };
            match drop {
                NONE => self.p.data.push(DataItem::Zero(self.word_size())),
                n => {
                    self.demand_glue(n, false);
                    self.p
                        .data
                        .push(DataItem::Function(crate::lowered::SYM_DROP + n));
                }
            }
            let layout = self.typed.layouts.get(t.concrete);
            for v in [layout.size, u64::from(layout.align)] {
                let bits = Bits::new(u128::from(v));
                let ty = self.word;
                self.p.data.push(DataItem::Scalar { ty, bits });
            }
            for (at, (method, sym)) in callables.into_iter().enumerate() {
                if sym == NONE {
                    self.p.data.push(DataItem::Zero(self.word_size()));
                    continue;
                }
                // A callable object's target.
                let sym = match sym {
                    crate::monomorphization::CALLABLE_SLOT => {
                        let at = match separate {
                            true => self.mono.views[&t.object][t.view as usize].slots[at] as usize,
                            false => at,
                        };
                        match self.callable_entry(t.concrete, (t.object, at)) {
                            Ok(sym) => sym,
                            Err(_) => {
                                self.p.data.push(DataItem::Zero(self.word_size()));
                                continue;
                            }
                        }
                    }
                    // An impl's own tracking is its shim's to satisfy: a call
                    // through the object passes a location only for a tracked
                    // trait method.
                    sym if self.typed.callers.tracked.contains_key(&method) => sym,
                    sym => self.reified_slot(sym),
                };
                // (A provider-compiled method is its declaration, core.)
                if (SYM_INST..crate::lowered::SYM_DROP).contains(&sym)
                    || crate::lowered::is_closure(sym)
                    || self.body_of.get(sym as usize).is_some_and(|&at| at != NONE)
                    || self.mono.declared.contains_key(&sym)
                {
                    self.demand_proc(sym);
                }
                self.p.data.push(DataItem::Function(sym));
            }
            if separate {
                self.push_views(t.source, t.view);
            }
            let targets = self
                .objects
                .upcasts
                .get(&t.object)
                .cloned()
                .unwrap_or_default();
            for to in targets {
                let target = self.reserve_table((t.concrete, to), t.source, false);
                if self.objects.tables[target as usize].state == RESERVED {
                    self.objects.tables[target as usize].state = QUEUED;
                    self.objects.queue.push_back(target);
                }
                self.p.data.push(DataItem::Addr {
                    global: TABLE + target,
                    addend: 0,
                });
            }
            let items_end = self.p.data.len() as u32;
            let global = Global {
                size: self.word_size() * u64::from(items_end - items),
                align: self.word_align(),
                items,
                items_end,
                writable: false,
                thread_local: false,
                table: id,
                name: u32::MAX,
                declare: false,
                weak: false,
            };
            match t.global {
                NONE => {
                    self.objects.tables[id as usize].global = self.p.globals.len() as u32;
                    self.p.globals.push(global);
                }
                at => self.p.globals[at as usize] = global,
            }
            // A table's new callables (and theirs) are lowered before the
            // next table is built (`captured-dispatch/generic-weaker`: each
            // table's adapter, then its closure instance).
            if !self.demand.queue.is_empty() {
                return;
            }
        }
    }

    /// Emits shim `n`: the slot's procedure loaded from the receiver's
    /// vtable, called with its data address and the other arguments.
    pub(super) fn shim(&mut self, n: u32) -> LResult<()> {
        let (signature, slot) = self.objects.signatures[n as usize];
        let depth = self.objects.depths[n as usize];
        let TyKind::Function { params, result, .. } = self.typed.types.kind(signature) else {
            return Err(super::LowerError::new(0, 0, UNSUPPORTED));
        };
        let unsupported = || super::LowerError::new(0, 0, UNSUPPORTED);
        let result = self.repr(result).ok_or_else(unsupported)?;
        let mut kinds = Vec::new();
        // A callable object's receiver is not in its signature.
        if depth != NONE {
            kinds.push(Some(Ty::Ptr));
        }
        // A by-value object receiver is its wide pointer's address.
        for &p in self.typed.types.list(params) {
            kinds.push(match self.typed.types.kind(p) {
                TyKind::Dynamic { .. } => Some(Ty::Ptr),
                _ => self.repr(p).ok_or_else(unsupported)?.abi(),
            });
        }
        if self.objects.tracked.contains_key(&n) {
            kinds.push(Some(Ty::Ptr));
        }
        let spread = self.objects.spread.contains(&n);
        // Whether the procedures take `self` by a struct's address.
        let receiver = self.objects.receivers.get(&n).copied();
        let by_address = match receiver.map(|t| self.repr(t).ok_or_else(unsupported)) {
            Some(repr) => match repr? {
                super::aggr::Repr::Obj {
                    size,
                    align,
                    abi: None,
                } => Some((size, align)),
                _ => None,
            },
            None => None,
        };
        self.begin();
        let first = self.p.types.len() as u32;
        let out = result.out_pointer();
        if out {
            self.push_result_place();
        }
        self.p.types.extend(kinds.iter().flatten().copied());
        let count = self.p.types.len() as u32 - first;
        let mut receiver = Operand::Param(u32::from(out));
        // A wide receiver that passes whole ([`super::compact`]) is read
        // through a slot of its own.
        if let Some(Some(ty)) = kinds.first().copied()
            && ty == self.wide_scalar()
        {
            let slot = self.wide_slot();
            self.emit(Inst::Store {
                ty,
                value: receiver,
                slot,
            });
            receiver = self.slot_addr(slot);
        }
        for _ in 0..if depth == NONE { 0 } else { depth } {
            let dst = self.temp();
            self.emit(Inst::LoadPtr {
                dst,
                ty: Ty::Ptr,
                ptr: receiver,
            });
            receiver = Operand::Temp(dst);
        }
        let data = self.temp();
        self.emit(Inst::LoadPtr {
            dst: data,
            ty: Ty::Ptr,
            ptr: receiver,
        });
        let meta = self.temp();
        let word = self.p.int(u128::from(self.word_size()));
        self.emit(Inst::Index {
            dst: meta,
            base: receiver,
            offset: word,
        });
        let table = self.temp();
        self.emit(Inst::LoadPtr {
            dst: table,
            ty: Ty::Ptr,
            ptr: Operand::Temp(meta),
        });
        let entry = self.temp();
        let offset = self
            .p
            .int(u128::from(self.word_size() * (HEADER + u64::from(slot))));
        self.emit(Inst::Index {
            dst: entry,
            base: Operand::Temp(table),
            offset,
        });
        let callee = self.temp();
        self.emit(Inst::LoadPtr {
            dst: callee,
            ty: Ty::Ptr,
            ptr: Operand::Temp(entry),
        });
        let start = self.p.args.len();
        let sig = self.p.types.len() as u32;
        if out {
            self.p.args.push(Operand::Param(0));
            self.push_result_place();
        }
        let receiver = match by_address {
            Some((size, align)) => {
                let held = self.obj_slot(size, align);
                let ptr = self.slot_addr(held);
                self.emit(Inst::StorePtr {
                    ty: Ty::Ptr,
                    value: Operand::Temp(data),
                    ptr,
                });
                ptr
            }
            None => Operand::Temp(data),
        };
        self.p.args.push(receiver);
        self.p.types.push(Ty::Ptr);
        // A spread argument tuple is the last parameter, if any.
        let forwarded = count - u32::from(spread && kinds.last().is_some_and(Option::is_some));
        for at in u32::from(out) + 1..forwarded {
            self.p.args.push(Operand::Param(at));
            let ty = self.p.types[(first + at) as usize];
            self.p.types.push(ty);
        }
        if spread {
            let &tuple = self
                .typed
                .types
                .list(params)
                .last()
                .ok_or_else(unsupported)?;
            self.spread_tuple(
                tuple,
                (forwarded < count).then_some(Operand::Param(forwarded)),
            )?;
        }
        let passed = (self.p.args.len() - start) as u32;
        let call = self.call_site(Operand::Temp(callee), passed, sig, false);
        let ret = if out { None } else { result.abi() };
        match ret {
            None => {
                self.emit(Inst::Call {
                    dst: 0,
                    ret: Ty::Void,
                    call,
                });
                self.terminate(Term::ReturnVoid);
            }
            Some(ty) => {
                let dst = self.temp();
                self.emit(Inst::Call { dst, ret: ty, call });
                self.terminate(Term::Return {
                    ty,
                    value: Operand::Temp(dst),
                });
            }
        }
        self.finish(
            SYM_VIRTUAL + n,
            first,
            count,
            ret.unwrap_or(Ty::Void),
            false,
            false,
        );
        Ok(())
    }
}
