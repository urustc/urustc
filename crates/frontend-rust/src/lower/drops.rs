//! Destruction lowering (PA17): a body's elaborated `drop` statements,
//! its drop flags, and the shared `rg.drop.N` glue procedures.
//!
//! A flag is a `u8` slot after the body's local slots. A flagged
//! destruction tests its flag first (`[drop, join]` labels) and forms
//! the place's address inside. Glue takes the value's address: an
//! aggregate's custom destructor runs first, then its fields in
//! declaration order (an enum's active variant's, by one tag load and a
//! chain of comparisons whose continuation label comes first), a tuple's
//! elements in order, and a nonempty array's elements by one counted
//! loop (a one-element array's directly).

use super::aggr::At;
use super::cleanup::{Loop, Step};
use super::func::Frame;
use super::unwind::Group;
use super::{LResult, Lower};
use crate::bodies::{Place, StmtKind};
use crate::drops::{Op, Pointee, RecipeKind, Recipes};
use crate::lowir::{BinOp, Inst, Operand, Pred, SYM_DROP, Term, Ty};
use crate::names::NONE;
use crate::types::ty::{TyId, TyKind};

/// What a destruction's parts are addressed from: the dropped place
/// (with its statement's source), formed again per part, or an enum's
/// address already formed for its tag load (the reference addresses a
/// variant's fields from it).
#[derive(Clone, Copy)]
pub(super) enum Base {
    Place(Place, u32),
    At(At),
}

impl Lower<'_> {
    /// The flag slots of body `at`, after its local slots.
    pub(super) fn flag_slots(&mut self, at: usize) {
        let flags = self.plan.bodies.get(at).map_or(0, |b| b.flags);
        self.f.flag_base = self.f.slot_types.len() as u32;
        for _ in 0..flags {
            self.slot(Ty::U8);
        }
    }

    /// The flag stores after statement `stmt` (or the entry).
    pub(super) fn flag_events(&mut self, stmt: u32) {
        let at = self.f.body;
        if self.plan.bodies.get(at).is_none_or(|b| b.flags == 0) {
            return;
        }
        let plan = self.plan;
        for e in plan.events_at(at, stmt) {
            self.emit(Inst::Store {
                ty: Ty::U8,
                value: Operand::Int(u32::from(e.value)),
                slot: self.f.flag_base + e.flag,
            });
        }
    }

    /// Lowers `drop` statement `at`.
    pub(super) fn drop_stmt(&mut self, frame: Frame, at: u32) -> LResult<()> {
        let stmt = self.b.stmts[at as usize];
        let StmtKind::Drop { place, .. } = stmt.kind else {
            unreachable!("a drop statement");
        };
        let Some(op) = self.plan.op(self.f.body, at) else {
            return Ok(());
        };
        self.lower_op(frame, Base::Place(place, stmt.source), 0, op)
    }

    fn base_at(&mut self, frame: Frame, base: Base) -> LResult<At> {
        match base {
            Base::Place(place, source) => self.place_at(frame, place, source),
            Base::At(at) => Ok(at),
        }
    }

    /// Lowers `op` for the value `offset` bytes into `place`: a part's
    /// address is formed before its flag test and materialized at its
    /// glue call.
    pub(super) fn lower_op(
        &mut self,
        frame: Frame,
        base: Base,
        offset: u64,
        op: Op,
    ) -> LResult<()> {
        match op {
            Op::Whole { recipe, flag } => {
                let at = self.base_at(frame, base)?;
                let at = self.offset_at(frame, at, offset);
                let join = self.flag_test(flag);
                // The elements a slice reference has left (PA44).
                if self.plan.recipes.list[recipe as usize].kind == RecipeKind::Slice
                    && let Base::Place(place, node) = base
                {
                    let data = self.ptr(frame, at);
                    let len = self.place_len(frame, place, node)?;
                    self.call_wide_glue(recipe, data, len);
                } else {
                    let ptr = self.glue_ptr(frame, at, recipe);
                    self.call_glue(recipe, ptr);
                }
                self.flag_join(join);
            }
            Op::Elements { first, end } => {
                for at in first..end {
                    let part = self.plan.parts[at as usize];
                    self.lower_element(frame, base, offset + part.offset, part.op)?;
                }
            }
            Op::Interval {
                lo,
                hi,
                recipe,
                flag,
            } => {
                let elem = self.plan.recipes.list[recipe as usize].ty;
                let stride = self.typed.layouts.get(elem).size;
                if hi - lo == 1 {
                    // One element is destroyed directly.
                    let op = Op::Whole { recipe, flag };
                    return self.lower_element(frame, base, offset + lo * stride, op);
                }
                let join = self.flag_test(flag);
                let hi = self.p.int(u128::from(hi));
                self.element_loop(lo, hi, stride, recipe, |me| {
                    let at = me.base_at(frame, base)?;
                    let at = me.offset_at(frame, at, offset);
                    Ok(me.ptr(frame, at))
                })?;
                self.flag_join(join);
            }
            Op::Nothing => {
                let at = self.base_at(frame, base)?;
                self.offset_at(frame, at, offset);
            }
            Op::Fields { first, end } => {
                for at in first..end {
                    let part = self.plan.parts[at as usize];
                    self.lower_op(frame, base, offset + part.offset, part.op)?;
                }
            }
            Op::Variants { first, end, flag } => {
                self.lower_variants(frame, base, offset, (first, end), flag)?;
            }
            Op::Box {
                first,
                recipe,
                flag,
            } => {
                let at = self.base_at(frame, base)?;
                let at = self.offset_at(frame, at, offset);
                let join = self.flag_test(flag);
                let ptr = self.ptr(frame, at);
                let data = self.load_ptr(Ty::Ptr, ptr);
                let pointee = self.plan.recipes.list[recipe as usize].ty;
                let align = match self.box_pointee(pointee) {
                    Some(t) => self.typed.layouts.get(t).align.max(1),
                    None => 1,
                };
                let inner = super::aggr::At {
                    addr: super::aggr::Addr::Ptr(data),
                    align,
                };
                match self.plan.parts[first as usize].op {
                    Op::Whole { recipe, flag }
                        if let content = self.plan.recipes.list[recipe as usize].ty
                            && !self.typed.layouts.get(content).is_sized() =>
                    {
                        let join = self.flag_test(flag);
                        let meta = self.offset_ptr(ptr, 8);
                        let meta = self.load_ptr(self.meta_ty(content), meta);
                        self.unsized_drop(recipe, data, meta);
                        self.flag_join(join);
                    }
                    op => self.lower_op(frame, Base::At(inner), 0, op)?,
                }
                let RecipeKind::Adt(adt) = self.plan.recipes.list[recipe as usize].kind else {
                    unreachable!("a box's aggregate recipe");
                };
                let mut parts = self.plan.recipes.parts_of(recipe).iter();
                self.glue_adt(recipe, adt, pointee, ptr, (&mut parts, false));
                self.flag_join(join);
            }
        }
        Ok(())
    }

    /// Destroys the unsized value of `recipe` at `data` with metadata
    /// `meta`: a `Box`'s content that a call through it may have moved out
    /// (`if c { b(); }` for `b: Box<dyn FnOnce()>`).
    fn unsized_drop(&mut self, recipe: u32, data: Operand, meta: Operand) {
        let ty = self.plan.recipes.list[recipe as usize].ty;
        match self.typed.types.kind(ty) {
            crate::types::ty::TyKind::Dynamic { .. } => self.object_drop(data, meta),
            _ => self.call_wide_glue(recipe, data, meta),
        }
    }

    /// The address glue `recipe` destroys the value at `at` through: a
    /// value below its alignment (a packed field) is first copied into
    /// aligned storage.
    fn glue_ptr(&mut self, frame: Frame, at: At, recipe: u32) -> Operand {
        let ty = self.plan.recipes.list[recipe as usize].ty;
        let layout = self.typed.layouts.get(ty);
        let (size, align) = (layout.size, layout.align);
        let ptr = self.ptr(frame, at);
        if at.align >= align {
            return ptr;
        }
        let slot = self.obj_slot(size, align);
        let dst = self.slot_addr(slot);
        self.transfer(ty, ptr, at.align, dst, align);
        self.slot_addr(slot)
    }

    /// Branches on `flag` (when not [`NONE`]) into a fresh drop label and
    /// returns the join label.
    fn flag_test(&mut self, flag: u32) -> u32 {
        if flag == NONE {
            return NONE;
        }
        let raw = self.load(Ty::U8, self.f.flag_base + flag);
        let (drop, join) = (self.label(), self.label());
        self.terminate(Term::Branch {
            cond: raw,
            then: drop,
            els: join,
        });
        self.start(drop);
        join
    }

    fn flag_join(&mut self, join: u32) {
        if join != NONE {
            self.terminate(Term::Jump(join));
            self.start(join);
        }
    }

    /// One part of an array's open destruction: an element's address is
    /// formed after its flag test.
    fn lower_element(&mut self, frame: Frame, base: Base, offset: u64, op: Op) -> LResult<()> {
        match op {
            Op::Whole { recipe, flag } => {
                let join = self.flag_test(flag);
                let at = self.base_at(frame, base)?;
                let at = self.offset_at(frame, at, offset);
                let ptr = self.glue_ptr(frame, at, recipe);
                self.call_glue(recipe, ptr);
                self.flag_join(join);
                Ok(())
            }
            Op::Nothing => Ok(()),
            op => self.lower_op(frame, base, offset, op),
        }
    }

    /// The counted loop destroying elements `lo..hi` of stride `stride`
    /// through glue `recipe`; `base` forms the array's address in the
    /// loop body, after the element offset.
    fn element_loop(
        &mut self,
        lo: u64,
        hi: Operand,
        stride: u64,
        recipe: u32,
        base: impl Fn(&mut Self) -> LResult<Operand>,
    ) -> LResult<()> {
        let counter = self.slot(Ty::I64);
        let value = self.p.int(u128::from(lo));
        self.store(Ty::I64, value, counter);
        self.elements_from(counter, (hi, stride), recipe, base)
    }

    /// The loop of [`Lower::element_loop`] from `counter`'s element.
    fn elements_from(
        &mut self,
        counter: u32,
        (hi, stride): (Operand, u64),
        recipe: u32,
        base: impl Fn(&mut Self) -> LResult<Operand>,
    ) -> LResult<()> {
        let (header, body, exit) = (self.label(), self.label(), self.label());
        self.terminate(Term::Jump(header));
        self.start(header);
        let index = self.load(Ty::I64, counter);
        let more = self.cmp(Pred::Ult, Ty::I64, index, hi);
        self.terminate(Term::Branch {
            cond: more,
            then: body,
            els: exit,
        });
        self.start(body);
        let size = self.p.int(u128::from(stride));
        let offset = self.bin(BinOp::Mul, Ty::I64, index, size);
        let base = base(self)?;
        let dst = self.temp();
        self.emit(Inst::Index { dst, base, offset });
        // A shared cleanup goes on from the counter ([`super::cleanup`]).
        let shares = self.shares_cleanup();
        if shares {
            self.count_element(counter, index);
            self.begin_loop(Loop {
                counter,
                end: hi,
                stride,
                recipe,
                base,
            });
        }
        self.call_glue(recipe, Operand::Temp(dst));
        if !shares {
            self.count_element(counter, index);
        }
        self.terminate(Term::Jump(header));
        self.start(exit);
        self.end_loop();
        Ok(())
    }

    fn count_element(&mut self, counter: u32, index: Operand) {
        let next = self.bin(BinOp::Add, Ty::I64, index, Operand::Int(1));
        self.store(Ty::I64, next, counter);
    }

    /// The elements `elements` has left once one of its destructors
    /// unwound.
    pub(super) fn rest_of_loop(&mut self, elements: Loop) {
        let Loop {
            counter,
            end,
            stride,
            recipe,
            base,
        } = elements;
        let looped = self.elements_from(counter, (end, stride), recipe, |_| Ok(base));
        debug_assert!(looped.is_ok());
    }

    /// An enum's open destruction: its address, its flag's test, one tag
    /// load, then a comparison per variant; the continuation label comes
    /// first. A variant's fields are addressed from the enum's address.
    fn lower_variants(
        &mut self,
        frame: Frame,
        base: Base,
        offset: u64,
        (first, end): (u32, u32),
        flag: u32,
    ) -> LResult<()> {
        let at = self.base_at(frame, base)?;
        let base = self.offset_at(frame, at, offset);
        let enum_ty = self.variant_enum_ty(first);
        let layout = *self.typed.layouts.get(enum_ty);
        let sole = self.sole_variant(enum_ty).is_some();
        let tag = match super::native(&self.typed.types, layout.tag) {
            super::Native::Scalar(tag) => tag,
            _ if sole => Ty::I8,
            _ => return Ok(()),
        };
        let join = self.flag_test(flag);
        let raw = if sole {
            Operand::Int(0)
        } else {
            let tag_at = self.offset_at(frame, base, u64::from(layout.tag_offset));
            self.load_at(frame, tag, tag_at)
        };
        let cont = self.label();
        for at in first..end {
            let part = self.plan.parts[at as usize];
            let test = self.variant_test(enum_ty, part.offset as u32, tag, raw);
            let (case, next) = (self.label(), self.label());
            self.terminate(Term::Branch {
                cond: test,
                then: case,
                els: next,
            });
            self.start(case);
            self.lower_op(frame, Base::At(base), 0, part.op)?;
            self.terminate(Term::Jump(cont));
            self.start(next);
        }
        self.terminate(Term::Jump(cont));
        self.start(cont);
        self.flag_join(join);
        Ok(())
    }

    /// The declaration type of the enum whose variant part `at` is.
    fn variant_enum_ty(&self, at: u32) -> TyId {
        let v = self.plan.parts[at as usize].offset as usize;
        let adt = self.typed.adts.variants[v].adt;
        self.typed.adts.adts[adt as usize].ty
    }

    /// Whether the plan destroys local `local` of the current body
    /// somewhere (it then has stable storage even when zero-sized).
    pub(super) fn dropped_locals(&self, frame: Frame, count: usize, out: &mut [bool]) {
        let Some(body) = self.plan.bodies.get(self.f.body) else {
            return;
        };
        let _ = count;
        // A destruction whose fields were all moved out is not planned
        // (PA24 `generic-captures/cleanup`: a `FnOnce` closure's
        // zero-sized environment after `let _v = x` has no address).
        for &(stmt, _) in &self.plan.drops[body.drops.0 as usize..body.drops.1 as usize] {
            if let StmtKind::Drop {
                place: Place::Local(local),
                ..
            } = self.b.stmts[stmt as usize].kind
            {
                out[local as usize] = true;
            }
        }
        let _ = frame;
    }

    /// A call of core's drop glue through callee value `callee` (PA32,
    /// [`crate::mono::Mono::drop_glue`]): its recipe's glue on the
    /// argument reference, or nothing when no destruction runs code.
    pub(super) fn drop_glue_call(
        &mut self,
        frame: Frame,
        callee: u32,
        args: u32,
        node: u32,
    ) -> LResult<Option<(Option<Operand>, u32)>> {
        let Some(&recipe) = self.mono.drop_glue.get(&(frame.values as u32 + callee)) else {
            return Ok(None);
        };
        let arg = self.b.args[args as usize + 1];
        // A slice's elements, each of its length's (PA33: `Vec`'s
        // destructor drops `[T]` in place), or its glue's call (PA40).
        if let Some(&(elem, stride)) = self.mono.slice_glue.get(&(frame.values as u32 + callee)) {
            let recipe = self.plan.recipes.list[elem as usize];
            let tailed = matches!(recipe.kind, RecipeKind::Tailed(_));
            let meta_ty = if tailed {
                self.meta_ty(recipe.ty)
            } else {
                Ty::I64
            };
            let (data, meta) = self.wide_words(frame, arg, meta_ty, node)?;
            if tailed || recipe.kind == RecipeKind::Slice {
                self.call_wide_glue(elem, data, meta);
            } else {
                self.element_loop(0, meta, stride, elem, |_| Ok(data))?;
            }
            return Ok(Some((None, NONE)));
        }
        // An object or object-tailed struct, its tail through its table's
        // destructor entry (PA33).
        let mono = self.mono;
        if let Some((ty, recipes)) = mono.object_glue.get(&(frame.values as u32 + callee)) {
            let (data, table) = self.wide_words(frame, arg, Ty::Ptr, node)?;
            self.tail_drop(*ty, data, table, &mut recipes.iter());
            return Ok(Some((None, NONE)));
        }
        let ptr = self.operand(frame, arg, node)?;
        if recipe != NONE {
            self.call_glue(recipe, ptr);
        }
        Ok(Some((None, NONE)))
    }

    /// Calls the glue of unsized recipe `recipe` on the value at `data`
    /// with metadata `meta`: a slice's length, or what a struct's tail
    /// has.
    fn call_wide_glue(&mut self, recipe: u32, data: Operand, meta: Operand) {
        self.demand_glue(recipe, self.f.in_glue);
        self.p.args.extend([data, meta]);
        self.destructor_call(Operand::Sym(SYM_DROP + recipe), 2, u32::MAX);
    }

    /// Calls destructor `callee` on the last `count` arguments: in a drop
    /// group, tested against its pending exception (PA40).
    fn destructor_call(&mut self, callee: Operand, count: u32, sig: u32) {
        let call = Inst::Call {
            dst: 0,
            ret: Ty::Void,
            call: self.call_site(callee, count, sig, false),
        };
        match self.f.eh.group {
            Group::None => self.emit(call),
            Group::Pending => self.group_call(call),
            Group::Shared => self.listed_call(call),
        }
    }

    /// Destroys a `Box`'s pointee (`ty` the box's record type at `base`)
    /// before its destructor deallocates it, as rustc's box drop
    /// elaboration does (PA33): a pointee by its recipe, a slice's
    /// elements by theirs over its length, an object through its table's
    /// destructor entry (none when it is `zero 8`).
    fn glue_box_pointee(&mut self, ty: TyId, base: Operand, parts: &mut std::slice::Iter<'_, u32>) {
        let types = &self.typed.types;
        let crate::types::ty::TyKind::Adt { def, targs, .. } = types.kind(ty) else {
            return;
        };
        if Some(def) != self.plan.recipes.box_def {
            return;
        }
        let Some(&pointee) = types.list(targs).first() else {
            return;
        };
        let object = matches!(
            types.kind(pointee),
            crate::types::ty::TyKind::Dynamic { .. }
        );
        let part = Recipes::pointee_part(self.typed, ty);
        // An object-tailed struct (PA33): its fields, then its tail.
        let tailed =
            part.is_none() && !object && Recipes::object_tail_parts(self.typed, pointee).is_some();
        if part.is_none() && !object && !tailed {
            return;
        }
        let data = self.load_ptr(Ty::Ptr, base);
        let meta = self.offset_ptr(base, 8);
        if tailed {
            let table = self.load_ptr(Ty::Ptr, meta);
            self.tail_drop(pointee, data, table, parts);
            return;
        }
        match part {
            Some((elem, Pointee::Elements)) => {
                let recipe = *parts.next().expect("a constructed element recipe");
                let stride = self.typed.layouts.get(elem).size;
                let len = self.load_ptr(Ty::I64, meta);
                let looped = self.element_loop(0, len, stride, recipe, |_| Ok(data));
                debug_assert!(looped.is_ok());
            }
            Some((_, Pointee::Value)) => {
                let recipe = *parts.next().expect("a constructed pointee recipe");
                self.call_glue(recipe, data);
            }
            Some((tailed, Pointee::Tailed)) => {
                let recipe = *parts.next().expect("a constructed pointee recipe");
                let meta = self.load_ptr(self.meta_ty(tailed), meta);
                self.call_wide_glue(recipe, data, meta);
            }
            None => {
                let table = self.load_ptr(Ty::Ptr, meta);
                self.object_drop(data, table);
            }
        }
    }

    /// Destroys the object or object-tailed struct of type `ty` at `data`
    /// whose tail's vtable is `table`: the fields before each tail through
    /// `recipes` (those [`crate::drops::Recipes::object_tail_parts`]
    /// lists), then the tail object.
    fn tail_drop(
        &mut self,
        mut ty: TyId,
        data: Operand,
        table: Operand,
        recipes: &mut std::slice::Iter<'_, u32>,
    ) {
        let typed = self.typed;
        // The tail's byte offset from `data` once a tail is dynamic: each
        // address is one `index` of `data` (the pinned backend miscompiles
        // a constant `index` of a dynamic one passed to a call).
        let mut dynamic: Option<Operand> = None;
        while let Some(adt) = typed.adts.of_ty(&typed.types, ty) {
            let a = typed.adts.adts[adt as usize];
            let Some((tail, prefix)) = typed.adts.variant_fields(a.first).split_last() else {
                return;
            };
            // (Laid out under their erased types, as the walk found them.)
            let erased = |t: TyId| typed.types.find_erased(t).unwrap_or(t);
            for (at, f) in prefix.iter().enumerate() {
                if typed.layouts.get(erased(f.ty)).needs_drop() {
                    let recipe = *recipes.next().expect("a constructed field recipe");
                    let ptr = self.tail_field(data, dynamic, typed.layouts.offset(ty, at as u32));
                    self.call_glue(recipe, ptr);
                }
            }
            let tail = erased(tail.ty);
            if !prefix.is_empty() {
                let fields = typed.adts.variant_fields(a.first).iter();
                let end = typed.layouts.prefix_end(ty, fields.map(|f| erased(f.ty)));
                let offset = self.object_tail_offset(table, end, (ty, tail));
                dynamic = Some(match dynamic {
                    Some(d) => self.bin(BinOp::Add, Ty::I64, d, offset),
                    None => offset,
                });
            }
            ty = tail;
        }
        let ptr = self.tail_field(data, dynamic, 0);
        self.object_drop(ptr, table);
    }

    /// The address `offset` bytes past `data`'s `dynamic` byte offset.
    fn tail_field(&mut self, data: Operand, dynamic: Option<Operand>, offset: u64) -> Operand {
        let Some(d) = dynamic else {
            return self.offset_ptr(data, offset);
        };
        let at = match offset {
            0 => d,
            _ => {
                let c = self.p.int(u128::from(offset));
                self.bin(BinOp::Add, Ty::I64, d, c)
            }
        };
        let dst = self.temp();
        self.emit(Inst::Index {
            dst,
            base: data,
            offset: at,
        });
        Operand::Temp(dst)
    }

    /// Destroys the object at `data` through its vtable `table`'s
    /// destructor entry, unless the entry is null (`zero 8`).
    fn object_drop(&mut self, data: Operand, table: Operand) {
        let entry = self.load_ptr(Ty::Ptr, table);
        let null = self.cmp(Pred::Eq, Ty::Ptr, entry, Operand::Int(0));
        let (call, join) = (self.label(), self.label());
        self.terminate(Term::Branch {
            cond: null,
            then: join,
            els: call,
        });
        self.start(call);
        let sig = self.p.types.len() as u32;
        self.p.types.push(Ty::Ptr);
        self.p.args.push(data);
        // (A box's deallocation still runs after it unwinds: PA40.)
        self.destructor_call(entry, 1, sig);
        self.terminate(Term::Jump(join));
        self.start(join);
    }

    pub(super) fn call_glue(&mut self, recipe: u32, ptr: Operand) {
        self.demand_glue(recipe, self.f.in_glue);
        self.p.args.push(ptr);
        self.destructor_call(Operand::Sym(SYM_DROP + recipe), 1, u32::MAX);
    }

    pub(super) fn call_proc(&mut self, def: u32, ptr: Operand) {
        self.demand_destructor(def);
        self.p.args.push(ptr);
        self.destructor_call(Operand::Sym(def), 1, u32::MAX);
    }

    /// The address `offset` bytes past pointer `base`.
    pub(super) fn offset_ptr(&mut self, base: Operand, offset: u64) -> Operand {
        if offset == 0 {
            return base;
        }
        let dst = self.temp();
        let offset = self.p.int(u128::from(offset));
        self.emit(Inst::Index { dst, base, offset });
        Operand::Temp(dst)
    }

    /// Destroys the fields `first..end` (absolute field indices) of a
    /// value of type `ty` at `base`, each that runs code by the next of
    /// the component recipes `parts`.
    fn glue_fields(
        &mut self,
        ty: TyId,
        fields: &[TyId],
        first: u32,
        base: Operand,
        parts: &mut std::slice::Iter<'_, u32>,
    ) {
        for (i, &field) in fields.iter().enumerate() {
            if !self.typed.layouts.get(field).needs_drop() {
                continue;
            }
            let offset = self.typed.layouts.offset(ty, first + i as u32);
            let recipe = *parts.next().expect("a constructed component recipe");
            self.glue_field((ty, field), offset, base, recipe);
        }
    }

    /// Destroys the field of type `field` that is `offset` bytes into a
    /// value of type `ty` at `base`.
    pub(super) fn glue_field(
        &mut self,
        (ty, field): (TyId, TyId),
        offset: u64,
        base: Operand,
        recipe: u32,
    ) {
        let mut ptr = self.offset_ptr(base, offset);
        // A packed field below its alignment is destroyed from an
        // aligned copy (rustc's disaligned drop moves it out first).
        let (outer, inner) = (self.typed.layouts.get(ty), self.typed.layouts.get(field));
        if outer.align < inner.align {
            let (size, align, packed) = (inner.size, inner.align, outer.align);
            let slot = self.obj_slot(size, align);
            let dst = self.slot_addr(slot);
            self.transfer(field, ptr, packed, dst, align);
            ptr = self.slot_addr(slot);
        }
        self.call_glue(recipe, ptr);
    }

    /// The list of [`Lower::glue_fields`] ([`super::cleanup`]), whose
    /// component recipes begin `parts`, before list `next`.
    fn fields_list(
        &mut self,
        ty: TyId,
        fields: &[TyId],
        first: u32,
        parts: &[u32],
        next: u32,
    ) -> u32 {
        let dropped = |&(_, &field): &(usize, &TyId)| self.typed.layouts.get(field).needs_drop();
        let fields: Vec<(usize, &TyId)> = fields.iter().enumerate().filter(dropped).collect();
        let steps = fields.into_iter().zip(parts).rev();
        steps.fold(next, |next, ((i, &field), &recipe)| {
            let offset = self.typed.layouts.offset(ty, first + i as u32);
            let step = Step::Field {
                outer: ty,
                field,
                offset,
                recipe,
            };
            self.list_before(step, 0, next)
        })
    }

    /// Emits glue procedure `rg.drop.<n>`.
    pub(super) fn glue(&mut self, n: u32) -> LResult<()> {
        let recipe = self.plan.recipes.list[n as usize];
        if self.typed.types.generated(recipe.ty).is_some() && self.generated_glue(n, recipe.ty)? {
            return Ok(());
        }
        self.begin();
        self.f.in_glue = true;
        self.f.eh.begin(self.unwind);
        let params = self.p.types.len() as u32;
        self.p.types.push(Ty::Ptr);
        // An unsized value's glue takes its metadata too.
        if let RecipeKind::Slice | RecipeKind::Tailed(_) = recipe.kind {
            self.p.types.push(self.meta_ty(recipe.ty));
        }
        let count = self.p.types.len() as u32 - params;
        self.glue_value(n);
        self.terminate(Term::ReturnVoid);
        self.finish_lists(None)?;
        self.f.in_glue = false;
        self.finish(SYM_DROP + n, params, count, Ty::Void, false, false);
        Ok(())
    }

    /// Destroys the value of glue `n` at the procedure's parameter.
    pub(super) fn glue_value(&mut self, n: u32) {
        let recipe = self.plan.recipes.list[n as usize];
        let base = Operand::Param(0);
        let ty = recipe.ty;
        let plan = self.plan;
        let mut parts = plan.recipes.parts_of(n).iter();
        // Under `--panic=unwind` a destruction of several calls is one
        // drop group (PA40).
        let several = self.unwind && self.glue_grouped(n);
        let shared = several && self.glue_shares(n);
        let grouped = several && !shared;
        if grouped {
            self.glue_group_begin();
        }
        if shared {
            self.f.eh.group = Group::Shared;
        }
        match recipe.kind {
            RecipeKind::Tuple => {
                let fields = self.typed.types.product(ty).to_vec();
                if shared {
                    self.f.eh.rest = self.fields_list(ty, &fields, 0, parts.as_slice(), NONE);
                }
                self.glue_fields(ty, &fields, 0, base, &mut parts);
            }
            RecipeKind::Adt(adt) => self.glue_adt(n, adt, ty, base, (&mut parts, true)),
            RecipeKind::Tailed(adt) => self.glue_tailed(n, adt, ty, &mut parts),
            RecipeKind::Array => {
                if shared {
                    self.f.eh.rest = self.loop_list(NONE);
                }
                self.glue_array(ty, base, &mut parts);
            }
            RecipeKind::Slice => {
                if shared {
                    self.f.eh.rest = self.loop_list(NONE);
                }
                let crate::types::ty::TyKind::Slice(elem) = self.typed.types.kind(ty) else {
                    unreachable!("a slice recipe");
                };
                let stride = self.typed.layouts.get(elem).size;
                let recipe = *parts.next().expect("a constructed element recipe");
                let looped = self.element_loop(0, Operand::Param(1), stride, recipe, |_| Ok(base));
                debug_assert!(looped.is_ok());
            }
        }
        if grouped {
            self.glue_group_end();
        }
        if shared {
            self.f.eh.group = Group::None;
        }
    }

    /// Whether glue `n`'s calls are the steps of a shared cleanup
    /// ([`super::cleanup`]): not an unsized tail's, whose place a call
    /// before it computes.
    fn glue_shares(&self, n: u32) -> bool {
        let recipe = self.plan.recipes.list[n as usize];
        if !self.shares_cleanup() {
            return false;
        }
        match recipe.kind {
            RecipeKind::Tailed(_) => false,
            RecipeKind::Adt(_) => match self.boxed(recipe.ty) {
                Some(content) => {
                    self.is_object(content)
                        || Recipes::pointee_part(self.typed, recipe.ty).is_some()
                        || Recipes::object_tail_parts(self.typed, content).is_none()
                }
                None => true,
            },
            RecipeKind::Tuple | RecipeKind::Array | RecipeKind::Slice => true,
        }
    }

    /// What a `Box` type's record holds a pointer to.
    fn boxed(&self, ty: TyId) -> Option<TyId> {
        let types = &self.typed.types;
        match types.kind(ty) {
            TyKind::Adt { def, targs, .. } if Some(def) == self.plan.recipes.box_def => {
                types.list(targs).first().copied()
            }
            _ => None,
        }
    }

    fn is_object(&self, ty: TyId) -> bool {
        matches!(self.typed.types.kind(ty), TyKind::Dynamic { .. })
    }

    /// The list of [`Lower::glue_adt`] over the component recipes
    /// `parts`: a box's content, its destructor, its fields. An enum's
    /// variants each have a list of their own ([`Lower::glue_arms`]).
    fn adt_list(&mut self, n: u32, adt: u32, ty: TyId, parts: &[u32]) -> u32 {
        let a = self.typed.adts.adts[adt as usize];
        let content = self.boxed(ty).map(|content| {
            let part = Recipes::pointee_part(self.typed, ty);
            let looped = matches!(part, Some((_, Pointee::Elements)));
            (part.is_some(), looped, self.is_object(content))
        });
        let taken = usize::from(content.is_some_and(|(part, ..)| part));
        let mut list = NONE;
        if a.is_enum && a.drop != NONE {
            list = self.list_before(Step::Variants(n), 0, list);
        } else if !a.is_enum {
            let fields = self.field_types(a.first);
            list = self.fields_list(ty, &fields, 0, &parts[taken..], list);
        }
        if a.drop != NONE {
            let destructor = self.destructor_of(n, a.drop);
            list = self.list_before(Step::Destructor(destructor), 0, list);
        }
        match content {
            Some((true, true, _)) => self.loop_list(list),
            Some((part, _, object)) if part || object => self.list_before(Step::Content, 0, list),
            _ => list,
        }
    }

    fn field_types(&self, variant: u32) -> Vec<TyId> {
        let fields = self.typed.adts.variant_fields(variant);
        fields.iter().map(|f| f.ty).collect()
    }

    /// Whether glue `n` destroys its parts as one drop group under
    /// `--panic=unwind`, as the reference's does: an enum's always (its
    /// variant's destruction follows a test), any other's when it makes
    /// more than one destructor call (a custom destructor and a part,
    /// two parts, an element loop, a box's object or slice pointee and
    /// its deallocation). A single call's failure has nothing after it
    /// to destroy (`struct S(D)`, `[D; 1]`, a closure of one capture).
    fn glue_grouped(&self, n: u32) -> bool {
        let recipes = &self.plan.recipes;
        let recipe = recipes.list[n as usize];
        let parts = recipes.parts_of(n).len();
        match recipe.kind {
            RecipeKind::Tuple => parts > 1,
            RecipeKind::Slice => true,
            RecipeKind::Array => match self.typed.types.kind(recipe.ty) {
                crate::types::ty::TyKind::Array { len_lo, len_hi, .. } => len_lo > 1 || len_hi > 0,
                _ => parts > 1,
            },
            RecipeKind::Adt(adt) => {
                let a = self.typed.adts.adts[adt as usize];
                if a.is_enum {
                    return true;
                }
                // A box's pointee beyond its part: an object's table call,
                // a slice's element loop.
                let pointee = match self.typed.types.kind(recipe.ty) {
                    crate::types::ty::TyKind::Adt { def, targs, .. }
                        if Some(def) == recipes.box_def =>
                    {
                        self.typed.types.list(targs).first().is_some_and(|&p| {
                            match self.typed.types.kind(p) {
                                crate::types::ty::TyKind::Dynamic { .. } => true,
                                crate::types::ty::TyKind::Slice(elem) => {
                                    self.typed.layouts.get(elem).needs_drop()
                                }
                                _ => Recipes::object_tail_parts(self.typed, p).is_some(),
                            }
                        })
                    }
                    _ => false,
                };
                parts + usize::from(a.drop != NONE) + usize::from(pointee) > 1
            }
            RecipeKind::Tailed(adt) => {
                let a = self.typed.adts.adts[adt as usize];
                let fields = self.typed.adts.variant_fields(a.first);
                let object = fields.last().is_some_and(|f| {
                    matches!(
                        self.typed.types.kind(f.ty),
                        crate::types::ty::TyKind::Dynamic { .. }
                    )
                });
                parts + usize::from(a.drop != NONE) + usize::from(object) > 1
            }
        }
    }

    /// An aggregate's glue: a box's pointee unless `pointee` is unset
    /// (its component recipe is then skipped: [`Op::Box`]), its custom
    /// destructor, then its fields.
    fn glue_adt(
        &mut self,
        n: u32,
        adt: u32,
        ty: TyId,
        base: Operand,
        (parts, pointee): (&mut std::slice::Iter<'_, u32>, bool),
    ) {
        let shared = self.f.eh.group == Group::Shared;
        if shared {
            self.f.eh.rest = self.adt_list(n, adt, ty, parts.as_slice());
        }
        if pointee {
            self.glue_box_pointee(ty, base, parts);
        } else if Recipes::pointee_part(self.typed, ty).is_some() {
            parts.next();
        } else if let crate::types::ty::TyKind::Adt { targs, .. } = self.typed.types.kind(ty)
            && let Some(&p) = self.typed.types.list(targs).first()
            && let Some(fields) = Recipes::object_tail_parts(self.typed, p)
        {
            for _ in &fields {
                parts.next();
            }
        }
        let adts = &self.typed.adts;
        let a = adts.adts[adt as usize];
        if a.drop != NONE {
            self.call_proc(self.destructor_of(n, a.drop), base);
        }
        self.glue_arms(adt, ty, base, parts);
    }

    /// The fields of enum glue `n`'s value once its destructor unwound.
    pub(super) fn glue_variants(&mut self, n: u32) {
        let plan = self.plan;
        let recipe = plan.recipes.list[n as usize];
        let RecipeKind::Adt(adt) = recipe.kind else {
            unreachable!("an enum's glue");
        };
        let mut parts = plan.recipes.parts_of(n).iter();
        self.glue_arms(adt, recipe.ty, Operand::Param(0), &mut parts);
    }

    /// The fields of a struct, or of an enum's active variant.
    fn glue_arms(
        &mut self,
        adt: u32,
        ty: TyId,
        base: Operand,
        parts: &mut std::slice::Iter<'_, u32>,
    ) {
        let adts = &self.typed.adts;
        let a = adts.adts[adt as usize];
        let shared = a.is_enum && self.f.eh.group == Group::Shared;
        let layout = *self.typed.layouts.get(ty);
        if !a.is_enum || layout.tag == NONE {
            // An enum without a tag still continues after its variant, as
            // the reference's does (`enum E { A(D) }`: `jump ^b1`).
            let cont = match a.is_enum {
                true => self.label(),
                false => NONE,
            };
            for v in a.first..a.first + a.count {
                let first = adts.variants[v as usize].first - adts.variants[a.first as usize].first;
                let fields = self.field_types(v);
                if shared {
                    self.f.eh.rest = self.fields_list(ty, &fields, first, parts.as_slice(), NONE);
                }
                self.glue_fields(ty, &fields, first, base, parts);
            }
            if cont != NONE {
                self.terminate(Term::Jump(cont));
                self.start(cont);
            }
            return;
        }
        let sole = self.sole_variant(ty).is_some();
        let tag = match super::native(&self.typed.types, layout.tag) {
            super::Native::Scalar(tag) => tag,
            _ if sole => Ty::I8,
            _ => return,
        };
        let raw = if sole {
            Operand::Int(0)
        } else {
            let tag_ptr = self.offset_ptr(base, u64::from(layout.tag_offset));
            let dst = self.temp();
            self.emit(Inst::LoadPtr {
                dst,
                ty: tag,
                ptr: tag_ptr,
            });
            Operand::Temp(dst)
        };
        let cont = self.label();
        let start = adts.variants[a.first as usize].first;
        for v in a.first..a.first + a.count {
            let fields = self.field_types(v);
            // (A course unit tests every variant.)
            let runs = |&field: &TyId| self.typed.layouts.get(field).needs_drop();
            if self.whole_graph() && !fields.iter().any(runs) {
                continue;
            }
            let test = self.variant_test(ty, v, tag, raw);
            let (case, next) = (self.label(), self.label());
            self.terminate(Term::Branch {
                cond: test,
                then: case,
                els: next,
            });
            self.start(case);
            let first = adts.variants[v as usize].first - start;
            if shared {
                self.f.eh.rest = self.fields_list(ty, &fields, first, parts.as_slice(), NONE);
            }
            self.glue_fields(ty, &fields, first, base, parts);
            self.terminate(Term::Jump(cont));
            self.start(next);
        }
        self.terminate(Term::Jump(cont));
        self.start(cont);
    }

    /// The destructor `method` of glue `n`'s aggregate: a generic impl's
    /// is the instance its recipe's identity selects (PA18).
    pub(super) fn destructor_of(&self, n: u32, method: u32) -> u32 {
        (self.mono.drop_of.get(&n)).map_or(method, |&i| crate::lowir::SYM_INST + i)
    }

    /// The glue of a struct with an unsized tail, of type `ty` (PA44): its
    /// custom destructor on the wide reference the parameters make, then
    /// its fields and its tail. An object tail is destroyed through its
    /// table, at the offset the table's alignment gives it; any other by
    /// its own recipe, with the metadata.
    fn glue_tailed(&mut self, n: u32, adt: u32, ty: TyId, parts: &mut std::slice::Iter<'_, u32>) {
        let typed = self.typed;
        let (base, meta) = (Operand::Param(0), Operand::Param(1));
        let a = typed.adts.adts[adt as usize];
        if a.drop != NONE {
            let pair = self.obj_slot(16, 8);
            let at = self.slot_addr(pair);
            self.emit(Inst::StorePtr {
                ty: Ty::Ptr,
                value: base,
                ptr: at,
            });
            let at = self.offset_ptr(at, super::wide::LEN);
            self.emit(Inst::StorePtr {
                ty: self.meta_ty(ty),
                value: meta,
                ptr: at,
            });
            // The hosted toolchain's functions take the pair itself.
            let at = self.slot_addr(pair);
            let receiver = match self.whole_graph() {
                true => self.load_ptr(Ty::I128, at),
                false => at,
            };
            self.call_proc(self.destructor_of(n, a.drop), receiver);
        }
        // (Laid out under their erased types, as the recipe found them.)
        let erased = |t: TyId| typed.types.find_erased(t).unwrap_or(t);
        let Some((tail, prefix)) = typed.adts.variant_fields(a.first).split_last() else {
            return;
        };
        for (at, f) in prefix.iter().enumerate() {
            if typed.layouts.get(erased(f.ty)).needs_drop() {
                let recipe = *parts.next().expect("a constructed field recipe");
                let ptr = self.offset_ptr(base, typed.layouts.offset(ty, at as u32));
                self.call_glue(recipe, ptr);
            }
        }
        let tail = erased(tail.ty);
        let object = matches!(
            typed.types.kind(tail),
            crate::types::ty::TyKind::Dynamic { .. }
        );
        if !object && !Recipes::destroys(typed, tail) {
            return;
        }
        let ptr = match prefix.len().checked_sub(1) {
            None => base,
            Some(_) if self.meta_ty(ty) == Ty::Ptr => {
                let fields = typed.adts.variant_fields(a.first).iter();
                let end = typed.layouts.prefix_end(ty, fields.map(|f| erased(f.ty)));
                let offset = self.object_tail_offset(meta, end, (ty, tail));
                self.tail_field(base, Some(offset), 0)
            }
            Some(last) => self.offset_ptr(base, typed.layouts.offset(ty, last as u32 + 1)),
        };
        if object {
            self.object_drop(ptr, meta);
        } else {
            let recipe = *parts.next().expect("a constructed tail recipe");
            self.call_wide_glue(recipe, ptr, meta);
        }
    }

    fn glue_array(&mut self, ty: TyId, base: Operand, parts: &mut std::slice::Iter<'_, u32>) {
        let crate::types::ty::TyKind::Array {
            elem,
            len_lo,
            len_hi,
        } = self.typed.types.kind(ty)
        else {
            unreachable!("an array recipe");
        };
        let len = u64::from(len_lo) | u64::from(len_hi) << 32;
        let stride = self.typed.layouts.get(elem).size;
        let recipe = *parts.next().expect("a constructed element recipe");
        // One element is destroyed directly, as an open interval's is
        // (PA22 `integration/tail-drop-panic`: `[D; 1]`'s glue).
        if len == 1 {
            self.call_glue(recipe, base);
            return;
        }
        let len = self.p.int(u128::from(len));
        let looped = self.element_loop(0, len, stride, recipe, |_| Ok(base));
        debug_assert!(looped.is_ok());
    }
}
