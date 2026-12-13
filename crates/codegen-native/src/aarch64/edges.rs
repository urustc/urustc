//! Translation of dev/src/aarch64/edges.cpp.

use super::aarch64_abi_h::memory_value;
use super::aarch64_error_h::AArch64Error;
use super::aarch64_mir_h::{Fixup, Op};
use super::aarch64_selector_h::{DeferredEdge, EdgeQueries, Selector};
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{BlockId, Instruction, TempId, Value, kNoId};
use super::lowir_types_h::{Opcode, TypeKind, ValueKind, storage_bytes};
use super::machine_parallel_register_moves_h::{
    ScalarTransfer, kTransferLiteral, kTransferSaved, parallel_scalar_transfers,
};
use crate::compat::{
    BadAlloc, algorithm::lower_bound, byte_string::ByteString, sort::sort, vector,
};

const simd_base: u32 = 32;
const frame_location: u32 = 64;
const limit: usize = 32;

fn simd(loc: u32) -> bool {
    (simd_base..frame_location).contains(&loc)
}

struct EdgeMoves {
    moves: [ScalarTransfer; limit],
    sources: [Value; limit],
    results: [TempId; limit],
    count: usize,
}

impl Default for EdgeMoves {
    fn default() -> Self {
        // Only the initialized prefix is observed in the source.
        Self {
            moves: [ScalarTransfer {
                destination: 0,
                source: 0,
            }; limit],
            sources: [Value::none(); limit],
            results: [0; limit],
            count: 0,
        }
    }
}

impl EdgeQueries<'_> {
    fn edge_moves(
        &mut self,
        from: BlockId,
        to: BlockId,
        edge: &mut EdgeMoves,
    ) -> Result<bool, BadAlloc> {
        let location = |t: TempId| {
            let t = t as usize;
            if self.vectors_[t] != kNoId {
                simd_base + self.vectors_[t]
            } else if self.registers_[t] != kNoId {
                self.registers_[t]
            } else if self.homes_[t] != kNoId {
                frame_location.wrapping_add(self.homes_[t])
            } else {
                kNoId
            }
        };
        let vector_home_known = |t: TempId| {
            let t = t as usize;
            self.homes_[t] != kNoId
                && (self.call_result_slots_.is_empty() || self.call_result_slots_[t] == kNoId)
        };
        let mut i = self.body_.blocks[to as usize].first;
        while i != kNoId && self.body_.instructions[i as usize].op == Opcode::Phi {
            let phi = &self.body_.instructions[i as usize];
            let source = self.phis_.incoming(self.body_, i, from)?;
            if !self.same_home(phi.result, source) {
                if edge.count == limit
                    || !(source.is(ValueKind::Temp)
                        || source.is(ValueKind::Integer)
                        || source.is(ValueKind::Float))
                {
                    return Ok(false);
                }
                let dst = location(phi.result);
                let literal = !source.is(ValueKind::Temp) || self.rematerialized(source.index);
                let src = if literal {
                    kTransferLiteral
                } else {
                    location(source.index)
                };
                if dst == kNoId || (!literal && src == kNoId) {
                    return Ok(false);
                }
                if memory_value(phi.r#type)
                    && (phi.r#type.kind() != TypeKind::V128
                        || (!simd(dst) && !vector_home_known(phi.result))
                        || (src != kTransferLiteral
                            && !simd(src)
                            && !vector_home_known(source.index)))
                {
                    return Ok(false);
                }
                for i in 0..edge.count {
                    if edge.moves[i].destination == dst {
                        return Ok(false);
                    }
                }
                edge.sources[edge.count] = source;
                edge.results[edge.count] = phi.result;
                edge.moves[edge.count] = ScalarTransfer {
                    destination: dst,
                    source: src,
                };
                edge.count += 1;
            }
            i = phi.next;
        }
        Ok(true)
    }

    pub(super) fn same_home(&self, dest: TempId, source: Value) -> bool {
        if !source.is(ValueKind::Temp) {
            return false;
        }
        let dest = dest as usize;
        let source = source.index as usize;
        if self.registers_[dest] != kNoId {
            self.registers_[source] == self.registers_[dest]
        } else if self.vectors_[dest] != kNoId {
            self.vectors_[source] == self.vectors_[dest]
        } else {
            self.homes_[dest] != kNoId && self.homes_[dest] == self.homes_[source]
        }
    }

    pub(super) fn empty_edge(&mut self, block: BlockId, to: BlockId) -> Result<bool, BadAlloc> {
        let first = self.body_.blocks[to as usize].first;
        if let Some(exceptions) = self.exceptions
            && exceptions.entry_selectors[to as usize] != 0
        {
            return Ok(false);
        }
        if (!self.entry_moves_.is_empty() && self.entry_moves_[to as usize] != kNoId)
            || (!self.exit_moves_.is_empty() && self.exit_moves_[block as usize] != 0)
        {
            return Ok(true);
        }
        let mut i = first;
        while i != kNoId {
            let phi = &self.body_.instructions[i as usize];
            if phi.op != Opcode::Phi {
                break;
            }
            let source = self.phis_.incoming(self.body_, i, block)?;
            if self.level_ == 0 || !self.same_home(phi.result, source) {
                return Ok(false);
            }
            i = phi.next;
        }
        Ok(true)
    }

    pub(super) fn shared_move(&mut self, from: BlockId, to: BlockId) -> Result<bool, BadAlloc> {
        let first = self.body_.blocks[to as usize].first;
        if first == kNoId
            || self.body_.instructions[first as usize].op != Opcode::Phi
            || self.empty_edge(from, to)?
        {
            return Ok(false);
        }
        let mut mine = EdgeMoves::default();
        if !self.edge_moves(from, to, &mut mine)?
            || mine.count != 1
            || mine.moves[0].destination >= simd_base
            || mine.moves[0].source >= simd_base
            || !self.body_.temps[mine.results[0] as usize]
                .r#type
                .is_integer()
        {
            return Ok(false);
        }
        let phi = &self.body_.instructions[first as usize];
        for k in (0..phi.extra_count).step_by(2) {
            let other = self.body_.operands[(phi.extra_first + k) as usize].index;
            let mut theirs = EdgeMoves::default();
            if other != from
                && self.edge_moves(other, to, &mut theirs)?
                && theirs.count == 1
                && theirs.moves[0].destination == mine.moves[0].destination
                && theirs.moves[0].source == mine.moves[0].source
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl Selector<'_> {
    pub(super) fn edge_queries(&mut self) -> EdgeQueries<'_> {
        EdgeQueries {
            body_: self.body_,
            exceptions: self.out_.exceptions.get(),
            level_: self.level_,
            homes_: &self.homes_,
            registers_: &self.registers_,
            vectors_: &self.vectors_,
            call_result_slots_: &self.call_result_slots_,
            phis_: &mut self.phis_,
            entry_regs_: &self.entry_regs_,
            entry_moves_: &self.entry_moves_,
            exit_moves_: &self.exit_moves_,
            remat_slots_: &self.remat_slots_,
        }
    }

    fn parallel_edge(&mut self, from: BlockId, to: BlockId) -> Result<bool, Error> {
        let mut edge = EdgeMoves::default();
        if !self.edge_queries().edge_moves(from, to, &mut edge)? {
            return Ok(false);
        }
        let moves = &mut edge.moves[..edge.count];
        let sources = &edge.sources;
        let results = &edge.results;
        let mut destinations = [0; limit];
        for i in 0..edge.count {
            destinations[i] = moves[i].destination;
        }
        let read = |s: &mut Self, reg, loc, bytes| -> Result<(), Error> {
            if loc >= frame_location {
                s.access(false, reg, s.frame_base(), loc - frame_location, bytes)?;
            } else if bytes == 4 {
                s.out_.emit(Op::OrrW, reg, 31, loc, 0)?;
            } else {
                s.r#move(reg, loc)?;
            }
            Ok(())
        };
        let zero_literal = |s: &Self, v: Value| {
            (v.is(ValueKind::Integer) || v.is(ValueKind::Float))
                && s.body_.literals[v.index as usize].low == 0
                && s.body_.literals[v.index as usize].high == 0
        };
        parallel_scalar_transfers::<limit, _, _>(
            moves,
            &mut (self, 0),
            |(s, scratch), i| {
                let dst = destinations[i];
                let vector = simd(dst);
                *scratch = if vector { simd_base + 17 } else { 15 };
                if vector {
                    s.vector_move(17, dst - simd_base)?;
                } else if s.body_.temps[results[i] as usize].r#type.kind() == TypeKind::V128 {
                    s.vector_home(false, 17, results[i])?;
                    *scratch = simd_base + 17;
                } else {
                    read(s, 15, dst, 8)?;
                }
                Ok(())
            },
            |(s, scratch), i, mut src| {
                let dst = destinations[i];
                let r#type = s.body_.temps[results[i] as usize].r#type;
                if src == kTransferSaved {
                    src = *scratch;
                }
                if r#type.kind() == TypeKind::V128 {
                    let target = if simd(dst) { dst - simd_base } else { 16 };
                    let source = if simd(src) {
                        src - simd_base
                    } else {
                        s.vector_value(sources[i], target)?
                    };
                    s.save_vector(source, results[i])?;
                    return Ok(());
                }
                if simd(dst) {
                    let target = dst - simd_base;
                    if src == kTransferLiteral {
                        let source = if r#type.is_vector() {
                            s.vector_value(sources[i], target)?
                        } else {
                            s.fp_operand(sources[i], r#type, target)?
                        };
                        s.vector_move(target, source)?;
                    } else if simd(src) {
                        s.vector_move(target, src - simd_base)?;
                    } else if src < simd_base {
                        s.fp_move(true, target, src, r#type)?;
                    } else {
                        s.fp_home(false, target, sources[i].index)?;
                    }
                    return Ok(());
                }
                let reg = if dst < simd_base { dst } else { 9 };
                if src == kTransferLiteral && dst >= frame_location && zero_literal(s, sources[i]) {
                    s.access(true, 31, s.frame_base(), dst - frame_location, 8)?;
                    return Ok(());
                }
                if src == kTransferLiteral {
                    s.value(reg, sources[i], r#type)?;
                } else if simd(src) {
                    if dst >= frame_location {
                        s.fp_home(true, src - simd_base, results[i])?;
                        return Ok(());
                    }
                    s.fp_move(false, src - simd_base, reg, r#type)?;
                } else if dst >= frame_location && src < simd_base && src != 15 {
                    s.access(true, src, s.frame_base(), dst - frame_location, 8)?;
                    return Ok(());
                } else {
                    read(
                        s,
                        reg,
                        src,
                        if r#type.kind() == TypeKind::F32 { 4 } else { 8 },
                    )?;
                }
                if dst >= frame_location {
                    s.access(true, reg, s.frame_base(), dst - frame_location, 8)?;
                }
                Ok(())
            },
        )
    }

    fn copy_edge(&mut self, from: BlockId, to: BlockId) -> Result<(), Error> {
        if self.level_ != 0 && self.parallel_edge(from, to)? {
            return Ok(());
        }
        // Snapshot all source values before committing any destination.
        let mut offset = self.phi_area_;
        let first = self.body_.blocks[to as usize].first;
        if self.level_ != 0 {
            let blocks = &self.frame_phi_blocks_;
            let at = lower_bound(blocks, &to, &|a, b| a < b);
            if at == blocks.len() || to < blocks[at] {
                return Err(AArch64Error::new(&ByteString::from_bytes(
                    b"AArch64 phi transfer needs a snapshot area the frame did not reserve",
                )?)?
                .into());
            }
        }
        let mut i = first;
        while i != kNoId && self.body_.instructions[i as usize].op == Opcode::Phi {
            let phi = &self.body_.instructions[i as usize];
            let r#type = phi.r#type;
            let source = self.phis_.incoming(self.body_, i, from)?;
            if memory_value(r#type) {
                self.frame_address(10, offset)?;
                self.copy_value(10, source, r#type)?;
            } else {
                let reg = self.zero_or_register(source, r#type, 10)?;
                self.access(true, reg, self.frame_base(), offset, 8)?;
            }
            offset = offset.wrapping_add((storage_bytes(r#type).wrapping_add(7) & !7) as u32);
            i = phi.next;
        }
        offset = self.phi_area_;
        i = first;
        while i != kNoId && self.body_.instructions[i as usize].op == Opcode::Phi {
            let phi = &self.body_.instructions[i as usize];
            if memory_value(phi.r#type) {
                self.frame_address(11, offset)?;
                if phi.r#type.kind() == TypeKind::V128 {
                    self.out_.emit(Op::LdrQ, 16, 11, 0, 0)?;
                    self.save_vector(16, phi.result)?;
                } else {
                    self.home_address(10, phi.result)?;
                    self.copy_bytes(10, 11, storage_bytes(phi.r#type))?;
                }
            } else {
                let dest = self.registers_[phi.result as usize];
                let dest = if dest == kNoId { 10 } else { dest };
                self.access(false, dest, self.frame_base(), offset, 8)?;
                let source = self.phis_.incoming(self.body_, i, from)?;
                self.save(
                    dest,
                    phi.result,
                    source.is(ValueKind::Temp) || source.is(ValueKind::Integer),
                )?;
            }
            offset = offset.wrapping_add((storage_bytes(phi.r#type).wrapping_add(7) & !7) as u32);
            i = phi.next;
        }
        Ok(())
    }

    fn needs_snapshot(&mut self, from: BlockId, to: BlockId) -> Result<bool, BadAlloc> {
        let mut written = [0u32; 2];
        let mut offsets = [0; 16];
        let mut count = 0;
        let mut i = self.body_.blocks[to as usize].first;
        while i != kNoId && self.body_.instructions[i as usize].op == Opcode::Phi {
            let phi = &self.body_.instructions[i as usize];
            let source = self.phis_.incoming(self.body_, i, from)?;
            i = phi.next;
            if self.edge_queries().same_home(phi.result, source) {
                continue;
            }
            if (memory_value(phi.r#type) && phi.r#type.kind() != TypeKind::V128)
                || !(source.is(ValueKind::Temp)
                    || source.is(ValueKind::Integer)
                    || source.is(ValueKind::Float))
            {
                return Ok(true);
            }
            if source.is(ValueKind::Temp) {
                let source = source.index as usize;
                let simd = self.vectors_[source] != kNoId;
                let reg = if simd {
                    self.vectors_[source]
                } else {
                    self.registers_[source]
                };
                if if reg != kNoId {
                    written[usize::from(simd)] & (1u32 << reg) != 0
                } else {
                    offsets[..count].contains(&self.homes_[source])
                } {
                    return Ok(true);
                }
            }
            let result = phi.result as usize;
            let simd = self.vectors_[result] != kNoId;
            let reg = if simd {
                self.vectors_[result]
            } else {
                self.registers_[result]
            };
            if reg != kNoId {
                written[usize::from(simd)] |= 1u32 << reg;
            } else if count < 16 {
                offsets[count] = self.homes_[result];
                count += 1;
            } else {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(super) fn plan_phis(&mut self) -> Result<u64, BadAlloc> {
        let mut maximum = 0;
        for &block in &self.body_.layout {
            let entry = self.body_.blocks[block as usize].first;
            if entry == kNoId || self.body_.instructions[entry as usize].op != Opcode::Phi {
                continue;
            }
            let first = &self.body_.instructions[entry as usize];
            if self.shared_entry_moves(block)? {
                continue;
            }
            let mut snapshot = self.level_ == 0;
            if self.level_ != 0 {
                for k in (0..first.extra_count).step_by(2) {
                    let from = self.body_.operands[(first.extra_first + k) as usize].index;
                    if self.needs_snapshot(from, block)? {
                        vector::push(&mut self.snapshot_edges_, (block, from))?;
                        let mut moves = EdgeMoves::default();
                        snapshot |= !self.edge_queries().edge_moves(from, block, &mut moves)?;
                    }
                }
            }
            if !snapshot {
                continue;
            }
            vector::push(&mut self.frame_phi_blocks_, block)?;
            let mut bytes = 0u64;
            let mut i = entry;
            while i != kNoId && self.body_.instructions[i as usize].op == Opcode::Phi {
                let phi = &self.body_.instructions[i as usize];
                bytes = bytes.wrapping_add(storage_bytes(phi.r#type).wrapping_add(7) & !7);
                i = phi.next;
            }
            maximum = maximum.max(bytes);
        }
        if self.level_ != 0 {
            for &block in &self.body_.layout {
                if self.shared_exit_moves(block)? {
                    if self.exit_moves_.is_empty() {
                        vector::assign(&mut self.exit_moves_, self.body_.blocks.len(), 0)?;
                    }
                    self.exit_moves_[block as usize] = 1;
                }
            }
        }
        sort(&mut self.snapshot_edges_, |a, b| a < b);
        sort(&mut self.frame_phi_blocks_, |a, b| a < b);
        Ok(maximum)
    }

    fn shared_exit_moves(&mut self, block: BlockId) -> Result<bool, BadAlloc> {
        let term = &self.body_.instructions[self.body_.blocks[block as usize].last as usize];
        if term.op != Opcode::Branch || term.ops[1].index == term.ops[2].index {
            return Ok(false);
        }
        let targets = [term.ops[1].index, term.ops[2].index];
        for to in targets {
            let to = to as usize;
            let first = self.body_.blocks[to].first;
            if first == kNoId
                || self.body_.instructions[first as usize].op != Opcode::Phi
                || (!self.entry_moves_.is_empty() && self.entry_moves_[to] != kNoId)
                || self
                    .out_
                    .exceptions
                    .get()
                    .is_some_and(|plan| plan.entry_selectors[to] != 0)
            {
                return Ok(false);
            }
        }
        let mut yes = EdgeMoves::default();
        let mut no = EdgeMoves::default();
        if !self
            .edge_queries()
            .edge_moves(block, targets[0], &mut yes)?
            || !self.edge_queries().edge_moves(block, targets[1], &mut no)?
            || yes.count == 0
            || yes.count != no.count
        {
            return Ok(false);
        }
        let literal = |edge: &EdgeMoves, i: usize| {
            edge.moves[i].source == kTransferLiteral
                && edge.sources[i].is(ValueKind::Integer)
                && edge.moves[i].destination < simd_base
        };
        const { assert!(limit <= 32) };
        let mut paired = 0;
        for i in 0..yes.count {
            let transfer = &yes.moves[i];
            let kind = self.body_.temps[yes.results[i] as usize].r#type.kind();
            let constant = literal(&yes, i);
            if transfer.destination >= frame_location
                || (!constant && transfer.source >= frame_location)
                || memory_value(self.body_.temps[yes.results[i] as usize].r#type)
            {
                return Ok(false);
            }
            let same_literal = |k| {
                // The original reads the payload only after the literal test.
                if !literal(&no, k) {
                    return false;
                }
                let mine = &self.body_.literals[yes.sources[i].index as usize];
                let theirs = &self.body_.literals[no.sources[k].index as usize];
                mine.low == theirs.low && mine.high == theirs.high
            };
            let mut same = false;
            let mut k = 0;
            while k < no.count && !same {
                if paired & (1u32 << k) == 0
                    && no.moves[k].destination == transfer.destination
                    && no.moves[k].source == transfer.source
                    && self.body_.temps[no.results[k] as usize].r#type.kind() == kind
                    && (!constant || same_literal(k))
                {
                    paired |= 1u32 << k;
                    same = true;
                }
                k += 1;
            }
            if !same {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn exit_moves(
        &mut self,
        block: BlockId,
        to: BlockId,
        test: Op,
        operand: u32,
    ) -> Result<bool, Error> {
        if self.exit_moves_.is_empty() || self.exit_moves_[block as usize] == 0 {
            return Ok(false);
        }
        let mut moves = EdgeMoves::default();
        let mut clear = self.edge_queries().edge_moves(block, to, &mut moves)?;
        if test != Op::BCond
            && clear
            && let Some(last) = self.out_.code.last()
        {
            clear = !((last.op == Op::AndImmW || last.op == Op::AndImm) && last.rd == operand);
            let mut i = 0;
            while clear && i < moves.count {
                clear = moves.moves[i].destination != operand;
                i += 1;
            }
        }
        self.exit_moves_[block as usize] = u8::from(clear);
        if clear {
            self.parallel_edge(block, to)?;
        }
        self.exit_done_ = if clear { block } else { kNoId };
        Ok(clear)
    }

    fn shared_entry_moves(&mut self, block: BlockId) -> Result<bool, BadAlloc> {
        let first = &self.body_.instructions[self.body_.blocks[block as usize].first as usize];
        if self.level_ == 0
            || first.extra_count < 4
            || self.out_.exceptions.get().is_some_and(|plan| {
                plan.entry_selectors[block as usize] != 0
                    || plan.analysis.eh_landing_index_[plan.layout_of[block as usize] as usize]
                        != kNoId
            })
        {
            return Ok(false);
        }
        let location = |s: &Self, t: TempId| {
            let t = t as usize;
            if s.vectors_[t] != kNoId {
                32 + s.vectors_[t]
            } else {
                s.registers_[t]
            }
        };
        let from = self.body_.operands[first.extra_first as usize].index;
        let mut sources = 0;
        let mut moves = 0;
        let mut i = self.body_.blocks[block as usize].first;
        while i != kNoId && self.body_.instructions[i as usize].op == Opcode::Phi {
            let phi = &self.body_.instructions[i as usize];
            let source = self.phis_.incoming(self.body_, i, from)?;
            let none = self.edge_queries().same_home(phi.result, source);
            let movable = source.is(ValueKind::Temp)
                && !self.rematerialized(source.index)
                && !memory_value(phi.r#type)
                && location(self, source.index) != kNoId
                && location(self, phi.result) != kNoId;
            if !none {
                if !movable {
                    return Ok(false);
                }
                moves += 1;
                if moves == 32 {
                    return Ok(false);
                }
            }
            for k in (2..first.extra_count).step_by(2) {
                let other = self.phis_.incoming(
                    self.body_,
                    i,
                    self.body_.operands[(first.extra_first + k) as usize].index,
                )?;
                if if none {
                    !self.edge_queries().same_home(phi.result, other)
                } else {
                    !other.is(ValueKind::Temp)
                        || self.rematerialized(other.index)
                        || location(self, other.index) != location(self, source.index)
                } {
                    return Ok(false);
                }
            }
            if !none && self.registers_[source.index as usize] != kNoId {
                sources |= 1u32 << self.registers_[source.index as usize];
            }
            i = phi.next;
        }
        if moves == 0 {
            return Ok(false);
        }
        if self.entry_moves_.is_empty() {
            vector::assign(&mut self.entry_moves_, self.body_.blocks.len(), kNoId)?;
        }
        self.entry_moves_[block as usize] = from;
        if !self.entry_regs_.is_empty() {
            self.entry_regs_[block as usize] |= sources;
        }
        Ok(true)
    }

    pub(super) fn entry_moves(&mut self, block: BlockId) -> Result<(), Error> {
        if !self.entry_moves_.is_empty() && self.entry_moves_[block as usize] != kNoId {
            self.parallel_edge(self.entry_moves_[block as usize], block)?;
        }
        Ok(())
    }

    pub(super) fn plan_forwarding(&mut self, layout: &[BlockId]) -> Result<(), BadAlloc> {
        if self.level_ == 0 || !self.body_.code_labels.is_empty() {
            return Ok(());
        }
        for &block in layout.iter().skip(1) {
            let last = self.body_.blocks[block as usize].last;
            if last == kNoId || self.body_.instructions[last as usize].op != Opcode::Jump {
                continue;
            }
            let to = self.body_.instructions[last as usize].ops[0].index;
            if to == block
                || (!self.entry_moves_.is_empty() && self.entry_moves_[block as usize] != kNoId)
            {
                continue;
            }
            if self.held_constants_.iter().any(|held| held.block == block) {
                continue;
            }
            if let Some(plan) = self.out_.exceptions.get() {
                let b = plan.layout_of[block as usize] as usize;
                if plan.entry_selectors[block as usize] != 0
                    || plan.analysis.eh_landing_index_[b] != kNoId
                    || !plan.analysis.blocks_[b].reachable
                {
                    continue;
                }
            }
            let first = self.body_.blocks[block as usize].first;
            let mut empty = self.edge_queries().empty_edge(block, to)?;
            let mut i = first;
            while empty && i != last {
                empty = self.body_.instructions[i as usize].op == Opcode::Phi;
                i = self.body_.instructions[i as usize].next;
            }
            let phi = &self.body_.instructions[first as usize];
            let mut p = 0;
            while empty && phi.op == Opcode::Phi && p < phi.extra_count {
                let from = self.body_.operands[(phi.extra_first + p) as usize].index;
                empty = self.edge_queries().empty_edge(from, block)?;
                p += 2;
            }
            if !empty {
                continue;
            }
            if self.forwarded_.is_empty() {
                vector::assign(&mut self.forwarded_, self.body_.blocks.len(), kNoId)?;
            }
            let mut end = to;
            while self.forwarded(end) && end != block {
                end = self.forwarded_[end as usize];
            }
            if end != block {
                self.forwarded_[block as usize] = to;
            }
        }
        Ok(())
    }

    pub(super) fn next_emitted(&self, layout: &[BlockId], mut index: usize) -> BlockId {
        index += 1;
        while index < layout.len() {
            if !self.forwarded(layout[index]) {
                return layout[index];
            }
            index += 1;
        }
        kNoId
    }

    pub(super) fn bind_forwarded(&mut self) {
        for block in 0..self.forwarded_.len() {
            if self.forwarded_[block] != kNoId {
                let mut to = self.forwarded_[block];
                while self.forwarded(to) {
                    to = self.forwarded_[to as usize];
                }
                self.out_.labels[block] = self.out_.labels[to as usize];
            }
        }
    }

    fn register_edge(&mut self, from: BlockId, to: BlockId) -> Result<(), Error> {
        let mut i = self.body_.blocks[to as usize].first;
        while i != kNoId && self.body_.instructions[i as usize].op == Opcode::Phi {
            let phi = &self.body_.instructions[i as usize];
            let source = self.phis_.incoming(self.body_, i, from)?;
            i = phi.next;
            if self.edge_queries().same_home(phi.result, source) {
                continue;
            }
            let result = phi.result as usize;
            if phi.r#type.kind() == TypeKind::V128 {
                let reg = self.vector_value(source, 16)?;
                self.save_vector(reg, phi.result)?;
            } else if self.vectors_[result] != kNoId {
                let operand = self.fp_operand(source, phi.r#type, self.vectors_[result])?;
                self.vector_move(self.vectors_[result], operand)?;
            } else if self.registers_[result] != kNoId {
                self.value(self.registers_[result], source, phi.r#type)?;
            } else {
                let reg = self.zero_or_register(source, phi.r#type, 9)?;
                self.access(true, reg, self.frame_base(), self.homes_[result], 8)?;
            }
        }
        Ok(())
    }

    fn backedge_moves(
        &mut self,
        from: BlockId,
        to: BlockId,
        other: BlockId,
        condition: u32,
    ) -> Result<bool, BadAlloc> {
        if self.entry_regs_.is_empty()
            || self.out_.labels[to as usize] == kNoId
            || self.exit_done_ == from
            || !self.edge_queries().empty_edge(from, other)?
            || condition == 15
            || self
                .out_
                .exceptions
                .get()
                .is_some_and(|plan| plan.entry_selectors[to as usize] != 0)
            || (!self.entry_moves_.is_empty() && self.entry_moves_[to as usize] != kNoId)
        {
            return Ok(false);
        }
        let mut moves = [ScalarTransfer {
            destination: 0,
            source: 0,
        }; 2];
        let mut destinations = [0; 2];
        let mut count = 0;
        let mut i = self.body_.blocks[to as usize].first;
        while i != kNoId && self.body_.instructions[i as usize].op == Opcode::Phi {
            let phi = &self.body_.instructions[i as usize];
            let incoming = self.phis_.incoming(self.body_, i, from)?;
            i = phi.next;
            if self.edge_queries().same_home(phi.result, incoming) {
                continue;
            }
            if count == 2 || !incoming.is(ValueKind::Temp) {
                return Ok(false);
            }
            let dst = self.registers_[phi.result as usize];
            let src = self.registers_[incoming.index as usize];
            if dst == kNoId
                || src == kNoId
                || dst == condition
                || self.entry_regs_[other as usize] & (1u32 << dst) != 0
            {
                return Ok(false);
            }
            moves[count] = ScalarTransfer {
                destination: dst,
                source: src,
            };
            destinations[count] = dst;
            count += 1;
        }
        if count == 0 {
            return Ok(false);
        }
        parallel_scalar_transfers::<8, _, _>(
            &mut moves[..count],
            self,
            |s, i| s.r#move(15, destinations[i]),
            |s, i, src| {
                s.r#move(
                    destinations[i],
                    if src == kTransferSaved { 15 } else { src },
                )
            },
        )
    }

    pub(super) fn conditional_edges(
        &mut self,
        block: BlockId,
        branch: &Instruction,
        test: Op,
        operand: u32,
    ) -> Result<(), Error> {
        let (yes, no) = (branch.ops[1].index, branch.ops[2].index);
        let inverse = match test {
            Op::Cbz => Op::Cbnz,
            Op::Cbnz => Op::Cbz,
            Op::CbzW => Op::CbnzW,
            Op::CbnzW => Op::CbzW,
            _ => Op::BCond,
        };
        let inverse_operand = if test == Op::BCond {
            operand ^ 1
        } else {
            operand
        };
        self.exit_moves(block, yes, test, operand)?;
        if self.level_ != 0 && (no == self.fallthrough_ || yes == self.fallthrough_) {
            let taken = no == self.fallthrough_;
            let target = if taken { yes } else { no };
            if self.backedge_moves(
                block,
                target,
                self.fallthrough_,
                if test == Op::BCond { kNoId } else { operand },
            )? {
                self.out_.reference(
                    if taken { inverse } else { test },
                    Fixup::Block,
                    target,
                    if taken { inverse_operand } else { operand },
                    0,
                )?;
                return Ok(());
            }
        } else if self.level_ >= 2 && !self.block_weights_.is_empty() {
            let taken = self.block_weights_[yes as usize] > self.block_weights_[no as usize];
            let (hot, cold) = if taken { (yes, no) } else { (no, yes) };
            if self.out_.labels[hot as usize] != kNoId
                && self.block_weights_[hot as usize] / 2 > self.block_weights_[cold as usize]
                && (self.edge_queries().empty_edge(block, hot)?
                    || self.backedge_moves(
                        block,
                        hot,
                        cold,
                        if test == Op::BCond { kNoId } else { operand },
                    )?)
            {
                self.out_.reference(
                    if taken { inverse } else { test },
                    Fixup::Block,
                    hot,
                    if taken { inverse_operand } else { operand },
                    0,
                )?;
                self.edge(block, cold, true)?;
                return Ok(());
            }
        }
        if no == self.fallthrough_ && self.edge_queries().empty_edge(block, yes)? {
            self.out_
                .reference(inverse, Fixup::Block, yes, inverse_operand, 0)?;
            self.edge(block, no, true)?;
            return Ok(());
        }
        let both_behind =
            self.out_.labels[yes as usize] != kNoId && self.out_.labels[no as usize] != kNoId;
        if self.level_ != 0
            && self.branch_estimates_.is_empty()
            && yes != self.fallthrough_
            && no != self.fallthrough_
            && (if self.block_weights_.is_empty() {
                both_behind && self.out_.labels[yes as usize] > self.out_.labels[no as usize]
            } else {
                self.block_weights_[yes as usize] > self.block_weights_[no as usize]
            })
            && self.edge_queries().empty_edge(block, yes)?
            && self.edge_queries().empty_edge(block, no)?
        {
            self.out_
                .reference(inverse, Fixup::Block, yes, inverse_operand, 0)?;
            self.edge(block, no, true)?;
            return Ok(());
        }
        if no == self.fallthrough_ && self.defer_edge(block, yes, no, inverse, inverse_operand)? {
            return Ok(());
        }
        if self.level_ != 0 && self.edge_queries().empty_edge(block, no)? {
            self.out_.reference(test, Fixup::Block, no, operand, 0)?;
            self.edge(block, yes, true)?;
            return Ok(());
        }
        if self.level_ != 0
            && yes != self.fallthrough_
            && self.edge_queries().empty_edge(block, yes)?
        {
            self.out_
                .reference(inverse, Fixup::Block, yes, inverse_operand, 0)?;
            self.edge(block, no, true)?;
            return Ok(());
        }
        if self.defer_edge(
            block,
            yes,
            no,
            if yes == self.fallthrough_ {
                test
            } else {
                inverse
            },
            if yes == self.fallthrough_ {
                operand
            } else {
                inverse_operand
            },
        )? {
            return Ok(());
        }
        let other = self.out_.labels.len() as u32;
        vector::push(&mut self.out_.labels, kNoId)?;
        let yes_next = yes == self.fallthrough_;
        self.out_.reference(
            if yes_next { inverse } else { test },
            Fixup::Block,
            other,
            if yes_next { inverse_operand } else { operand },
            0,
        )?;
        self.edge(block, if yes_next { no } else { yes }, false)?;
        self.out_.bind(other);
        self.edge(block, if yes_next { yes } else { no }, true)
    }

    fn defer_edge(
        &mut self,
        block: BlockId,
        yes: BlockId,
        no: BlockId,
        test: Op,
        operand: u32,
    ) -> Result<bool, Error> {
        if self.level_ < 2
            || !self.out_.exceptions.is_null()
            || self.branch_estimates_.is_empty()
            || (yes != self.fallthrough_ && no != self.fallthrough_)
        {
            return Ok(false);
        }
        let estimate = &self.branch_estimates_[block as usize];
        let (away, next_edge, moved) = if yes == self.fallthrough_ {
            (no, estimate.to_yes, estimate.to_no)
        } else {
            (yes, estimate.to_no, estimate.to_yes)
        };
        if estimate.yes != yes
            || estimate.no != no
            || !(next_edge > moved
                || (next_edge == moved && self.edge_queries().shared_move(block, away)?))
        {
            return Ok(false);
        }
        let label = self.out_.labels.len() as u32;
        vector::push(&mut self.out_.labels, kNoId)?;
        self.out_.reference(test, Fixup::Block, label, operand, 0)?;
        vector::push(
            &mut self.deferred_edges_,
            DeferredEdge {
                from: block,
                to: away,
                label,
            },
        )?;
        self.edge(block, self.fallthrough_, true)?;
        Ok(true)
    }

    pub(super) fn flush_deferred_edges(&mut self) -> Result<(), Error> {
        let end = self.out_.code.len() as u32;
        let mut ending = Vec::new();
        if self.out_.last_bound == end {
            for label in 0..self.out_.labels.len() {
                if self.out_.labels[label] == end {
                    vector::push(&mut ending, label as u32)?;
                }
            }
        }
        let mut k = 0;
        while k < self.deferred_edges_.len() {
            let pending = self.deferred_edges_[k];
            self.out_.bind(pending.label);
            self.edge(
                pending.from,
                pending.to,
                k + 1 == self.deferred_edges_.len(),
            )?;
            k += 1;
        }
        for label in ending.iter().copied() {
            self.out_.bind(label);
        }
        self.deferred_edges_.clear();
        Ok(())
    }

    pub(super) fn indirect_jump(&mut self, inst: &Instruction, from: BlockId) -> Result<(), Error> {
        self.value(9, inst.ops[0], self.program_.pointer_type())?;
        for i in 0..inst.extra_count {
            let to = self.body_.operands[(inst.extra_first + i) as usize].index;
            let first = self.body_.blocks[to as usize].first;
            if first == kNoId
                || self.body_.instructions[first as usize].op != Opcode::Phi
                || (!self.entry_moves_.is_empty() && self.entry_moves_[to as usize] != kNoId)
            {
                continue;
            }
            self.out_.reference(Op::Adr, Fixup::Block, to, 10, 0)?;
            self.out_.emit(Op::Subs, 31, 9, 10, 0)?;
            let next = self.out_.labels.len() as u32;
            vector::push(&mut self.out_.labels, kNoId)?;
            self.out_.reference(Op::BCond, Fixup::Block, next, 1, 0)?;
            self.edge(from, to, false)?;
            self.out_.bind(next);
        }
        self.out_.emit(Op::Br, 0, 9, 0, 0)?;
        Ok(())
    }

    pub(super) fn edge(&mut self, from: BlockId, to: BlockId, last: bool) -> Result<(), Error> {
        if (self.entry_moves_.is_empty() || self.entry_moves_[to as usize] == kNoId)
            && self.exit_done_ != from
        {
            let needs_copy = || {
                let edges = &self.snapshot_edges_;
                let key = (to, from);
                let at = lower_bound(edges, &key, &|a, b| a < b);
                at != edges.len() && key >= edges[at]
            };
            if self.level_ == 0 || needs_copy() {
                self.copy_edge(from, to)?;
            } else {
                self.register_edge(from, to)?;
            }
        }
        if let Some(plan) = self.out_.exceptions.get()
            && plan.entry_selectors[to as usize] != 0
        {
            self.constant(9, plan.entry_selectors[to as usize] as u64)?;
            self.access(
                true,
                9,
                self.frame_base(),
                self.exception_slot_.wrapping_add(8),
                8,
            )?;
        }
        if !last || to != self.fallthrough_ {
            self.out_.reference(Op::B, Fixup::Block, to, 0, 0)?;
        }
        Ok(())
    }
}
