//! Generated bodies' procedures: the state machines of async blocks and
//! functions, `gen` blocks and `#[coroutine]` closures.
//!
//! A generated body is lowered as two procedures over its frame
//! ([`crate::frames`]), which its resumer and its destroyer pass by
//! address. Both select the block to continue at by the frame's state:
//!
//! | state | resumed | destroyed |
//! |---|---|---|
//! | 0: not resumed | the body's entry | the captures, in order |
//! | 1: returned | the kind's panic, or a `gen`'s `None` | nothing |
//! | 2: unwound | the kind's panic | nothing |
//! | 3 + `k`: suspended at its `k`th suspension | what follows it | its cancellation |
//!
//! (`async_drop_in_place`'s body completes again instead of panicking,
//! the language profile.)
//!
//! The resumed procedure is its protocol's member: it takes the member's
//! receiver and the activation's input, and gives its result the variant
//! that says whether the body suspended or completed. The destroying one
//! is the destructor glue of the body's type.
//!
//! The body's blocks are lowered as any body's. A saved cell's storage
//! is a *frame slot*, a slot number from [`FRAME_SLOT`] on whose loads,
//! stores and addresses [`Lower::emit`] makes ones of the frame's bytes.
//! Operands and formed addresses belong to one activation: a saved scalar
//! is stored where it is evaluated and loaded by each other block that
//! reads it ([`super::spill`]), a saved object is copied into the frame,
//! and a block that may follow a suspension forms the projections it uses
//! again.

use super::aggr::{At, Repr};
use super::func::Frame;
use super::runtime::Panic;
use super::wide::Meta;
use super::{LResult, Lower, UNSUPPORTED};
use crate::bodies::{BodyKind, Place, Rvalue, StmtKind, Term as BodyTerm};
use crate::frames::Saves;
use crate::lowered::{BinOp, Inst, Operand, Pred, SYM_INST, Term, Ty};
use crate::names::NONE;
use crate::types::generated::{Generated, ResumeProtocol};
use crate::types::ty::{TyId, TyKind};

/// The first frame slot number.
pub(super) const FRAME_SLOT: u32 = 1 << 30;

/// The frame's states before any suspension's.
const UNRESUMED: u32 = 0;
const RETURNED: u32 = 1;
const UNWOUND: u32 = 2;
const SUSPENDED: u32 = 3;

/// The activation of a generated body being lowered.
#[derive(Default)]
pub struct Activation {
    /// Whether the procedure being lowered is one.
    on: bool,
    /// The offset of each frame slot: the environment, the saved cells,
    /// then the drop flags. Empty for an ordinary body.
    pub slots: Vec<u64>,
    /// The frame's address.
    base: Option<Operand>,
    state: u64,
    protocol: Option<ResumeProtocol>,
    /// The activation's input parameter.
    input: u32,
    /// Per projection, the block that formed the address it has now.
    formed: Vec<u32>,
    /// The addresses the current block's own formations replaced.
    replaced: Vec<(u32, At, Meta)>,
}

impl<'a> Lower<'a> {
    /// What the generated body being lowered saves.
    fn saves(&self) -> Option<&'a Saves> {
        let frames = self.frames;
        (self.f.activation.on).then(|| &frames.bodies[&(self.f.body as u32)])
    }

    /// The body of generated type `ty`'s instance, once it has one.
    fn generated_of(&self, ty: TyId) -> Option<usize> {
        let erased = self.typed.types.find_erased(ty)?;
        let &i = self.frames.instances.get(&erased)?;
        Some(self.mono.instances[i as usize].body as usize)
    }

    /// Lowers generated instance body `at` as the member that resumes it.
    pub(super) fn resumed(&mut self, at: usize) -> LResult<()> {
        let record = self.b.bodies[at];
        let frames = self.frames;
        let saves = &frames.bodies[&(at as u32)];
        let instance = self.mono.body_instance(at).expect("a generated instance");
        let kind = (self.typed.types.generated(saves.ty)).expect("a generated body");
        let BodyKind::Function { signature } = record.kind else {
            unreachable!("only function bodies are demanded");
        };
        let typed = self.typed;
        let TyKind::Function { params, result, .. } = typed.types.kind(signature) else {
            unreachable!("a function body has a function signature");
        };
        let frame = self.begin_activation(at, result);
        let params_at = self.p.types.len() as u32;
        let node = record.source.1;
        let out = result;
        let result = self.sig_repr(frame, result, node, false)?.0;
        if result.out_pointer() {
            self.push_result(out);
        }
        if saves.receiver == NONE {
            return Err(self.error(frame, node, UNSUPPORTED));
        }
        let receiver = self.p.types.len() as u32 - params_at;
        let receiver_repr = self.sig_repr(frame, saves.receiver, node, false)?;
        self.push_param(receiver_repr, false);
        self.f.activation.input = self.p.types.len() as u32 - params_at;
        for &input in typed.types.list(params).iter().skip(1) {
            let boundary = self.sig_repr(frame, input, node, false)?;
            self.push_param(boundary, false);
        }
        let count = self.p.types.len() as u32 - params_at;
        self.prepare(frame, at, &[0])?;
        let entry = self.label();
        self.start(entry);
        // The receiver points to the frame, or is passed by address.
        let mut base = Operand::Param(receiver);
        if let Repr::Obj { abi: None, .. } = receiver_repr.0 {
            base = self.load_ptr(Ty::Ptr, base);
        }
        self.f.activation.base = Some(base);
        let state = self.load_state();
        let past = self.bin(BinOp::Sub, Ty::U32, state, Operand::Int(RETURNED));
        let over = self.cmp(Pred::Ult, Ty::U32, past, Operand::Int(SUSPENDED - RETURNED));
        let (ended, running) = (self.label(), self.label());
        self.terminate(Term::Branch {
            cond: over,
            then: ended,
            els: running,
        });
        self.start(running);
        // An unwind leaves the frame in this state.
        if self.unwind {
            self.store_state(UNWOUND);
        }
        let first = self.label();
        let blocks = self.suspended_blocks(frame, saves, |next, _| next);
        let cond = self.cmp(Pred::Eq, Ty::U32, state, Operand::Int(UNRESUMED));
        let then = if blocks.is_empty() { 0 } else { first };
        self.terminate(match blocks.is_empty() {
            true => Term::Jump(0),
            false => Term::Branch {
                cond,
                then: 0,
                els: then,
            },
        });
        if !blocks.is_empty() {
            self.start(first);
            self.dispatch(state, SUSPENDED, &blocks);
        }
        self.start(ended);
        let done = self.completed_again(frame, saves.ty, self.b.ranges(at)[3].len() as u32);
        self.ended(frame, kind, (state, done), node)?;
        self.blocks(frame)?;
        let ret = match result.out_pointer() {
            true => None,
            false => result.abi(),
        };
        self.finish(
            SYM_INST + instance,
            params_at,
            count,
            ret.unwrap_or(Ty::Void),
            false,
            false,
        );
        Ok(())
    }

    /// Emits the destructor glue `rg.drop.<n>` of a generated body's type
    /// `ty` by its frame's state; `false` without an instance: no value
    /// of the type was made.
    pub(super) fn generated_glue(&mut self, n: u32, ty: TyId) -> LResult<bool> {
        let Some(at) = self.generated_of(ty) else {
            return Ok(false);
        };
        let frames = self.frames;
        let frame = self.begin_activation(at, crate::types::ty::UNIT);
        self.f.in_glue = true;
        let params = self.p.types.len() as u32;
        self.p.types.push(Ty::Ptr);
        let saves = &frames.bodies[&(at as u32)];
        let cancels = self.suspended_blocks(frame, saves, |_, cancel| cancel);
        self.prepare(frame, at, &cancels)?;
        let entry = self.label();
        self.start(entry);
        self.f.activation.base = Some(Operand::Param(0));
        let state = self.load_state();
        let (captures, resumed) = (self.label(), self.label());
        let cond = self.cmp(Pred::Eq, Ty::U32, state, Operand::Int(UNRESUMED));
        self.terminate(Term::Branch {
            cond,
            then: captures,
            els: resumed,
        });
        self.start(captures);
        self.glue_value(n);
        self.terminate(Term::ReturnVoid);
        self.start(resumed);
        if !cancels.is_empty() {
            let cond = self.cmp(Pred::Ult, Ty::U32, state, Operand::Int(SUSPENDED));
            let (done, cancelled) = (self.label(), self.label());
            self.terminate(Term::Branch {
                cond,
                then: done,
                els: cancelled,
            });
            self.start(cancelled);
            self.dispatch(state, SUSPENDED, &cancels);
            self.start(done);
        }
        self.terminate(Term::ReturnVoid);
        self.blocks(frame)?;
        self.f.in_glue = false;
        self.finish(
            crate::lowered::SYM_DROP + n,
            params,
            1,
            Ty::Void,
            false,
            false,
        );
        Ok(true)
    }

    /// Begins a procedure of generated body `at` whose result is of type
    /// `result`.
    fn begin_activation(&mut self, at: usize, result: TyId) -> Frame {
        let record = self.b.bodies[at];
        let [locals, values, _, blocks, projections] = self.b.ranges(at);
        self.begin();
        self.f.body = at;
        self.f.labels = blocks.len() as u32;
        self.f.omit_env = false;
        let frames = self.frames;
        let saves = &frames.bodies[&(at as u32)];
        let kind = self.typed.types.generated(saves.ty);
        let offsets = &self.typed.layouts.frame_offsets[&saves.ty];
        let flags = self.plan.bodies.get(at).map_or(0, |b| b.flags);
        let mut slots = vec![0];
        slots.extend_from_slice(&offsets.saved);
        slots.extend((0..u64::from(flags)).map(|i| offsets.flags + i));
        self.f.activation = Activation {
            slots,
            base: None,
            state: offsets.state,
            on: true,
            protocol: kind.and_then(|kind| self.typed.suspension.resumes(kind)),
            input: 0,
            formed: vec![NONE; projections.len()],
            replaced: Vec::new(),
        };
        Frame {
            file: record.source.0,
            locals: locals.start,
            values: values.start,
            blocks: blocks.start,
            projections: projections.start,
            result,
        }
    }

    /// Orders the blocks of body `at` that `roots` reach and places its
    /// cells: a saved one in its frame slot.
    fn prepare(&mut self, frame: Frame, at: usize, roots: &[u32]) -> LResult<()> {
        let [locals, values, _, blocks, projections] = self.b.ranges(at);
        self.order(frame, blocks.len(), roots);
        self.eh_prepare(frame, blocks.len(), self.unwind);
        self.eh_prune(frame);
        self.survey(frame, at);
        self.local_places(frame, locals)?;
        self.reset_values(values.len(), projections.len());
        let saves = self.saves().expect("a generated body");
        self.f.flag_base = FRAME_SLOT + 1 + saves.locals.len() as u32 + saves.values.len() as u32;
        self.mark_saved(frame, saves, values.len(), blocks.len());
        Ok(())
    }

    /// The frame slot of local `local` of the body being lowered, when it
    /// has one: the environment is the frame, whose first fields its
    /// captures are.
    pub(super) fn framed_local(&self, local: u32) -> Option<u32> {
        let saves = self.saves()?;
        if local == 0 {
            return Some(FRAME_SLOT);
        }
        let &cell = saves.locals.get(&local)?;
        let locals = self.b.ranges(self.f.body)[0].start;
        let ty = self.b.locals[locals + local as usize].ty;
        (self.typed.layouts.get(ty).size != 0).then_some(FRAME_SLOT + 1 + cell)
    }

    /// Gives each saved value its frame slot: a scalar one is stored at
    /// its evaluation, whose block alone reads its operand.
    fn mark_saved(&mut self, frame: Frame, saves: &Saves, values: usize, blocks: usize) {
        let mut scalars = Vec::new();
        for (&v, &cell) in &saves.values {
            let ty = self.b.values[frame.values + v as usize].ty;
            match self.repr(ty) {
                Some(Repr::Scalar(_)) => scalars.push(v),
                Some(Repr::Obj { .. }) => {}
                _ => continue,
            }
            self.f.val_slots[v as usize] = FRAME_SLOT + 1 + cell;
        }
        if !self.f.any_stored {
            self.f.stored.clear();
            self.f.stored.resize(values, false);
        }
        for v in scalars {
            self.f.stored[v as usize] = true;
            self.f.any_stored = true;
        }
        self.f.unknown.clear();
        self.f.unknown.resize(blocks, true);
        self.f.temp_defs.clear();
        self.f.temp_defs.resize(values, NONE);
        for &block in &self.f.order {
            let b = self.b.blocks[frame.blocks + block as usize];
            for stmt in &self.b.stmts[b.first as usize..b.end as usize] {
                if let StmtKind::Value(v) = stmt.kind {
                    self.f.temp_defs[v as usize] = block;
                }
            }
        }
    }

    /// Lowers the ordered blocks and the pads after them.
    fn blocks(&mut self, frame: Frame) -> LResult<()> {
        let order = std::mem::take(&mut self.f.order);
        let lowered = order.iter().try_for_each(|&b| self.block(frame, b));
        self.f.order = order;
        self.f.visited.fill(false);
        lowered?;
        self.eh_finish(frame)?;
        self.panic_block();
        self.f.activation = Activation::default();
        Ok(())
    }

    /// The block each suspension continues at, by its index.
    fn suspended_blocks(&self, frame: Frame, saves: &Saves, of: fn(u32, u32) -> u32) -> Vec<u32> {
        let at = |&b: &u32| match self.b.blocks[frame.blocks + b as usize].term {
            BodyTerm::Suspend { next, cancel, .. } => of(next, cancel),
            _ => unreachable!("a suspending block"),
        };
        let blocks: Vec<u32> = saves.suspends.iter().map(at).collect();
        debug_assert!(!blocks.contains(&NONE), "a body built without destruction");
        blocks
    }

    /// Goes from `state`, at least `first`, to the block `blocks` has for
    /// it, by halves.
    fn dispatch(&mut self, state: Operand, first: u32, blocks: &[u32]) {
        let mut pending = vec![(NONE, first, blocks)];
        while let Some((label, first, blocks)) = pending.pop() {
            if label != NONE {
                self.start(label);
            }
            let (low, high) = blocks.split_at(blocks.len() / 2);
            let &[last] = high else {
                let (then, els) = (self.label(), self.label());
                let middle = first + low.len() as u32;
                self.branch_below(state, middle, (then, els));
                pending.push((els, middle, high));
                pending.push((then, first, low));
                continue;
            };
            match *low {
                [] => self.terminate(Term::Jump(last)),
                [one] => self.branch_below(state, first + 1, (one, last)),
                _ => unreachable!("halves differ by one"),
            }
        }
    }

    /// Branches on `state < middle`.
    fn branch_below(&mut self, state: Operand, middle: u32, (then, els): (u32, u32)) {
        let cond = self.cmp(Pred::Ult, Ty::U32, state, Operand::Int(middle));
        self.terminate(Term::Branch { cond, then, els });
    }

    /// The block that completes a body again once it returned: only
    /// `async_drop_in_place`'s has one, its last.
    fn completed_again(&self, frame: Frame, ty: TyId, count: u32) -> Option<u32> {
        let TyKind::Closure { id, .. } = self.typed.types.kind(ty) else {
            return None;
        };
        let returns = |&block: &u32| {
            matches!(
                self.b.blocks[frame.blocks + block as usize].term,
                BodyTerm::Return(_)
            )
        };
        (self.typed.is_async_drop(id)).then(|| (0..count).find(returns))?
    }

    /// Resuming a frame whose body returned or unwound.
    fn ended(
        &mut self,
        frame: Frame,
        kind: Generated,
        (state, done): (Operand, Option<u32>),
        node: u32,
    ) -> LResult<()> {
        let (returned, unwound) = match kind {
            Generated::Async => (Some(Panic::AsyncReturned), Panic::AsyncUnwound),
            Generated::Gen => (None, Panic::GenUnwound),
            Generated::Coroutine { .. } => {
                (Some(Panic::CoroutineReturned), Panic::CoroutineUnwound)
            }
        };
        let (first, second) = (self.label(), self.label());
        self.branch_below(state, UNWOUND, (first, second));
        self.start(first);
        let term = match (done, returned) {
            (Some(done), _) => Term::Jump(done),
            (None, Some(panic)) => self.resumed_panic(frame, node, panic),
            (None, None) => {
                let complete = self.f.activation.protocol.map_or(NONE, |p| p.complete);
                self.deliver(frame, complete, NONE, node)?
            }
        };
        self.terminate(term);
        self.start(second);
        let term = self.resumed_panic(frame, node, unwound);
        self.terminate(term);
        Ok(())
    }

    fn resumed_panic(&mut self, frame: Frame, node: u32, panic: Panic) -> Term {
        self.located_panic(frame, node, panic);
        Term::Unreachable
    }

    /// The end of a generated body: its frame is spent, and its resumer
    /// gets `value` as the protocol's completion.
    pub(super) fn returned(&mut self, frame: Frame, value: u32, node: u32) -> LResult<Term> {
        let complete = self.f.activation.protocol.map_or(NONE, |p| p.complete);
        self.store_state(RETURNED);
        self.deliver(frame, complete, value, node)
    }

    /// The suspension ending block `block`: the frame continues there,
    /// and its resumer gets `value` as the protocol's suspension.
    pub(super) fn suspended(
        &mut self,
        frame: Frame,
        block: u32,
        value: u32,
        node: u32,
    ) -> LResult<Term> {
        let saves = self.saves().expect("a generated body");
        let index = (saves.suspends.binary_search(&block)).expect("a suspending block");
        self.store_state(SUSPENDED + index as u32);
        let suspended = self.f.activation.protocol.map_or(NONE, |p| p.suspended);
        self.deliver(frame, suspended, value, node)
    }

    /// Returns `value` in the protocol's `variant`, which may hold none.
    fn deliver(&mut self, frame: Frame, variant: u32, value: u32, node: u32) -> LResult<Term> {
        let result = frame.result;
        let adts = &self.typed.adts;
        let variant = adts.variant_in(result, variant);
        let holds = adts.variants[variant as usize].count != 0;
        let fields = if holds { vec![value] } else { Vec::new() };
        let slot = self.construct(frame, result, variant, &fields, node)?;
        Ok(match self.sig_repr(frame, result, node, false)?.0 {
            Repr::Obj { abi: Some(ty), .. } => Term::Return {
                ty,
                value: self.load(ty, slot),
            },
            Repr::Obj { align, .. } => {
                let src = self.copy_slot(slot);
                self.transfer(result, src, align, Operand::Param(0), align);
                Term::ReturnVoid
            }
            _ => Term::ReturnVoid,
        })
    }

    /// The input of the activation that continued here ([`Rvalue::Resumed`]).
    pub(super) fn resumed_input(
        &mut self,
        frame: Frame,
        value: u32,
        node: u32,
    ) -> LResult<Option<Operand>> {
        let input = Operand::Param(self.f.activation.input);
        let t = self.b.values[frame.values + value as usize].ty;
        Ok(match self.sig_repr(frame, t, node, false)?.0 {
            Repr::Zero => None,
            Repr::Scalar(_) => Some(input),
            Repr::Obj { size, align, abi } => {
                let slot = self.obj_slot(size, align);
                match abi {
                    Some(ty) => self.emit(Inst::Store {
                        ty,
                        value: input,
                        slot,
                    }),
                    None => {
                        let dst = self.copy_slot(slot);
                        self.transfer(t, input, align, dst, align);
                    }
                }
                self.f.val_slots[value as usize] = slot;
                None
            }
        })
    }

    /// Once value `v` is evaluated: a saved object moves into the frame,
    /// and one that shares another's frame slot out of it, as the slot
    /// may be reused once the other is last read.
    pub(super) fn save_value(&mut self, frame: Frame, v: u32) {
        let slot = self.f.val_slots[v as usize];
        if slot == NONE {
            return;
        }
        let ty = self.b.values[frame.values + v as usize].ty;
        let Some(Repr::Obj { size, align, .. }) = self.repr(ty) else {
            return;
        };
        let own = self.saved_slot(v);
        let to = match own {
            Some(own) if own == slot => return,
            Some(own) => own,
            None if slot < FRAME_SLOT => return,
            None => self.obj_slot(size, align),
        };
        self.copy_between(ty, slot, to, align);
        self.f.val_slots[v as usize] = to;
    }

    /// Copies a value of `ty` between two slots.
    fn copy_between(&mut self, ty: TyId, from: u32, to: u32, align: u32) {
        let src = self.copy_slot(from);
        let dst = self.copy_slot(to);
        self.transfer(ty, src, align, dst, align);
    }

    /// The frame slot of saved value `v`.
    pub(super) fn saved_slot(&self, v: u32) -> Option<u32> {
        let saves = self.saves()?;
        saves.values.get(&v).map(|&cell| FRAME_SLOT + 1 + cell)
    }

    /// The slot of object value `ty` in `slot` as a C object of its own: a
    /// frame slot is copied out, and one with more bytes than the type.
    pub(super) fn plain_slot(&mut self, ty: TyId, slot: u32) -> u32 {
        let layout = *self.typed.layouts.get(ty);
        let exact = self.held_size(layout.size) == layout.size;
        if slot == NONE || slot < FRAME_SLOT && exact {
            return slot;
        }
        let fresh = self.exact_slot(layout.size, layout.align);
        self.copy_between(ty, slot, fresh, layout.align);
        fresh
    }

    fn load_state(&mut self) -> Operand {
        let ptr = self.frame_address(self.f.activation.state);
        self.load_ptr(Ty::U32, ptr)
    }

    fn store_state(&mut self, state: u32) {
        let ptr = self.frame_address(self.f.activation.state);
        self.emit(Inst::StorePtr {
            ty: Ty::U32,
            value: Operand::Int(state),
            ptr,
        });
    }

    /// Stores the state of a frame just constructed in `slot`.
    pub(super) fn fresh_state(&mut self, ty: TyId, slot: u32, align: u32) {
        if self.typed.types.generated(ty).is_none() {
            return;
        }
        let Some(offsets) = self.typed.layouts.frame_offsets.get(&ty) else {
            return;
        };
        let at = self.slot_field(slot, align, offsets.state);
        match at.addr {
            super::aggr::Addr::Ptr(ptr) => self.emit(Inst::StorePtr {
                ty: Ty::U32,
                value: Operand::Int(UNRESUMED),
                ptr,
            }),
            _ => self.emit(Inst::Store {
                ty: Ty::U32,
                value: Operand::Int(UNRESUMED),
                slot,
            }),
        }
    }

    /// The address `offset` bytes into the frame.
    fn frame_address(&mut self, offset: u64) -> Operand {
        let base = self.f.activation.base.expect("the frame's address");
        if offset == 0 {
            return base;
        }
        let dst = self.temp();
        let offset = self.p.int(u128::from(offset));
        self.p.insts.push(Inst::Index { dst, base, offset });
        Operand::Temp(dst)
    }

    /// Emits `inst`, its frame slot as the frame's bytes.
    pub(super) fn emit_framed(&mut self, inst: Inst) {
        let offset = |slot: u32| match slot.checked_sub(FRAME_SLOT) {
            Some(at) if slot != NONE => Some(self.f.activation.slots[at as usize]),
            _ => None,
        };
        let inst = match inst {
            Inst::Load { dst, ty, slot } if let Some(at) = offset(slot) => {
                let ptr = self.frame_address(at);
                Inst::LoadPtr { dst, ty, ptr }
            }
            Inst::Store { ty, value, slot } if let Some(at) = offset(slot) => {
                let ptr = self.frame_address(at);
                Inst::StorePtr { ty, value, ptr }
            }
            Inst::SlotAddr { dst, slot } if let Some(at) = offset(slot) => Inst::Index {
                dst,
                base: self.f.activation.base.expect("the frame's address"),
                offset: self.p.int(u128::from(at)),
            },
            inst => inst,
        };
        self.push_inst(inst);
    }

    /// Whether a generated body is being lowered.
    #[inline]
    pub(super) fn in_activation(&self) -> bool {
        self.f.activation.on
    }

    /// The projections statement `kind` uses.
    fn used_projections(&self, frame: Frame, kind: StmtKind, out: &mut Vec<u32>) {
        let mut place = |place: Place| {
            if let Place::Projection(p) = place {
                out.push(p);
            }
        };
        match kind {
            StmtKind::Store { place: p, .. } | StmtKind::Drop { place: p, .. } => place(p),
            StmtKind::BindView(at) => place(self.b.view_binds[at as usize].place),
            StmtKind::Project(p) => {
                place(self.b.projections[frame.projections + p as usize].base);
            }
            StmtKind::Select { proj, steps } => {
                let mut chain = Vec::new();
                self.b
                    .select_chain(frame.projections, proj, steps, &mut chain);
                if let Some(&first) = chain.first() {
                    place(self.b.projections[frame.projections + first as usize].base);
                }
            }
            StmtKind::Value(v) => match self.b.values[frame.values + v as usize].rvalue {
                Rvalue::Read(p)
                | Rvalue::Borrow(p)
                | Rvalue::Len(p)
                | Rvalue::IsVariant { place: p, .. }
                | Rvalue::TextEq { place: p, .. } => place(p),
                _ => {}
            },
            _ => {}
        }
    }

    /// The projections block `block` must form again, base first, for a
    /// statement that uses projection `p`.
    fn stale(&self, frame: Frame, block: u32, p: u32) -> Vec<u32> {
        let Some(saves) = self.saves() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut at = p;
        while saves.reformed.contains_key(&at) && self.f.activation.formed[at as usize] != block {
            out.push(at);
            match self.b.projections[frame.projections + at as usize].base {
                Place::Projection(base) => at = base,
                _ => break,
            }
        }
        out.reverse();
        out
    }

    /// Pushes the index values of the projections statement `kind` needs
    /// formed again in `block`, which it reads too.
    pub(super) fn stale_uses(&self, frame: Frame, block: u32, kind: StmtKind, out: &mut Vec<u32>) {
        let mut used = Vec::new();
        self.used_projections(frame, kind, &mut used);
        for p in used {
            for p in self.stale(frame, block, p) {
                for v in self.b.projections[frame.projections + p as usize]
                    .kind
                    .operands()
                {
                    out.push(v);
                }
            }
        }
    }

    /// Forms again the projections statement `kind` of `block` uses whose
    /// addresses an earlier activation may have formed, until the block's
    /// end.
    pub(super) fn reform(
        &mut self,
        frame: Frame,
        block: u32,
        stmt: crate::bodies::Stmt,
    ) -> LResult<()> {
        let kind = stmt.kind;
        let mut used = Vec::new();
        self.used_projections(frame, kind, &mut used);
        for p in used {
            for p in self.stale(frame, block, p) {
                let was = (
                    p,
                    self.f.proj_addrs[p as usize],
                    self.f.proj_meta[p as usize],
                );
                self.f.activation.replaced.push(was);
                self.project(frame, p, stmt.source)?;
                self.f.activation.formed[p as usize] = block;
            }
        }
        // What the statement itself forms.
        match kind {
            StmtKind::Project(p) => self.f.activation.formed[p as usize] = block,
            StmtKind::Select { proj, steps } => {
                let mut chain = Vec::new();
                self.b
                    .select_chain(frame.projections, proj, steps, &mut chain);
                for p in chain {
                    self.f.activation.formed[p as usize] = block;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// At a block's end, puts back the addresses it formed again: the
    /// blocks after it on other paths have the ones they had.
    pub(super) fn end_reformed(&mut self) {
        while let Some((p, at, meta)) = self.f.activation.replaced.pop() {
            self.f.proj_addrs[p as usize] = at;
            self.f.proj_meta[p as usize] = meta;
            self.f.activation.formed[p as usize] = NONE;
        }
    }
}
