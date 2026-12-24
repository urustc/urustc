use super::function_ir_cpp::copy_argument_facts;
use super::lowir_instruction_h::*;
use super::lowir_program_h::{ArgumentFacts, FunctionBody, FunctionWrites, MathFunction, Program};
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, IF_SIGNATURE, Opcode, Type, TypeKind, ValueKind,
};
use crate::compat::BadAlloc;
use crate::compat::indexed::{
    DenseSliceMut, OptIdx, OwnedCsr, OwnedDfsOrder, OwnedIdxVec, OwnedOptIdxVec, ValidIdx,
};

pub use super::function_ir_cpp::{
    accessed_pointer, allocated, allocation_call, append_block, append_instruction,
    append_operands, append_temp, build_cfg, build_cfg_edges, build_cfg_light, build_dom_children,
    call_may_write_memory, comes_before, compact_body, complete_cfg, constant_contents, count_uses,
    escaped_slots, exclusive_result_escapes, find_allocation_functions, find_handler_reached,
    find_handler_readers, find_sealed_globals, find_unwritten_globals, first_handler_exit,
    fresh_result_call, insert_after, instruction_count, integer_value, literal_value,
    map_instruction_blocks, materialize_call_target, may_unwind, phi_incoming, phi_input,
    previous_in_block, read_readonly_address, read_readonly_scalar, releasing_call,
    remove_phi_incoming, rename_phi_incoming, rename_phi_successors, replace_all_uses,
    unlink_after,
};

/// A borrowed instruction table for read-only block links. A sentinel can never
/// name an element, even if the backing slice exceeds the ID range.
pub struct InstructionWindow<'a>(&'a [Instruction]);

impl<'a> InstructionWindow<'a> {
    #[inline(always)]
    pub fn new(body: &'a FunctionBody) -> Self {
        Self::from_slice(&body.instructions)
    }

    #[inline(always)]
    pub fn from_slice(instructions: &'a [Instruction]) -> Self {
        let len = instructions.len().min(kNoId as usize);
        Self(&instructions[..len])
    }

    #[inline(always)]
    pub fn as_slice(self) -> &'a [Instruction] {
        self.0
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Check a single demanded link without prefetching its successor. An
    /// invalid non-sentinel link is outside the C++ body's dense-ID invariant.
    #[inline(always)]
    pub fn link(&self, id: InstId) -> Option<&'a Instruction> {
        let inst = self.0.get(id as usize);
        debug_assert!(inst.is_some() || id == kNoId, "invalid instruction link");
        inst
    }
}

#[inline]
pub fn type_bits(r#type: Type) -> u64 {
    r#type.0
}

#[inline]
pub fn is_commutative(inst: &Instruction) -> bool {
    if inst.op == Opcode::Binary && inst.r#type.is_float() {
        return BinaryOp(inst.sub) == BinaryOp::Add || BinaryOp(inst.sub) == BinaryOp::Mul;
    }
    if inst.op == Opcode::Binary && inst.r#type.is_integer() {
        return matches!(
            BinaryOp(inst.sub),
            BinaryOp::Add | BinaryOp::Mul | BinaryOp::And | BinaryOp::Or | BinaryOp::Xor
        );
    }
    inst.op == Opcode::Compare
        && matches!(
            ComparePredicate(inst.sub),
            ComparePredicate::Eq | ComparePredicate::Ne
        )
}

/// Visit the current operand by value. A callback may demand or edit the
/// body before returning a replacement, so a slot borrow does not span it.
/// An error stops at the current slot without visiting or writing later ones.
#[inline(always)]
pub(crate) fn for_each_operand_edit<E>(
    body: &mut FunctionBody,
    id: InstId,
    mut f: impl FnMut(&mut FunctionBody, Value) -> Result<Option<Value>, E>,
) -> Result<(), E> {
    let id = id as usize;
    for k in 0..3 {
        let value = body.instructions[id].ops[k];
        if let Some(value) = f(body, value)? {
            body.instructions[id].ops[k] = value;
        }
    }
    let mut k = 0u32;
    while k < body.instructions[id].extra_count {
        let at = body.instructions[id].extra_first.wrapping_add(k) as usize;
        let value = body.operands[at];
        if let Some(value) = f(body, value)? {
            body.operands[at] = value;
        }
        k = k.wrapping_add(1);
    }
    Ok(())
}

/// Visit a detached instruction whose inline slots do not belong to the
/// body. The callback may append/relink body instructions or add temps and
/// literals. A pool slot is read, released and then reacquired for a write.
#[inline(always)]
pub fn for_each_detached_operand_edit<E>(
    body: &mut FunctionBody,
    inst: &mut Instruction,
    mut f: impl FnMut(&mut FunctionBody, Value) -> Result<Option<Value>, E>,
) -> Result<(), E> {
    for slot in &mut inst.ops {
        if let Some(value) = f(body, *slot)? {
            *slot = value;
        }
    }
    for k in 0..inst.extra_count {
        let at = inst.extra_first.wrapping_add(k) as usize;
        let value = body.operands[at];
        if let Some(value) = f(body, value)? {
            body.operands[at] = value;
        }
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn operand_out_of_bounds(index: usize, len: usize) -> ! {
    panic!("operand index {index} out of bounds for length {len}");
}

#[inline(always)]
pub fn for_each_operand_const<E>(
    body: &FunctionBody,
    inst: &Instruction,
    mut f: impl FnMut(&Value) -> Result<(), E>,
) -> Result<(), E> {
    for value in &inst.ops {
        f(value)?;
    }
    if inst.extra_count != 0 {
        let first = inst.extra_first as usize;
        let count = inst.extra_count as usize;
        let len = body.operands.len();
        let end = first + count;
        let extra = if end <= len {
            &body.operands[first..end]
        } else if first <= len {
            &body.operands[first..len]
        } else {
            &[]
        };
        for value in extra {
            f(value)?;
        }
        if end > len {
            operand_out_of_bounds(first.min(len) + extra.len(), len);
        }
    }
    Ok(())
}

/// Safe zero-check unlink operating on pre-validated dense block and instruction slices.
#[inline(always)]
pub(super) fn unlink_after_dense<'b, 'i>(
    blocks: &mut DenseSliceMut<'b, '_, super::lowir_program_h::Block>,
    instructions: &mut DenseSliceMut<'i, '_, Instruction>,
    block: ValidIdx<'b>,
    prev: OptIdx<'i>,
    inst: ValidIdx<'i>,
) {
    let b = &mut blocks[block];
    let next = instructions[inst].next;
    match prev.get() {
        None => b.first = next,
        Some(prev_idx) => instructions[prev_idx].next = next,
    }
    if b.last == inst.raw() {
        b.last = prev.raw();
    }
    instructions[inst].next = kNoId;
}

/// Visit the inline operands and the pool slots lent separately by their owner.
#[inline(always)]
pub(crate) fn for_each_operand_mut<E>(
    operands: &mut [Value],
    inst: &mut Instruction,
    mut f: impl FnMut(&mut Value) -> Result<(), E>,
) -> Result<(), E> {
    for value in &mut inst.ops {
        f(value)?;
    }
    if inst.extra_count != 0 {
        let first = inst.extra_first as usize;
        let count = inst.extra_count as usize;
        let len = operands.len();
        let end = first + count;
        let extra = if end <= len {
            &mut operands[first..end]
        } else if first <= len {
            &mut operands[first..len]
        } else {
            &mut []
        };
        let visited = extra.len();
        for value in extra {
            f(value)?;
        }
        if end > len {
            operand_out_of_bounds(first.min(len) + visited, len);
        }
    }
    Ok(())
}

#[cfg(test)]
mod operand_tests {
    use super::*;
    use crate::lowir_builder_cpp::make_instruction;

    #[test]
    fn partial_operands_preserve_early_error() {
        let mut inst = make_instruction(
            Opcode::Call,
            Type::scalar(super::super::lowir_types_h::TypeKind::Void),
        );
        let mut body = FunctionBody::default();
        body.operands = vec![Value::temp(1), Value::temp(2)];
        inst.extra_first = 1;
        inst.extra_count = 2;
        let mut visits = 0;
        let result = for_each_operand_mut(&mut body.operands, &mut inst, |value| {
            visits += 1;
            if visits == 4 {
                *value = Value::temp(3);
                Err(())
            } else {
                Ok(())
            }
        });
        assert_eq!(result, Err(()));
        assert_eq!(visits, 4);
        assert!(body.operands[0] == Value::temp(1));
        assert!(body.operands[1] == Value::temp(3));
    }

    #[test]
    fn edit_lends_body_between_slot_reads_and_stops_on_callback_error() {
        let mut body = FunctionBody::default();
        let mut inst = make_instruction(Opcode::Call, Type::scalar(TypeKind::Void));
        inst.ops = [Value::temp(7), Value::temp(8), Value::temp(9)];
        inst.extra_first = 1;
        inst.extra_count = 2;
        body.instructions.push(inst);
        body.operands.extend([Value::temp(1), Value::temp(2)]);
        let mut values = Vec::new();
        let result = for_each_operand_edit(&mut body, 0, |body, value| {
            values.push(value.index);
            body.literals.push(Literal {
                low: u64::from(value.index),
                high: 0,
            });
            // CFG-style demands above take place before this current slot is
            // written. Use an early error while the rest of the row is invalid.
            if values.len() == 4 {
                Err(4)
            } else if values.len() == 1 {
                Ok(Some(Value::temp(23)))
            } else {
                Ok(None)
            }
        });
        assert_eq!(result, Err(4));
        assert_eq!(values, [7, 8, 9, 2]);
        assert_eq!(body.instructions[0].ops[0].index, 23);
        assert_eq!(body.operands[1].index, 2);
        assert_eq!(
            body.literals.iter().map(|x| x.low).collect::<Vec<_>>(),
            [7, 8, 9, 2]
        );
    }

    #[test]
    fn detached_operand_edits_keep_the_snapshot_through_body_growth() {
        let ty = Type::scalar(TypeKind::Void);
        let mut body = FunctionBody::default();
        let mut inst = make_instruction(Opcode::Call, ty);
        inst.ops = [Value::temp(7), Value::temp(8), Value::temp(9)];
        inst.extra_first = 1;
        inst.extra_count = 1;
        body.operands.extend([Value::temp(1), Value::temp(2)]);
        for_each_detached_operand_edit(&mut body, &mut inst, |body, value| {
            body.instructions.push(make_instruction(Opcode::Copy, ty));
            Ok::<_, std::convert::Infallible>(Some(Value::temp(value.index + 10)))
        })
        .unwrap();
        assert_eq!(body.instructions.len(), 4);
        assert_eq!(inst.ops.map(|value| value.index), [17, 18, 19]);
        assert_eq!(body.operands[0].index, 1);
        assert_eq!(body.operands[1].index, 12);
    }

    #[test]
    fn partial_const_operands_preserve_order_and_early_error() {
        let mut inst = make_instruction(Opcode::Call, Type::scalar(TypeKind::Void));
        let mut body = FunctionBody::default();
        body.operands.extend([Value::temp(1), Value::temp(2)]);
        inst.ops = [Value::temp(7), Value::temp(8), Value::temp(9)];
        inst.extra_first = 1;
        inst.extra_count = 2;
        let mut values = Vec::new();
        let result = for_each_operand_const(&body, &inst, |value| {
            values.push(value.index);
            if values.len() == 4 { Err(4) } else { Ok(()) }
        });
        assert_eq!(result, Err(4));
        assert_eq!(values, [7, 8, 9, 2]);
    }
}

/// Lend only the current successor slot. The caller gives us the two
/// disjoint fields rather than lending the owner behind an element borrow.
#[inline]
pub(super) fn for_each_successor_mut<E>(
    operands: &mut [Value],
    term: &mut Instruction,
    mut f: impl FnMut(&mut BlockId) -> Result<(), E>,
) -> Result<(), E> {
    if term.op == Opcode::Jump {
        f(&mut term.ops[0].index)?;
    } else if term.op == Opcode::Branch {
        f(&mut term.ops[1].index)?;
        f(&mut term.ops[2].index)?;
    } else if term.op == Opcode::Switch {
        f(&mut term.ops[1].index)?;
        for_each_strided_target_mut::<2, E>(operands, term.extra_first, term.extra_count, 1, f)?;
    } else if term.op == Opcode::IndirectJump {
        for_each_strided_target_mut::<1, E>(operands, term.extra_first, term.extra_count, 0, f)?;
    }
    Ok(())
}

#[inline]
pub(super) fn redirect_successors(body: &mut FunctionBody, id: InstId, old: BlockId, new: BlockId) {
    for_each_successor_mut(
        &mut body.operands,
        &mut body.instructions[id as usize],
        |target| {
            if *target == old {
                *target = new;
            }
            Ok::<(), std::convert::Infallible>(())
        },
    )
    .unwrap();
}

/// Bound a complete row once. If its declared extent is not available, retain
/// the original demanded prefix and callback error before checking a later slot.
#[inline]
pub(super) fn for_each_strided_target_mut<const STRIDE: usize, E>(
    operands: &mut [Value],
    first: u32,
    count: u32,
    mut k: u32,
    mut f: impl FnMut(&mut BlockId) -> Result<(), E>,
) -> Result<(), E> {
    const { assert!(STRIDE == 1 || STRIDE == 2) };
    if k >= count {
        return Ok(());
    }
    // A full even-stride u32 row can wrap in the original walk. Keep
    // that path in the iterator's explicit counter fallback.
    if !(STRIDE == 2 && k == 0 && count == u32::MAX)
        && let Some(end) = first.checked_add(count)
        && let Some(row) = operands.get_mut(first.wrapping_add(k) as usize..end as usize)
    {
        for target in row.iter_mut().step_by(STRIDE) {
            f(&mut target.index)?;
        }
    } else {
        while k < count {
            f(&mut operands[first.wrapping_add(k) as usize].index)?;
            k = k.wrapping_add(STRIDE as u32);
        }
    }
    Ok(())
}

#[inline]
pub(super) fn for_each_successor_const<E>(
    body: &FunctionBody,
    term: &Instruction,
    mut f: impl FnMut(BlockId) -> Result<(), E>,
) -> Result<(), E> {
    for_each_successor_ref(body, term, |target| f(*target))
}

/// Read the original successor slots in order. Lend only the demanded
/// slot, so the callback can still short-circuit its read. Do not demand a
/// switch suffix before the default callback succeeds, or read a case value.
#[inline]
pub(super) fn for_each_successor_ref<E>(
    body: &FunctionBody,
    term: &Instruction,
    mut f: impl FnMut(&BlockId) -> Result<(), E>,
) -> Result<(), E> {
    if term.op == Opcode::Jump {
        f(&term.ops[0].index)?;
    } else if term.op == Opcode::Branch {
        f(&term.ops[1].index)?;
        f(&term.ops[2].index)?;
    } else if term.op == Opcode::Switch {
        f(&term.ops[1].index)?;
        let start = term.extra_first as usize;
        let end = start.wrapping_add(term.extra_count as usize);
        let extra = &body.operands[start..end];
        let mut k = 1usize;
        while k < extra.len() {
            f(&extra[k].index)?;
            k += 2;
        }
    } else if term.op == Opcode::IndirectJump {
        let start = term.extra_first as usize;
        let end = start.wrapping_add(term.extra_count as usize);
        for op in &body.operands[start..end] {
            f(&op.index)?;
        }
    }
    Ok(())
}

#[inline(always)]
pub fn is_pure(inst: &Instruction) -> bool {
    match inst.op {
        Opcode::Const
        | Opcode::Copy
        | Opcode::Phi
        | Opcode::Addr
        | Opcode::FrameAddress
        | Opcode::Index
        | Opcode::Unary
        | Opcode::Binary
        | Opcode::FusedMultiplyAdd
        | Opcode::Compare
        | Opcode::Select
        | Opcode::Convert => true,
        Opcode::Vector => {
            let op = super::lowir_types_h::VectorOp(inst.sub);
            op.0 < super::lowir_types_h::VectorOp::Roundps.0
                || op.0 > super::lowir_types_h::VectorOp::Roundsd.0
        }
        _ => false,
    }
}
#[inline(always)]
pub fn is_eh_instruction(op: Opcode) -> bool {
    const OPS: u64 = 1 << Opcode::EhTry.0
        | 1 << Opcode::EhCleanup.0
        | 1 << Opcode::EhCatch.0
        | 1 << Opcode::EhFilter.0
        | 1 << Opcode::EhCatchAll.0
        | 1 << Opcode::EhEnd.0
        | 1 << Opcode::Throw.0
        | 1 << Opcode::Resume.0
        | 1 << Opcode::Exception.0
        | 1 << Opcode::ExceptionSelector.0;
    op.0 < 64 && OPS >> op.0 & 1 != 0
}
#[inline(always)]
pub fn may_write_memory(program: &Program, inst: &Instruction) -> bool {
    match inst.op {
        Opcode::Asm
        | Opcode::Store
        | Opcode::ReadMxcsr
        | Opcode::MemorySize
        | Opcode::MemoryGrow
        | Opcode::WriteMxcsr
        | Opcode::StackRestore
        | Opcode::AtomicStore
        | Opcode::AtomicAddFetch
        | Opcode::AtomicExchange
        | Opcode::AtomicCompareExchange
        | Opcode::AtomicThreadFence
        | Opcode::AtomicSignalFence
        | Opcode::AtomicLoad
        | Opcode::VaStart
        | Opcode::VaArg
        | Opcode::CopyObject
        | Opcode::ZeroInit
        | Opcode::Throw
        | Opcode::Resume => true,
        Opcode::Call => call_may_write_memory(program, inst),
        _ => is_eh_instruction(inst.op),
    }
}
pub use super::lowir_model_h::storage_bytes;
pub const BF_PLACED: u8 = 1;
pub const BF_REACHABLE: u8 = 2;
pub const BF_HANDLER: u8 = 4;
pub const BF_EH: u8 = 8;
pub const BF_ADDRESS: u8 = 16;

#[derive(Default)]
pub struct DomChildren {
    // Use Rust field destruction to release scratch in the original order
    // (OwnedCsr drops targets/children before offsets/first).
    pub csr: OwnedCsr,
}

impl DomChildren {
    #[inline(always)]
    pub fn first(&self) -> &[u32] {
        self.csr.offsets()
    }

    #[inline(always)]
    pub fn children(&self) -> &[u32] {
        self.csr.targets()
    }
}

// Cfg edge invariant: flags has
// block_count entries; succ, handler and pred are committed OwnedCsrs with
// block_count rows and col_bound <= block_count. Once complete_cfg has run,
// idom, dom_in and dom_out have block_count entries too.
#[derive(Default)]
#[repr(transparent)]
pub struct Cfg {
    tables: CfgTables,
}

/// The vectors stay in source destruction order.
#[derive(Default)]
pub struct CfgTables {
    pub block_count: u32,
    // Use Rust field destruction to release scratch in the original order.
    pub scratch_stack: Vec<(BlockId, u32)>,
    pub scratch: Vec<u32>,
    pub tree: DomChildren,
    pub dom_out: Vec<u32>,
    pub dom_in: Vec<u32>,
    pub idom: OwnedOptIdxVec,
    pub rpo_index: Vec<u32>,
    pub dfs: OwnedDfsOrder,
    pub rpo: OwnedIdxVec,
    pub flags: Vec<u8>,
    pub handler: OwnedCsr,
    pub pred: OwnedCsr,
    pub succ: OwnedCsr,
}

impl std::ops::Deref for Cfg {
    type Target = CfgTables;

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.tables
    }
}

/// Offsets and targets borrowed together from one CFG's edge table.
pub(super) struct CfgEdges<'a> {
    first: &'a [u32],
    targets: &'a [BlockId],
}

impl CfgEdges<'_> {
    #[inline(always)]
    fn count(&self, block: BlockId) -> u32 {
        self.first[block.wrapping_add(1) as usize].wrapping_sub(self.first[block as usize])
    }

    #[inline]
    pub(super) fn visit<E>(
        &self,
        block: usize,
        mut f: impl FnMut(BlockId) -> Result<(), E>,
    ) -> Result<(), E> {
        let range = self.first[block] as usize..self.first[block + 1] as usize;
        if let Some(row) = self.targets.get(range.clone()) {
            for &target in row {
                f(target)?;
            }
        } else {
            // A partial graph can still have a readable prefix. Read each
            // target only when the preceding visitor has returned.
            for index in range {
                f(self.targets[index])?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod cfg_edge_tests {
    use super::CfgEdges;

    #[test]
    fn partial_row_preserves_early_visitor_error() {
        let edges = CfgEdges {
            first: &[0, 2],
            targets: &[7],
        };
        assert_eq!(edges.visit(0, Err), Err(7));
    }
}

impl Cfg {
    // Only the builders and the edge compactor can borrow the tables for
    // writing. Their keys are constructed in their implementation files.
    #[inline(always)]
    pub(super) fn build_tables(
        &mut self,
        _: super::function_ir_cpp::CfgBuildKey,
    ) -> &mut CfgTables {
        &mut self.tables
    }

    #[inline(always)]
    pub(super) fn compact_tables(
        &mut self,
        _: super::cfg_cleanup_cpp::CfgCompactKey,
    ) -> &mut CfgTables {
        &mut self.tables
    }

    #[inline(always)]
    pub(super) fn successors(&self) -> CfgEdges<'_> {
        CfgEdges {
            first: self.succ.offsets(),
            targets: self.succ.targets(),
        }
    }

    #[inline(always)]
    pub(super) fn handler_targets(&self) -> CfgEdges<'_> {
        CfgEdges {
            first: self.handler.offsets(),
            targets: self.handler.targets(),
        }
    }

    #[inline(always)]
    pub fn succ_count(&self, b: BlockId) -> u32 {
        self.tables.succ.row_len(b)
    }
    #[inline(always)]
    pub fn pred_count(&self, b: BlockId) -> u32 {
        self.tables.pred.row_len(b)
    }
    #[inline(always)]
    pub fn reachable(&self, b: BlockId) -> bool {
        self.flags[b as usize] & BF_REACHABLE != 0
    }
    #[inline(always)]
    pub fn dominates(&self, a: BlockId, b: BlockId) -> bool {
        self.dom_in[a as usize] <= self.dom_in[b as usize]
            && self.dom_out[b as usize] <= self.dom_out[a as usize]
    }
}

pub const kSeveralBlocks: BlockId = kNoId - 1;

/// Which table supplies ABI argument facts for an instruction clone.
#[derive(Clone, Copy)]
pub(super) enum ArgumentFactsSource<'a> {
    SameBody,
    Other(&'a [ArgumentFacts]),
}

impl<'a> ArgumentFactsSource<'a> {
    #[inline(always)]
    pub(super) fn table<'body>(self, body: &'body FunctionBody) -> &'body [ArgumentFacts]
    where
        'a: 'body,
    {
        match self {
            Self::SameBody => &body.argument_facts,
            Self::Other(table) => table,
        }
    }
}

/// Append the mapped instruction, then copy its argument facts one at a time.
pub(super) fn append_copy(
    body: &mut FunctionBody,
    from: ArgumentFactsSource<'_>,
    source: InstId,
    inst: &Instruction,
) -> Result<InstId, BadAlloc> {
    let classes =
        !from.table(body).is_empty() && (inst.op == Opcode::Call || inst.op == Opcode::VaArg);
    let id = append_instruction(body, *inst)?;
    if classes {
        copy_argument_facts(body, from, source, id)?;
    }
    Ok(id)
}

pub fn typed_types_apart(a: Type, b: Type) -> bool {
    if a.is_integer() && b.is_integer() {
        return super::lowir_types_h::integer_bits(a.kind())
            != super::lowir_types_h::integer_bits(b.kind());
    }
    a.kind() != b.kind()
}
pub fn allocation_apart(program: &Program, body: &FunctionBody, a: Value, b: Value) -> bool {
    (allocated(program, body, a) && comes_before(program, body, b, a))
        || (allocated(program, body, b) && comes_before(program, body, a, b))
}
pub fn scalar_operand_type(inst: &Instruction) -> Type {
    if inst.op == Opcode::Convert {
        return super::lowir_records_h::convert_source_type(inst);
    }
    if inst.op == Opcode::Index {
        return Type::scalar(TypeKind::I64);
    }
    inst.r#type
}
pub fn errno_only_call(program: &Program, inst: &Instruction) -> bool {
    inst.op == Opcode::Call
        && inst.flags & IF_SIGNATURE.0 == 0
        && inst.ops[0].is(ValueKind::Symbol)
        && program.math_function(inst.ops[0].index) != MathFunction::None
}
pub fn inside_larger_object(
    program: &Program,
    function: SymbolId,
    parameter: u32,
    offset: i64,
    bytes: u64,
) -> bool {
    let Some(sym) = program.symbols.get(function as usize) else {
        return false;
    };
    if !super::lowir_program_h::is_function_kind(sym.kind) {
        return false;
    }
    let Some(func) = program.functions.get(sym.detail as usize) else {
        return false;
    };
    let signature = &program.signatures[func.signature as usize];
    if parameter >= signature.parameter_count || offset < 0 {
        return false;
    }
    let object = program.parameter_list(signature)[parameter as usize]
        .metadata
        .object_bytes;
    object > 4 && (offset as u64).wrapping_add(bytes) <= object
}
pub fn exclusive_result_bytes(program: &Program, function: SymbolId) -> u64 {
    let Some(sym) = program.symbols.get(function as usize) else {
        return 0;
    };
    if !super::lowir_program_h::is_function_kind(sym.kind) {
        return 0;
    }
    let Some(func) = program.functions.get(sym.detail as usize) else {
        return 0;
    };
    let signature = &program.signatures[func.signature as usize];
    if signature.parameter_count == 0 {
        return 0;
    }
    let first = &program.parameters[signature.first_parameter as usize];
    if first.metadata.alias == super::ir_symbol_model_h::PALM_EXCLUSIVE_RESULT {
        first.metadata.object_bytes
    } else {
        0
    }
}
pub fn exclusive_result_apart(
    extent: u64,
    result: Value,
    offset: i64,
    bytes: u64,
    other: Value,
    parameters: u32,
) -> bool {
    extent != 0
        && result.is(ValueKind::Temp)
        && result.index == 0
        && offset >= 0
        && offset as u64 <= extent
        && bytes <= extent.wrapping_sub(offset as u64)
        && (other.is(ValueKind::Slot)
            || other.is(ValueKind::Symbol)
            || (other.is(ValueKind::Temp) && other.index != 0 && other.index < parameters))
}
#[derive(Clone, Copy, Default)]
pub struct NoaliasParams {
    pub mask: u64,
    pub has_wide: bool,
}

impl NoaliasParams {
    #[inline(always)]
    pub fn any(self) -> bool {
        self.mask != 0 || self.has_wide
    }
}

pub fn noalias_param_mask(program: &Program, function: SymbolId) -> NoaliasParams {
    let sym = &program.symbols[function as usize];
    if sym.kind != super::lowir_program_h::SymbolKind::FunctionDefinition {
        return NoaliasParams::default();
    }
    let sig = &program.signatures[program.functions[sym.detail as usize].signature as usize];
    let params = program.parameter_list(sig);
    let mut out = NoaliasParams::default();
    for (idx, p) in params.iter().enumerate() {
        if p.metadata.alias == super::ir_symbol_model_h::PALM_NOALIAS {
            if idx < 64 {
                out.mask |= 1u64 << idx;
            } else {
                out.has_wide = true;
            }
        }
    }
    out
}

#[inline(always)]
pub fn noalias_parameter_apart_fast(
    program: &Program,
    function: SymbolId,
    body: &FunctionBody,
    noalias: NoaliasParams,
    written: Value,
    other: Value,
    both_written: bool,
) -> bool {
    if !noalias.any()
        || written == other
        || written.is(ValueKind::None)
        || other.is(ValueKind::None)
    {
        return false;
    }
    let w_derived = written.is(ValueKind::Temp) && written.index >= body.parameter_count;
    let o_derived = other.is(ValueKind::Temp) && other.index >= body.parameter_count;
    if !w_derived && !o_derived && !noalias.has_wide {
        let is_na = |v: Value| -> bool {
            v.is(ValueKind::Temp)
                && v.index < body.parameter_count
                && v.index < 64
                && (noalias.mask & (1u64 << v.index)) != 0
        };
        let w_na = is_na(written);
        let o_na = is_na(other);
        if !w_na && !o_na {
            return false;
        }
        let distinct = |cand: Value, param: Value| -> bool {
            cand.is(ValueKind::Slot)
                || (cand.is(ValueKind::Temp)
                    && cand.index < body.parameter_count
                    && cand.index != param.index)
        };
        if w_na && distinct(other, written) {
            return true;
        }
        if both_written && o_na && distinct(written, other) {
            return true;
        }
        return w_na && o_na;
    }
    noalias_parameter_apart(program, function, body, written, other, both_written)
}

pub fn noalias_parameter_apart(
    program: &Program,
    function: SymbolId,
    body: &FunctionBody,
    written: Value,
    other: Value,
    both_written: bool,
) -> bool {
    let sym = &program.symbols[function as usize];
    if sym.kind != super::lowir_program_h::SymbolKind::FunctionDefinition {
        return false;
    }
    let sig = &program.signatures[program.functions[sym.detail as usize].signature as usize];
    let params = program.parameter_list(sig);
    let origin = |mut v: Value| -> Value {
        for _ in 0..8 {
            if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
                break;
            }
            let def = body.temps[v.index as usize].def;
            if def == kNoId {
                break;
            }
            let inst = &body.instructions[def as usize];
            match inst.op {
                Opcode::Copy | Opcode::Addr | Opcode::Index => v = inst.ops[0],
                Opcode::Convert => {
                    let cop = super::lowir_types_h::ConvertOp(inst.sub);
                    if matches!(
                        cop,
                        super::lowir_types_h::ConvertOp::Trunc
                            | super::lowir_types_h::ConvertOp::ZExt
                    ) {
                        v = inst.ops[0];
                    } else {
                        break;
                    }
                }
                Opcode::Binary => {
                    let bop = BinaryOp(inst.sub);
                    if matches!(bop, BinaryOp::UShr | BinaryOp::Shr | BinaryOp::And)
                        && inst.ops[1].is(ValueKind::Integer)
                    {
                        v = inst.ops[0];
                    } else {
                        break;
                    }
                }
                _ => break,
            }
        }
        v
    };
    let ow = origin(written);
    let oo = origin(other);
    if ow == oo || ow.is(ValueKind::None) || oo.is(ValueKind::None) {
        return false;
    }
    let is_noalias_param = |v: Value| -> bool {
        v.is(ValueKind::Temp)
            && (v.index as usize) < params.len()
            && params[v.index as usize].metadata.alias == super::ir_symbol_model_h::PALM_NOALIAS
    };
    let distinct_from_param = |cand: Value, param: Value| -> bool {
        cand.is(ValueKind::Slot)
            || (cand.is(ValueKind::Temp)
                && cand.index < body.parameter_count
                && cand.index != param.index)
            || allocated(program, body, cand)
    };
    if is_noalias_param(ow) && distinct_from_param(oo, ow) {
        return true;
    }
    if both_written && is_noalias_param(oo) && distinct_from_param(ow, oo) {
        return true;
    }
    is_noalias_param(ow) && is_noalias_param(oo)
}
/// Whether `call` directly invokes `call.ops[0]` with its declared parameter
/// types, including when `record_nounwind_calls` attached a nounwind signature.
pub fn matching_direct_call(program: &Program, call: &Instruction) -> bool {
    if call.op != Opcode::Call || !call.ops[0].is(ValueKind::Symbol) {
        return false;
    }
    if call.flags & IF_SIGNATURE.0 == 0 {
        return true;
    }
    let Some(sym) = program.symbols.get(call.ops[0].index as usize) else {
        return false;
    };
    if !super::lowir_program_h::is_function_kind(sym.kind) {
        return false;
    }
    let Some(func) = program.functions.get(sym.detail as usize) else {
        return false;
    };
    let declared = &program.signatures[func.signature as usize];
    let Some(site) = program.signatures.get(call.immediate as usize) else {
        return false;
    };
    declared.boundary.arity == super::ir_symbol_model_h::CAM_FIXED
        && site.boundary.arity == super::ir_symbol_model_h::CAM_FIXED
        && declared.parameter_count == site.parameter_count
        && declared.result == site.result
        && program
            .parameter_list(declared)
            .iter()
            .zip(program.parameter_list(site))
            .all(|(a, b)| a.r#type == b.r#type)
}
pub fn unkept_argument(program: &Program, call: &Instruction, k: u32) -> bool {
    k < 64
        && k < call.extra_count
        && (call.ops[0].index as usize) < program.unkept_parameters.len()
        && ((program.unkept_parameters[call.ops[0].index as usize] >> k) & 1) != 0
        && matching_direct_call(program, call)
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AliasArg0Builtin {
    Copy,
    Set,
    Search,
}
pub fn alias_arg0_builtin(program: &Program, call: &Instruction) -> Option<AliasArg0Builtin> {
    if call.op != Opcode::Call
        || call.flags & IF_SIGNATURE.0 != 0
        || call.extra_count == 0
        || !call.ops[0].is(ValueKind::Symbol)
    {
        return None;
    }
    let sym = program.symbols.get(call.ops[0].index as usize)?;
    if sym.kind != super::lowir_program_h::SymbolKind::FunctionDeclaration {
        return None;
    }
    match program.spelling_bytes(sym.name) {
        b"memcpy" | b"memmove" | b"__cppgm_builtin_memcpy" | b"__cppgm_builtin_memmove" => {
            Some(AliasArg0Builtin::Copy)
        }
        b"memset" | b"__cppgm_builtin_memset" => Some(AliasArg0Builtin::Set),
        b"memchr" => Some(AliasArg0Builtin::Search),
        _ => None,
    }
}
pub fn builtin_unkept_mask(program: &Program, symbol: SymbolId) -> u64 {
    let Some(sym) = program.symbols.get(symbol as usize) else {
        return 0;
    };
    if sym.kind != super::lowir_program_h::SymbolKind::FunctionDeclaration {
        return 0;
    }
    if sym.metadata.facts.role == super::ir_symbol_model_h::SR_FREE_MEMORY {
        return 1u64 << 0;
    }
    match program.spelling_bytes(sym.name) {
        b"free" | b"strlen" | b"strnlen" => 1u64 << 0,
        b"memcmp" | b"bcmp" | b"strcmp" | b"strncmp" => (1u64 << 0) | (1u64 << 1),
        // Only the source operand (arg 1) is unkept without tracking the return value;
        // arg 0 is returned by memcpy/memmove and tracked via alias_arg0_builtin.
        b"memcpy" | b"memmove" | b"__cppgm_builtin_memcpy" | b"__cppgm_builtin_memmove" => {
            1u64 << 1
        }
        _ => 0,
    }
}
pub fn is_readonly_builtin(program: &Program, symbol: SymbolId) -> bool {
    let Some(sym) = program.symbols.get(symbol as usize) else {
        return false;
    };
    if sym.kind != super::lowir_program_h::SymbolKind::FunctionDeclaration {
        return false;
    }
    matches!(
        program.spelling_bytes(sym.name),
        b"memcmp" | b"bcmp" | b"strcmp" | b"strncmp" | b"strlen" | b"strnlen" | b"memchr"
    )
}
pub fn bounded_call_writes<'a>(
    program: &'a Program,
    call: &Instruction,
) -> Option<&'a FunctionWrites> {
    if call.op != Opcode::Call
        || call.flags & IF_SIGNATURE.0 != 0
        || !call.ops[0].is(ValueKind::Symbol)
        || call.ops[0].index as usize >= program.function_writes.len()
    {
        return None;
    }
    let writes = &program.function_writes[call.ops[0].index as usize];
    if writes.bytes != 0 && writes.parameter < call.extra_count {
        Some(writes)
    } else {
        None
    }
}
pub fn integer_twins(a: Type, b: Type) -> bool {
    a.is_integer()
        && b.is_integer()
        && a.kind() != b.kind()
        && a.kind() != TypeKind::I1
        && b.kind() != TypeKind::I1
        && super::lowir_types_h::integer_bits(a.kind())
            == super::lowir_types_h::integer_bits(b.kind())
}
pub fn float_twins(a: Type, b: Type) -> bool {
    let x = a.kind();
    let y = b.kind();
    (x == TypeKind::F32 && (y == TypeKind::I32 || y == TypeKind::U32))
        || (y == TypeKind::F32 && (x == TypeKind::I32 || x == TypeKind::U32))
        || (x == TypeKind::F64 && y == TypeKind::I64)
        || (y == TypeKind::F64 && x == TypeKind::I64)
}

#[cfg(test)]
mod successor_slot_tests {
    use super::*;
    use crate::lowir_builder_cpp::make_instruction;
    use crate::lowir_local_kinds_h::BlockKind;
    use crate::lowir_program_h::Block;

    #[test]
    fn switch_successor_slots_keep_the_default_and_each_label_in_order() {
        let mut term = make_instruction(Opcode::Switch, Type::scalar(TypeKind::I32));
        term.ops[1] = Value::block(11);
        term.extra_first = 1;
        term.extra_count = 4;
        let mut operands = [90, 91, 12, 92, 13, 93].map(Value::block);
        let mut seen = Vec::new();
        let result = for_each_successor_mut(&mut operands, &mut term, |slot| {
            seen.push(*slot);
            *slot += 100;
            Ok::<_, u8>(())
        });
        assert_eq!(result, Ok(()));
        assert_eq!(seen, [11, 12, 13]);
        assert_eq!(term.ops[1].index, 111);
        assert_eq!(
            operands.map(|value| value.index),
            [90, 91, 112, 92, 113, 93]
        );
    }

    #[test]
    fn invalid_suffix_is_never_demanded_after_successor_callback_error() {
        let mut term = make_instruction(Opcode::Switch, Type::scalar(TypeKind::I32));
        term.ops[1] = Value::block(11);
        term.extra_first = u32::MAX;
        term.extra_count = 8;
        let result = for_each_successor_mut(&mut [], &mut term, |slot| {
            assert_eq!(*slot, 11);
            Err(4)
        });
        assert_eq!(result, Err(4));

        term.op = Opcode::IndirectJump;
        term.extra_first = 0;
        let mut operands = [Value::block(20), Value::block(21)];
        let result = for_each_successor_mut(&mut operands, &mut term, |slot| {
            if *slot == 21 {
                return Err(3);
            }
            *slot = 25;
            Ok(())
        });
        assert_eq!(result, Err(3));
        assert_eq!(operands.map(|value| value.index), [25, 21]);
    }

    #[test]
    fn phi_renaming_reads_each_successor_after_the_previous_edit() {
        let mut body = FunctionBody::default();
        let mut term = make_instruction(Opcode::Switch, Type::scalar(TypeKind::I32));
        term.ops[1] = Value::block(1);
        term.extra_count = 2;
        body.instructions.push(term);
        body.blocks = (0..4)
            .map(|id| Block {
                name: 0,
                first: id,
                last: id,
                kind: BlockKind::Plain,
            })
            .collect();
        for offset in [1, 3, 5] {
            let mut phi = make_instruction(Opcode::Phi, Type::scalar(TypeKind::I32));
            phi.extra_first = offset;
            phi.extra_count = 2;
            body.instructions.push(phi);
        }
        // This test shares one live pool slot between the case target and the
        // first phi. Its rename must change the next destination we demand.
        body.operands = [91, 2, 92, 2, 93, 2, 94].map(Value::block).to_vec();
        rename_phi_successors(&mut body, 0, 2, 3);
        assert_eq!(
            body.operands
                .iter()
                .map(|value| value.index)
                .collect::<Vec<_>>(),
            [91, 3, 92, 2, 93, 3, 94],
        );
    }
}

#[cfg(test)]
mod append_copy_tests {
    use super::*;
    use crate::lowir_builder_cpp::make_instruction;
    use crate::lowir_program_h::ArgumentFacts;

    fn headers(facts: &[ArgumentFacts]) -> Vec<(InstId, u32, u8)> {
        facts
            .iter()
            .map(|f| (f.call, f.argument, f.classes))
            .collect()
    }

    #[test]
    fn append_copy_self_reads_its_current_fact_vector_after_growth() {
        let mut body = FunctionBody::default();
        let instruction = make_instruction(Opcode::Call, Type::scalar(TypeKind::I32));
        body.instructions = vec![instruction; 4];
        body.argument_facts = Vec::with_capacity(4);
        for (call, argument, classes) in [(0, 0, 4), (1, 0, 8), (1, 1, 16), (2, 0, 32)] {
            body.argument_facts.push(ArgumentFacts {
                call,
                argument,
                classes,
                kind: 0,
                count: 0,
            });
        }
        assert_eq!(
            append_copy(&mut body, ArgumentFactsSource::SameBody, 1, &instruction).unwrap(),
            4,
        );
        assert_eq!(
            headers(&body.argument_facts),
            [
                (0, 0, 4),
                (1, 0, 8),
                (1, 1, 16),
                (2, 0, 32),
                (4, 0, 8),
                (4, 1, 16)
            ],
        );
    }

    #[test]
    fn append_copy_does_not_demand_other_facts_for_a_non_call() {
        let mut body = FunctionBody::default();
        let mut instruction = make_instruction(Opcode::Copy, Type::scalar(TypeKind::I32));
        let from = [ArgumentFacts {
            call: 1,
            argument: 2,
            classes: 4,
            kind: 0,
            count: 0,
        }];
        assert_eq!(
            append_copy(
                &mut body,
                ArgumentFactsSource::Other(&from),
                1,
                &instruction
            )
            .unwrap(),
            0,
        );
        assert!(body.argument_facts.is_empty());
        instruction.op = Opcode::VaArg;
        assert_eq!(
            append_copy(
                &mut body,
                ArgumentFactsSource::Other(&from),
                1,
                &instruction
            )
            .unwrap(),
            1,
        );
        assert_eq!(headers(&body.argument_facts), [(1, 2, 4)]);
    }
}
