//! A function's body.
//!
//! The body is numbered first (blocks by their first mention,
//! temporaries where instructions define them), then written into buffers
//! of about its size, which the shared program takes over.

use super::values::{self, Ctx, Encoded};
use super::{Encoder, memory};
use crate::lowered::{
    AsmUse, Assembly, AtomicKind, AtomicOp, Block, Function, Inst, Operand, Term, Ty,
};
use urc_lowir::lowir_assembly_builder_h::asm_model_h::FunctionUnwind;
use urc_lowir::lowir_assembly_functions_cpp::retain_assembly_function;
use urc_lowir::lowir_assembly_h::AssemblyGlobal;
use urc_lowir::lowir_builder_h::{BodyParts, OwnedBodyBuilder};
use urc_lowir::lowir_instruction_h::{Instruction, Literal, Slot, Value, kNoId as NO_ID};
use urc_lowir::lowir_local_kinds_h::SlotKind;
use urc_lowir::lowir_program_h::ArgumentFacts;
use urc_lowir::lowir_types_h::{
    IF_NONNULL, IF_SELECTOR, IF_SIGNATURE, IF_VOLATILE, IndexBounds, MemoryOrder, Opcode, Type,
    TypeKind,
};

const VOID: Type = Type(0);

/// An instruction of block `block` with no operands.
#[inline(always)]
fn instruction(op: Opcode, ty: Type, result: u32, block: u32) -> Instruction {
    let none = Value::none();
    Instruction {
        op,
        sub: 0,
        flags: 0,
        order: MemoryOrder::Relaxed,
        result,
        next: NO_ID,
        location: block,
        r#type: ty,
        ops: [none, none, none],
        extra_first: 0,
        extra_count: 0,
        immediate: 0,
    }
}

/// The buffers of the body being written, kept between bodies.
#[derive(Default)]
pub(super) struct Scratch {
    insts: Vec<Instruction>,
    pool: Vec<Value>,
    lits: Vec<Literal>,
    slots: Vec<Slot>,
    facts: Vec<ArgumentFacts>,
    /// Epoch stamping `temps`, `objs` and `labels`.
    epoch: u32,
    /// The shared body's temporary of each `%tN` and each `%oN`, stamped by `epoch`.
    temps: Vec<(u32, u32)>,
    objs: Vec<(u32, u32)>,
    /// The shared body's block of each label `^bN`, stamped by `epoch`, and the blocks named.
    labels: Vec<(u32, u32)>,
    blocks: u32,
    /// The blocks in label order.
    layout: Vec<u32>,
    /// The block being written.
    block: u32,
    /// The type of the function's C-ABI object result.
    result: Option<Type>,
}

/// `ids[at]` if stamped with `epoch`, or no ID.
#[inline(always)]
fn held(ids: &[(u32, u32)], epoch: u32, at: u32) -> u32 {
    match ids.get(at as usize) {
        Some(&(e, id)) if e == epoch => id,
        _ => NO_ID,
    }
}

#[inline(always)]
fn assign(ids: &mut Vec<(u32, u32)>, epoch: u32, at: u32, id: u32) {
    let at = at as usize;
    if at >= ids.len() {
        ids.resize(at + 1, (0, NO_ID));
    }
    ids[at] = (epoch, id);
}

impl Scratch {
    /// Names label `label`'s block at its first mention.
    #[inline(always)]
    fn mention(&mut self, label: u32) -> u32 {
        let id = held(&self.labels, self.epoch, label);
        if id != NO_ID {
            return id;
        }
        let id = self.blocks;
        self.blocks += 1;
        assign(&mut self.labels, self.epoch, label, id);
        id
    }

    /// Numbers the body: its blocks in the order the text mentions them
    /// (a label, an exception handler, a terminator's targets) and its
    /// temporaries after the `params` parameters in the order
    /// instructions define them. Returns the temporaries' count.
    fn number(&mut self, p: &crate::lowered::Program, blocks: &[Block], params: u32) -> u32 {
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            self.temps.clear();
            self.objs.clear();
            self.labels.clear();
            self.epoch = 1;
        }
        let epoch = self.epoch;
        self.blocks = 0;
        let mut inst_count = blocks.len();
        let mut pool_count = 0usize;
        self.layout = Vec::with_capacity(blocks.len());
        let mut next = params;
        for block in blocks {
            let id = self.mention(block.label);
            self.layout.push(id);
            let slice = &p.insts[block.first as usize..block.end as usize];
            inst_count += slice.len();
            for inst in slice {
                let (temp, obj) = match *inst {
                    Inst::EhTry { handler } | Inst::EhCleanup { handler } => {
                        self.mention(handler);
                        continue;
                    }
                    Inst::Unary { dst, .. }
                    | Inst::Binary { dst, .. }
                    | Inst::Cmp { dst, .. }
                    | Inst::Convert { dst, .. }
                    | Inst::Copy { dst, .. }
                    | Inst::NonNull { dst, .. }
                    | Inst::Load { dst, .. }
                    | Inst::Addr { dst, .. }
                    | Inst::DataAddr { dst, .. }
                    | Inst::SlotAddr { dst, .. }
                    | Inst::Index { dst, .. }
                    | Inst::Element { dst, .. }
                    | Inst::IndexOf { dst, .. }
                    | Inst::LoadPtr { dst, .. }
                    | Inst::LoadVolatile { dst, .. }
                    | Inst::VaArg { dst, .. }
                    | Inst::Vector { dst, .. }
                    | Inst::Fused { dst, .. }
                    | Inst::Exception { dst, .. } => (dst, false),
                    Inst::Atomic { dst, at }
                        if p.atomics[at as usize].kind != AtomicKind::Store =>
                    {
                        (dst, false)
                    }
                    Inst::Call { dst, ret, call } => {
                        pool_count += p.calls[call as usize].count as usize;
                        if ret != Ty::Void {
                            (dst, ret == Ty::Obj)
                        } else {
                            continue;
                        }
                    }
                    Inst::AsmCall { count, .. } => {
                        pool_count += count as usize;
                        continue;
                    }
                    Inst::Asm { asm, .. } => {
                        if matches!(p.assemblies[asm as usize], Assembly::BlackBox) {
                            pool_count += 1;
                        }
                        continue;
                    }
                    _ => continue,
                };
                assign(
                    if obj { &mut self.objs } else { &mut self.temps },
                    epoch,
                    temp,
                    next,
                );
                next += 1;
            }
            match block.term {
                Term::Jump(target) => {
                    self.mention(target);
                }
                Term::Branch { then, els, .. } => {
                    self.mention(then);
                    self.mention(els);
                }
                Term::Return { .. } | Term::ReturnVoid | Term::Unreachable => {}
            }
        }
        self.insts = Vec::with_capacity(inst_count);
        self.pool = Vec::with_capacity(pool_count);
        self.lits = Vec::new();
        self.facts = Vec::new();
        next
    }

    /// An instruction of the block being written that defines nothing.
    #[inline(always)]
    fn plain(&self, op: Opcode, ty: Type) -> Instruction {
        instruction(op, ty, NO_ID, self.block)
    }

    /// An instruction that defines `%t<dst>`.
    #[inline(always)]
    fn defining(&self, op: Opcode, ty: Ty, dst: u32) -> Instruction {
        instruction(
            op,
            values::scalar(ty),
            held(&self.temps, self.epoch, dst),
            self.block,
        )
    }

    /// A literal of the body and the value naming it.
    #[inline(always)]
    fn literal(&mut self, (kind, float_kind, bits): Encoded) -> Value {
        let index = self.lits.len() as u32;
        self.lits.push(bits);
        Value {
            kind,
            float_kind,
            reserved: 0,
            index,
        }
    }

    #[inline(always)]
    fn block_value(&self, label: u32) -> Value {
        Value::block(held(&self.labels, self.epoch, label))
    }

    fn take_owned(&mut self, temps: u32) -> BodyParts {
        BodyParts {
            instructions: std::mem::take(&mut self.insts),
            operands: std::mem::take(&mut self.pool),
            literals: std::mem::take(&mut self.lits),
            slots: std::mem::take(&mut self.slots),
            layout: std::mem::take(&mut self.layout),
            facts: std::mem::take(&mut self.facts),
            temps,
        }
    }
}

impl Encoder<'_, '_, '_> {
    /// States the body of function `symbol`, whose C-ABI object result, if
    /// any, is a `result`.
    pub(super) fn body(
        &mut self,
        symbol: u32,
        f: &Function,
        result: Option<Type>,
    ) -> Result<(), String> {
        let p = self.p;
        let blocks = &p.blocks[f.blocks as usize..f.blocks_end as usize];
        let temps = self.body.number(p, blocks, f.param_count);
        self.body.result = result;
        let epoch = self.body.epoch;
        for block in blocks {
            self.body.block = held(&self.body.labels, epoch, block.label);
            for inst in &p.insts[block.first as usize..block.end as usize] {
                self.inst(inst)?;
            }
            self.term(block.term)?;
        }
        let slots = &p.types[f.slots as usize..(f.slots + f.slot_count) as usize];
        let mut obj = f.objs as usize;
        self.body.slots = Vec::with_capacity(slots.len());
        for &ty in slots {
            let ty = if ty == Ty::Obj {
                obj += 1;
                values::object(p.objs[obj - 1])
            } else {
                values::scalar(ty)
            };
            self.body.slots.push(Slot {
                name: 0,
                kind: SlotKind(0),
                reserved: 0,
                index: 0,
                r#type: ty,
            });
        }
        let blocks = self.body.blocks;
        let owned = self.body.take_owned(temps);
        self.commit(symbol, blocks, owned)
    }

    /// Gives function `symbol` its body.
    fn commit(&mut self, symbol: u32, blocks: u32, owned: BodyParts) -> Result<(), String> {
        // A body's blocks are taken from their places: one the body only
        // jumps to has none.
        if owned.layout.len() as u32 != blocks || owned.layout.contains(&NO_ID) {
            return Err(String::from("a block of the body has no place"));
        }
        let program = &mut self.program;
        let mut builder = OwnedBodyBuilder::open(program, symbol).map_err(memory)?;
        let done = builder.with_program_builder(program, |body| match body.commit_owned(owned) {
            Ok(true) => Ok(()),
            Ok(false) => Err(body.construction_error().to_string_lossy().into_owned()),
            Err(error) => Err(memory(error)),
        });
        builder.into_attached(program);
        done
    }

    /// States the body of naked function `symbol`: its assembly's one
    /// invocation in one block, which nothing follows.
    pub(super) fn naked(&mut self, symbol: u32, f: &Function, u: AsmUse) -> Result<(), String> {
        let p = self.p;
        self.body.number(p, &[], f.param_count);
        self.body.slots.clear();
        self.body.blocks = 1;
        self.body.layout.push(0);
        self.body.block = 0;
        self.invoke(u.asm, &p.args[u.args as usize..(u.args + u.count) as usize])?;
        let end = self.body.plain(Opcode::Unreachable, VOID);
        self.body.insts.push(end);
        let blocks = self.body.blocks;
        let owned = self.body.take_owned(f.param_count);
        self.commit(symbol, blocks, owned)?;
        retain_assembly_function(&mut self.program, symbol, FunctionUnwind::None).map_err(memory)
    }

    /// States a module assembly block's invocation: its arguments name
    /// the invocation's own literals.
    pub(super) fn module_assembly(&mut self, u: AsmUse) -> Result<(), String> {
        let p = self.p;
        self.body.number(p, &[], 0);
        self.invoke(u.asm, &p.args[u.args as usize..(u.args + u.count) as usize])?;
        self.body.insts.clear();
        let Some(assembly) = self.program.assembly.get_mut() else {
            return Err(String::from("module assembly names no template"));
        };
        assembly.globals.push(AssemblyGlobal {
            definition: u.asm,
            arguments: std::mem::take(&mut self.body.pool),
            literals: std::mem::take(&mut self.body.lits),
        });
        Ok(())
    }

    /// `operand` read against `ctx`.
    fn value(&mut self, operand: Operand, ctx: Ctx) -> Result<Value, String> {
        Ok(match operand {
            Operand::Temp(id) => Value::temp(held(&self.body.temps, self.body.epoch, id)),
            Operand::Param(id) => Value::temp(id),
            Operand::Obj(id) => Value::temp(held(&self.body.objs, self.body.epoch, id)),
            Operand::Slot(id) => Value::slot(id),
            Operand::Sym(sym) => Value::symbol(self.symbol(sym)?),
            Operand::Data(id) => Value::symbol(self.datum(id)?),
            // `nullptr` is an integer wherever it stands.
            Operand::Null => self.body.literal(values::integer(0, Ctx::Word)),
            Operand::Int(value) => (self.body).literal(values::integer(u128::from(value), ctx)),
            Operand::Lit(at) => (self.body).literal(values::literal(self.p.lits[at as usize], ctx)),
        })
    }

    /// `%t<dst> = OP ty a[, b]`, both operands of the instruction's type.
    fn typed(
        &mut self,
        mut record: Instruction,
        ty: Ty,
        operands: &[Operand],
    ) -> Result<(), String> {
        for (at, &operand) in operands.iter().enumerate() {
            record.ops[at] = self.value(operand, Ctx::of(ty))?;
        }
        self.body.insts.push(record);
        Ok(())
    }

    fn inst(&mut self, inst: &Inst) -> Result<(), String> {
        let p = self.p;
        let pointer = Ctx::of(Ty::Ptr);
        let record = match *inst {
            Inst::Unary { dst, op, ty, a } => {
                let mut record = self.body.defining(Opcode::Unary, ty, dst);
                record.sub = values::unary(op);
                return self.typed(record, ty, &[a]);
            }
            Inst::Binary { dst, op, ty, a, b } => {
                let mut record = self.body.defining(Opcode::Binary, ty, dst);
                (record.sub, record.flags) = values::binary(op);
                return self.typed(record, ty, &[a, b]);
            }
            Inst::Vector { dst, op, a, b } => {
                let mut record = self.body.defining(Opcode::Vector, op.result(), dst);
                record.sub = op.op.0;
                if op.takes_immediate() {
                    record.ops[2] = (self.body)
                        .literal(values::integer(u128::from(op.immediate), Ctx::of(Ty::I32)));
                }
                return self.typed(record, op.operand(), &[a, b][..op.arity()]);
            }
            Inst::Fused {
                dst,
                ty,
                double,
                args,
            } => {
                let mut record = self.body.defining(Opcode::FusedMultiplyAdd, ty, dst);
                if ty == Ty::V128 {
                    let op = crate::lowered::fused(double);
                    (record.op, record.sub) = (Opcode::Vector, op.0);
                }
                let args = &p.args[args as usize..args as usize + 3];
                return self.typed(record, ty, args);
            }
            Inst::Cmp {
                dst,
                pred,
                ty,
                a,
                b,
            } => {
                let mut record = self.body.defining(Opcode::Compare, ty, dst);
                record.sub = values::compare(pred);
                return self.typed(record, ty, &[a, b]);
            }
            Inst::Convert {
                dst,
                op,
                to,
                from,
                a,
            } => {
                let mut record = self.body.defining(Opcode::Convert, to, dst);
                (record.sub, record.flags) = values::convert(op);
                record.immediate = values::scalar(from).0 as i64;
                return self.typed(record, from, &[a]);
            }
            Inst::Copy { dst, ty, a } => {
                return self.typed(self.body.defining(Opcode::Copy, ty, dst), ty, &[a]);
            }
            Inst::NonNull { dst, a } => {
                let mut record = self.body.defining(Opcode::Copy, Ty::Ptr, dst);
                record.flags = IF_NONNULL.0;
                return self.typed(record, Ty::Ptr, &[a]);
            }
            Inst::Load { dst, ty, slot } => {
                let mut record = self.body.defining(Opcode::Load, ty, dst);
                record.ops[0] = Value::slot(slot);
                record
            }
            Inst::Store { ty, value, slot } => {
                let mut record = self.body.plain(Opcode::Store, values::scalar(ty));
                record.ops[0] = self.value(value, Ctx::of(ty))?;
                record.ops[1] = Value::slot(slot);
                record
            }
            Inst::Addr { dst, sym } => {
                let mut record = self.body.defining(Opcode::Addr, Ty::Ptr, dst);
                record.ops[0] = Value::symbol(self.symbol(sym)?);
                record
            }
            Inst::DataAddr { dst, data } => {
                let mut record = self.body.defining(Opcode::Addr, Ty::Ptr, dst);
                record.ops[0] = Value::symbol(self.datum(data)?);
                record
            }
            Inst::SlotAddr { dst, slot } => {
                let mut record = self.body.defining(Opcode::Addr, Ty::Ptr, dst);
                record.ops[0] = Value::slot(slot);
                record
            }
            Inst::Index { dst, base, offset } => {
                return self.index(dst, Ty::U8, base, offset, IndexBounds::None);
            }
            Inst::Element { dst, base, offset } => {
                return self.index(dst, Ty::U8, base, offset, IndexBounds::InBounds);
            }
            Inst::IndexOf {
                dst,
                ty,
                base,
                offset,
            } => return self.index(dst, ty, base, offset, IndexBounds::None),
            Inst::LoadPtr { dst, ty, ptr } => {
                let mut record = self.body.defining(Opcode::Load, ty, dst);
                record.ops[0] = self.value(ptr, pointer)?;
                record
            }
            Inst::LoadVolatile { dst, ty, ptr } => {
                let mut record = self.body.defining(Opcode::Load, ty, dst);
                record.flags = IF_VOLATILE.0;
                record.ops[0] = self.value(ptr, pointer)?;
                record
            }
            Inst::StorePtr { ty, value, ptr } => {
                let mut record = self.body.plain(Opcode::Store, values::scalar(ty));
                record.ops[0] = self.value(value, Ctx::of(ty))?;
                record.ops[1] = self.value(ptr, pointer)?;
                record
            }
            Inst::StoreVolatile { ty, value, ptr } => {
                let mut record = self.body.plain(Opcode::Store, values::scalar(ty));
                record.flags = IF_VOLATILE.0;
                record.ops[0] = self.value(value, Ctx::of(ty))?;
                record.ops[1] = self.value(ptr, pointer)?;
                record
            }
            Inst::CopyObj { obj, src, dst } => {
                // The alignment's logarithm and the size, beside a void
                // type.
                let (size, align) = p.objs[obj as usize];
                let mut record = self.body.plain(Opcode::CopyObject, VOID);
                record.sub = align.trailing_zeros() as u8;
                record.immediate = size as i64;
                record.ops[0] = self.value(src, pointer)?;
                record.ops[1] = self.value(dst, pointer)?;
                record
            }
            Inst::VaStart { list } => {
                let mut record = self.body.plain(Opcode::VaStart, VOID);
                record.ops[0] = self.value(list, pointer)?;
                record
            }
            Inst::VaArg { dst, ty, list } => {
                let mut record = self.body.defining(Opcode::VaArg, ty, dst);
                record.ops[0] = self.value(list, pointer)?;
                record
            }
            Inst::Atomic { dst, at } => return self.atomic(dst, p.atomics[at as usize]),
            Inst::Asm { asm, ptr } => {
                let args: &[Operand] = match p.assemblies[asm as usize] {
                    Assembly::BlackBox => &[ptr],
                    _ => &[],
                };
                return self.invoke(asm, args);
            }
            Inst::AsmCall { asm, args, count } => {
                return self.invoke(asm, &p.args[args as usize..(args + count) as usize]);
            }
            Inst::Call { dst, ret, call } => return self.call(dst, ret, call),
            Inst::EhTry { handler } => {
                let mut record = self.body.plain(Opcode::EhTry, VOID);
                record.ops[0] = self.body.block_value(handler);
                record
            }
            Inst::EhCleanup { handler } => {
                let mut record = self.body.plain(Opcode::EhCleanup, VOID);
                record.ops[0] = self.body.block_value(handler);
                record
            }
            Inst::EhEnd => self.body.plain(Opcode::EhEnd, VOID),
            Inst::EhCatchAll { selector } => {
                let mut record = self.body.plain(Opcode::EhCatchAll, VOID);
                record.flags = IF_SELECTOR.0;
                record.immediate = i64::from(selector);
                record
            }
            Inst::Exception { dst, ty } => self.body.defining(Opcode::Exception, ty, dst),
        };
        self.body.insts.push(record);
        Ok(())
    }

    /// `%t<dst> = index ty base, offset`: the element type beside a
    /// pointer base and an offset read against no type.
    fn index(
        &mut self,
        dst: u32,
        ty: Ty,
        base: Operand,
        offset: Operand,
        bounds: IndexBounds,
    ) -> Result<(), String> {
        let mut record = self.body.defining(Opcode::Index, ty, dst);
        record.set_index_bounds(bounds);
        record.ops[0] = self.value(base, Ctx::of(Ty::Ptr))?;
        record.ops[1] = self.value(offset, Ctx::Wide)?;
        self.body.insts.push(record);
        Ok(())
    }

    /// An atomic operation: the address a pointer, the operands of the
    /// operation's type, the expected value of a compare-exchange an
    /// address; the failure order in the instruction's sub-operation.
    fn atomic(&mut self, dst: u32, atomic: AtomicOp) -> Result<(), String> {
        let (pointer, typed) = (Ctx::of(Ty::Ptr), Ctx::of(atomic.ty));
        let (code, operands): (Opcode, &[(Operand, Ctx)]) = match atomic.kind {
            AtomicKind::Load => (Opcode::AtomicLoad, &[(atomic.ptr, pointer)]),
            AtomicKind::Store => (
                Opcode::AtomicStore,
                &[(atomic.a, typed), (atomic.ptr, pointer)],
            ),
            AtomicKind::Exchange => (
                Opcode::AtomicExchange,
                &[(atomic.ptr, pointer), (atomic.a, typed)],
            ),
            AtomicKind::AddFetch => (
                Opcode::AtomicAddFetch,
                &[(atomic.ptr, pointer), (atomic.a, typed)],
            ),
            AtomicKind::CompareExchange => (
                Opcode::AtomicCompareExchange,
                &[
                    (atomic.ptr, pointer),
                    (atomic.a, pointer),
                    (atomic.b, typed),
                ],
            ),
        };
        let mut record = match atomic.kind {
            AtomicKind::Store => self.body.plain(code, values::scalar(atomic.ty)),
            _ => self.body.defining(code, atomic.ty, dst),
        };
        record.order = MemoryOrder(atomic.order);
        if atomic.kind == AtomicKind::CompareExchange {
            record.sub = atomic.failure;
        }
        for (at, &(operand, ctx)) in operands.iter().enumerate() {
            record.ops[at] = self.value(operand, ctx)?;
        }
        self.body.insts.push(record);
        Ok(())
    }

    /// `asm @asm<asm>(args)`: each argument read as the template's
    /// operand takes it, the values in the body's operand pool.
    fn invoke(&mut self, asm: u32, args: &[Operand]) -> Result<(), String> {
        let mut record = self.body.plain(Opcode::Asm, VOID);
        record.immediate = i64::from(asm);
        let first = self.body.pool.len();
        for (at, &arg) in args.iter().enumerate() {
            let ctx = (self.templates.get(asm as usize))
                .and_then(|contexts| contexts.get(at))
                .copied()
                .unwrap_or(Ctx::Wide);
            let value = self.value(arg, ctx)?;
            self.body.pool.push(value);
        }
        record.extra_first = first as u32;
        record.extra_count = args.len() as u32;
        self.body.insts.push(record);
        Ok(())
    }

    /// A call: its callee, then its arguments in the operand pool, each
    /// read against no type and then as a float parameter takes it; an
    /// indirect call states its own signature.
    fn call(&mut self, dst: u32, ret: Ty, call: u32) -> Result<(), String> {
        let p = self.p;
        let site = p.calls[call as usize];
        let abi = match p.call_abis.binary_search_by_key(&call, |&(c, _)| c) {
            Ok(at) => Some(p.call_abis[at].1),
            Err(_) => None,
        };
        let ret_obj = abi.and_then(|a| a.ret);
        let result = Self::result(ret, ret_obj);
        let mut record = self.body.plain(Opcode::Call, result);
        record.result = match ret {
            Ty::Void => NO_ID,
            Ty::Obj => held(&self.body.objs, self.body.epoch, dst),
            _ => held(&self.body.temps, self.body.epoch, dst),
        };
        record.ops[0] = self.value(site.callee, Ctx::Wide)?;
        let args = &p.args[site.args as usize..(site.args + site.count) as usize];
        let literal = |arg: &Operand| matches!(arg, Operand::Int(_) | Operand::Lit(_));
        let params: &[Ty] = if site.sig != u32::MAX {
            let fixed = abi.map_or(site.count, |a| a.fixed);
            &p.types[site.sig as usize..(site.sig + fixed) as usize]
        } else if let Operand::Sym(callee) = site.callee
            && args.iter().any(literal)
        {
            self.callee_params(callee)?
        } else {
            &[]
        };
        let first = self.body.pool.len();
        for (at, &arg) in args.iter().enumerate() {
            let value = match (arg, params.get(at)) {
                (Operand::Int(value), Some(&param)) => {
                    let read = values::integer(u128::from(value), Ctx::Wide);
                    (self.body).literal(values::float_argument(read, Ctx::of(param)))
                }
                (Operand::Lit(at), Some(&param)) => {
                    let read = values::literal(p.lits[at as usize], Ctx::Wide);
                    (self.body).literal(values::float_argument(read, Ctx::of(param)))
                }
                _ => self.value(arg, Ctx::Wide)?,
            };
            self.body.pool.push(value);
        }
        record.extra_first = first as u32;
        record.extra_count = args.len() as u32;
        // The classes of objects past a variadic call's fixed parameters.
        if let Some(abi) = abi {
            let (first, end) = abi.tails;
            let instruction = self.body.insts.len() as u32;
            for &(argument, classes) in p
                .tail_classes
                .get(first as usize..end as usize)
                .unwrap_or(&[])
            {
                self.body.facts.push(ArgumentFacts::new(
                    instruction,
                    argument,
                    values::tail_classes(classes),
                    TypeKind::Void,
                ));
            }
        }
        if site.sig != u32::MAX {
            let facts = (abi.is_some_and(|a| a.variadic), site.noreturn, ret_obj);
            let first = self.parameters(params, abi.map_or(0, |a| a.objs))?;
            let signature = self.signature(first, result, facts, (false, false))?;
            record.flags = IF_SIGNATURE.0;
            record.immediate = i64::from(signature);
        }
        self.body.insts.push(record);
        Ok(())
    }

    fn term(&mut self, term: Term) -> Result<(), String> {
        let record = match term {
            Term::Jump(target) => {
                let mut record = self.body.plain(Opcode::Jump, VOID);
                record.ops[0] = self.body.block_value(target);
                record
            }
            Term::Branch { cond, then, els } => {
                let mut record = self.body.plain(Opcode::Branch, VOID);
                record.ops[0] = self.value(cond, Ctx::of(Ty::I64))?;
                record.ops[1] = self.body.block_value(then);
                record.ops[2] = self.body.block_value(els);
                record
            }
            Term::Return { ty, value } => {
                // An object result is the function's own.
                let result = match self.body.result {
                    Some(object) if ty == Ty::Obj => object,
                    _ => values::scalar(ty),
                };
                let mut record = self.body.plain(Opcode::Return, result);
                record.ops[0] = self.value(value, Ctx::of(ty))?;
                record
            }
            Term::ReturnVoid => self.body.plain(Opcode::Return, VOID),
            Term::Unreachable => self.body.plain(Opcode::Unreachable, VOID),
        };
        self.body.insts.push(record);
        Ok(())
    }
}
