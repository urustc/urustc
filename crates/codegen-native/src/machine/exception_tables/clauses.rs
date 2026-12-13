//! Translation of dev/src/machine/exception_tables.cpp.
use super::flat_map_h::FlatMap;
use super::lowir_instruction_h::{Instruction, kNoId};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::Opcode;
use super::machine_exception_analysis_h::{
    Error, ExceptionAnalysis, ExceptionDemand, ExceptionDiagnostic, ExceptionWordHash,
};
use super::machine_exception_clauses_h::{clause, kMaxSelector};
use super::machine_exception_tables_h::{ExceptionLanding, ExceptionTables};
use crate::compat::vector;
const kResumeTerminal: u32 = kNoId;
const kCatchAllType: u32 = kNoId - 1;

// The clause routines never borrow the whole analysis. The filter index and
// memo are disjoint from eh_own_, the vector that receives the live clauses.
struct ExceptionClauseState<'a> {
    identity: bool,
    type_index: &'a mut FlatMap<u32, u32, ExceptionWordHash>,
    filter_values: &'a mut Vec<(u32, i32)>,
}

impl ExceptionClauseState<'_> {
    fn eh_clause_index(
        &mut self,
        tables: &mut ExceptionTables,
        inst: &Instruction,
    ) -> Result<u32, Error> {
        if self.identity {
            return Ok(inst.immediate as u32);
        }
        let r#type = if inst.op == Opcode::EhCatch {
            inst.ops[0].index
        } else {
            kCatchAllType
        };
        let known = self.type_index.find_mut(&r#type).copied();
        if let Some(value) = known {
            return Ok(value);
        }
        crate::compat::cpp_try!(vector::push(
            &mut tables.types,
            if r#type == kCatchAllType {
                kNoId
            } else {
                r#type
            },
        ));
        let index = tables.types.len() as u32;
        crate::compat::cpp_try!(self.type_index.insert(&r#type, &index));
        Ok(index)
    }
    fn eh_filter_value(
        &mut self,
        tables: &mut ExceptionTables,
        body: &FunctionBody,
        id: u32,
        inst: &Instruction,
    ) -> Result<i32, Error> {
        for known in self.filter_values.iter() {
            if known.0 == id {
                return Ok(known.1);
            }
        }
        let value = (-1i32).wrapping_sub(tables.specs.len() as i32);
        for k in 0..inst.extra_count {
            let r#type = body.operands[inst.extra_first.wrapping_add(k) as usize].index;
            let index;
            let known = self.type_index.find_mut(&r#type).copied();
            if let Some(value) = known {
                index = value;
            } else {
                crate::compat::cpp_try!(vector::push(&mut tables.types, r#type,));
                index = tables.types.len() as u32;
                crate::compat::cpp_try!(self.type_index.insert(&r#type, &index));
            }
            let mut rest = index;
            loop {
                let byte = (rest & 0x7f) as u8;
                rest >>= 7;
                crate::compat::cpp_try!(vector::push(
                    &mut tables.specs,
                    byte | if rest != 0 { 0x80 } else { 0 },
                ));
                if rest == 0 {
                    break;
                }
            }
        }
        crate::compat::cpp_try!(vector::push(&mut tables.specs, 0));
        crate::compat::cpp_try!(vector::push(self.filter_values, (id, value),));
        Ok(value)
    }
}

impl ExceptionAnalysis {
    fn eh_landing_clauses(
        &mut self,
        tables: &mut ExceptionTables,
        body: &FunctionBody,
        block: u32,
        catch_all: &mut bool,
    ) -> Result<(), Error> {
        self.eh_own_.clear();
        *catch_all = false;
        let mut i = body.blocks[self.blocks_[block as usize].id as usize].first;
        let mut clauses = ExceptionClauseState {
            identity: self.eh_identity_,
            type_index: &mut self.eh_type_index_,
            filter_values: &mut self.eh_filter_values_,
        };
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if !clause(inst) {
                break;
            }
            let filter = if inst.op == Opcode::EhFilter {
                crate::compat::cpp_try!(clauses.eh_filter_value(tables, body, i, inst))
            } else if inst.op == Opcode::EhCleanup {
                0
            } else {
                crate::compat::cpp_try!(clauses.eh_clause_index(tables, inst)) as i32
            };
            crate::compat::cpp_try!(vector::push(&mut self.eh_own_, filter));
            *catch_all = *catch_all || inst.op == Opcode::EhCatchAll;
            i = inst.next;
        }
        Ok(())
    }
    fn eh_choose_indexes(
        &mut self,
        diagnostic: &ExceptionDiagnostic<'_>,
        tables: &mut ExceptionTables,
        body: &FunctionBody,
    ) -> Result<(), Error> {
        crate::compat::cpp_try!(vector::assign(&mut self.eh_chained_, self.blocks_.len(), 0,));
        for b in 0..self.blocks_.len() {
            if self.eh_landing_index_[b] != kNoId {
                let mut k = self.eh_landing_node_[b];
                while k != 0 && self.eh_chained_[self.eh_nodes_[k as usize].landing as usize] == 0 {
                    self.eh_chained_[self.eh_nodes_[k as usize].landing as usize] = 1;
                    k = self.eh_nodes_[self.eh_nodes_[k as usize].parent as usize].protect;
                }
            }
        }
        self.eh_seen_.clear();
        let mut clauses = 0u32;
        let mut filtered = false;
        self.eh_identity_ = true;
        self.eh_filter_values_.clear();
        for b in 0..self.blocks_.len() {
            if self.eh_chained_[b] == 0 {
                continue;
            }
            let mut i = body.blocks[self.blocks_[b].id as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if !clause(inst) {
                    break;
                }
                if inst.op == Opcode::EhFilter {
                    filtered = true;
                }
                if inst.op != Opcode::EhCatch && inst.op != Opcode::EhCatchAll {
                    i = inst.next;
                    continue;
                }
                if inst.immediate < 1 || inst.immediate > kMaxSelector {
                    crate::compat::cpp_try!(
                        diagnostic.eh_fail(c"a catch selector outside 1..65536")
                    );
                }
                let selector = inst.immediate as u32;
                let r#type = if inst.op == Opcode::EhCatch {
                    inst.ops[0].index
                } else {
                    kCatchAllType
                };
                clauses = clauses.wrapping_add(1);
                if selector as usize >= self.eh_seen_.len() {
                    crate::compat::cpp_try!(vector::resize(
                        &mut self.eh_seen_,
                        selector.wrapping_add(1) as usize,
                        kNoId,
                    ));
                }
                if self.eh_seen_[selector as usize] == kNoId {
                    self.eh_seen_[selector as usize] = r#type;
                } else if self.eh_seen_[selector as usize] != r#type {
                    self.eh_identity_ = false;
                }
                i = inst.next;
            }
        }
        if self.eh_seen_.len() > 4u32.wrapping_mul(clauses).wrapping_add(17) as usize || filtered {
            self.eh_identity_ = false;
        }
        if !self.eh_identity_ {
            crate::compat::cpp_try!(self.eh_type_index_.clear_expected(clauses as usize));
            return Ok(());
        }
        crate::compat::cpp_try!(vector::assign(
            &mut tables.types,
            if self.eh_seen_.is_empty() {
                0
            } else {
                self.eh_seen_.len() - 1
            },
            kNoId,
        ));
        for s in 1..self.eh_seen_.len() {
            if self.eh_seen_[s] != kNoId && self.eh_seen_[s] != kCatchAllType {
                tables.types[s - 1] = self.eh_seen_[s];
            }
        }
        Ok(())
    }
    fn eh_build_chain(
        &mut self,
        demand: &ExceptionDemand<'_>,
        tables: &mut ExceptionTables,
        n: u32,
    ) -> Result<(), Error> {
        self.eh_pending_.clear();
        let mut k = n;
        while k != 0 && self.eh_nodes_[k as usize].chain_count == kNoId {
            crate::compat::cpp_try!(vector::push(&mut self.eh_pending_, k));
            k = self.eh_nodes_[self.eh_nodes_[k as usize].parent as usize].protect;
        }
        let mut p = self.eh_pending_.len();
        while p > 0 {
            p -= 1;
            let k = self.eh_pending_[p];
            let mut catch_all = false;
            let landing = self.eh_nodes_[k as usize].landing;
            crate::compat::cpp_try!(self.eh_landing_clauses(
                tables,
                demand.body,
                landing,
                &mut catch_all,
            ));
            if self.eh_own_.is_empty() || (self.eh_nodes_[k as usize].cleanup && !catch_all) {
                crate::compat::cpp_try!(vector::push(&mut self.eh_own_, 0));
            }
            crate::compat::cpp_try!(vector::resize(
                &mut self.eh_stamps_,
                tables.types.len() + 1,
                0,
            ));
            self.eh_stamp_ = self.eh_stamp_.wrapping_add(1);
            let stamp = self.eh_stamp_;
            let mut cleanup = false;
            let first = self.eh_chains_.len() as u32;
            let add = |this: &mut Self, filter: i32, cleanup: &mut bool| -> Result<(), Error> {
                if filter == 0 {
                    if !*cleanup {
                        crate::compat::cpp_try!(vector::push(&mut this.eh_chains_, 0,));
                    }
                    *cleanup = true;
                    return Ok(());
                }
                if filter < 0 {
                    if !this.eh_chains_[first as usize..].contains(&filter) {
                        crate::compat::cpp_try!(vector::push(&mut this.eh_chains_, filter,));
                    }
                    return Ok(());
                }
                if this.eh_stamps_[filter as usize] == stamp {
                    return Ok(());
                }
                this.eh_stamps_[filter as usize] = stamp;
                crate::compat::cpp_try!(vector::push(&mut this.eh_chains_, filter,));
                Ok(())
            };
            let mut c = 0;
            while c < self.eh_own_.len() {
                crate::compat::cpp_try!(add(self, self.eh_own_[c], &mut cleanup,));
                c += 1;
            }
            let below = self.eh_nodes_[self.eh_nodes_[k as usize].parent as usize].protect;
            let mut ended = catch_all;
            if below != 0 && !catch_all {
                let next = self.eh_nodes_[below as usize];
                for c in 0..next.chain_count {
                    let filter = self.eh_chains_[next.chain.wrapping_add(c) as usize];
                    crate::compat::cpp_try!(add(self, filter, &mut cleanup));
                    ended = ended || (filter > 0 && tables.types[filter as usize - 1] == kNoId);
                }
            }
            if !cleanup
                && !ended
                && crate::compat::cpp_try!(
                    self.eh_unmatched_work(demand, self.eh_nodes_[k as usize].landing)
                )
            {
                crate::compat::cpp_try!(add(self, 0, &mut cleanup));
            }
            self.eh_nodes_[k as usize].chain = first;
            self.eh_nodes_[k as usize].chain_count =
                (self.eh_chains_.len() as u32).wrapping_sub(first);
        }
        Ok(())
    }
    // Only block indices cross a recursive call. The body and CFG cannot
    // change while memo entries are published and revisited.
    fn eh_unmatched_work(
        &mut self,
        demand: &ExceptionDemand<'_>,
        block: u32,
    ) -> Result<bool, Error> {
        let body = demand.body;
        let state = self.eh_work_[block as usize];
        if state != 0 {
            return Ok(state == 3);
        }
        self.eh_work_[block as usize] = 1;
        let mut work = false;
        let mut selector = kNoId;
        let mut leading = self.eh_landing_node_[block as usize] != kNoId;
        let mut i = body.blocks[self.blocks_[block as usize].id as usize].first;
        while i != kNoId && !work {
            let inst = &body.instructions[i as usize];
            if !clause(inst) {
                leading = false;
            }
            match inst.op {
                Opcode::Call
                | Opcode::Asm
                | Opcode::Store
                | Opcode::AtomicStore
                | Opcode::AtomicAddFetch
                | Opcode::AtomicExchange
                | Opcode::AtomicCompareExchange
                | Opcode::CopyObject
                | Opcode::ZeroInit
                | Opcode::VaStart
                | Opcode::Return
                | Opcode::Throw => {
                    work = true;
                }
                Opcode::EhCatchAll => {
                    work = !leading;
                }
                Opcode::ExceptionSelector => {
                    selector = inst.result;
                }
                Opcode::Resume => {
                    if self.eh_sites_[i as usize] != 0 {
                        work = crate::compat::cpp_try!(
                            self.eh_unmatched_work(demand, self.eh_sites_[i as usize] - 1)
                        );
                    }
                }
                Opcode::Jump | Opcode::Switch | Opcode::IndirectJump => {
                    if inst.op == Opcode::Jump && self.eh_sites_[i as usize] == kResumeTerminal {
                    } else if inst.op == Opcode::Jump && self.eh_sites_[i as usize] != 0 {
                        work = crate::compat::cpp_try!(
                            self.eh_unmatched_work(demand, self.eh_sites_[i as usize] - 1)
                        );
                    } else {
                        let mut k = demand.graph.succ_first[block as usize];
                        while k < demand.graph.succ_first[block as usize + 1] && !work {
                            work = crate::compat::cpp_try!(
                                self.eh_unmatched_work(demand, demand.graph.succs[k as usize])
                            );
                            k = k.wrapping_add(1);
                        }
                    }
                }
                Opcode::Branch => {
                    let mut yes = 1;
                    let mut no = 1;
                    self.eh_refine(body, inst, selector, &mut yes, &mut no);
                    work = (yes != 0
                        && crate::compat::cpp_try!(self.eh_unmatched_work(
                            demand,
                            demand.graph.layout_of[inst.ops[1].index as usize],
                        )))
                        || (no != 0
                            && crate::compat::cpp_try!(self.eh_unmatched_work(
                                demand,
                                demand.graph.layout_of[inst.ops[2].index as usize],
                            )));
                }
                _ => {}
            }
            i = inst.next;
        }
        self.eh_work_[block as usize] = if work { 3 } else { 2 };
        Ok(work)
    }
    fn eh_build_landing(
        &mut self,
        demand: &ExceptionDemand<'_>,
        tables: &mut ExceptionTables,
        b: u32,
        index: u32,
    ) -> Result<(), Error> {
        let body = demand.body;
        let node = self.eh_landing_node_[b as usize];
        crate::compat::cpp_try!(self.eh_build_chain(demand, tables, node));
        let at = index as usize;
        {
            let landing = &mut tables.landings[at];
            landing.pad = kNoId;
            landing.select = kNoId;
            landing.first = tables.filters.len() as u32;
            landing.count = self.eh_nodes_[node as usize].chain_count;
            for c in 0..landing.count {
                crate::compat::cpp_try!(vector::push(
                    &mut tables.filters,
                    self.eh_chains_[self.eh_nodes_[node as usize].chain.wrapping_add(c) as usize],
                ));
            }
            landing.map_first = tables.map.len() as u32;
            crate::compat::cpp_try!(vector::resize(
                &mut self.eh_stamps_,
                tables.types.len() + 1,
                0,
            ));
        }
        self.eh_stamp_ = self.eh_stamp_.wrapping_add(1);
        let stamp = self.eh_stamp_;
        let mut translate = self.eh_mid_clauses_;
        let mut i = body.blocks[self.blocks_[b as usize].id as usize].first;
        let mut clauses = ExceptionClauseState {
            identity: self.eh_identity_,
            type_index: &mut self.eh_type_index_,
            filter_values: &mut self.eh_filter_values_,
        };
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if !clause(inst) {
                break;
            }
            if inst.op == Opcode::EhFilter {
                let filter =
                    crate::compat::cpp_try!(clauses.eh_filter_value(tables, body, i, inst));
                let map = &mut tables.map;
                crate::compat::cpp_try!(vector::push(map, filter));
                crate::compat::cpp_try!(vector::push(map, inst.immediate as i32));
                translate = translate || filter as i64 != inst.immediate;
                i = inst.next;
                continue;
            }
            if inst.op != Opcode::EhCatch && inst.op != Opcode::EhCatchAll {
                i = inst.next;
                continue;
            }
            let filter = crate::compat::cpp_try!(clauses.eh_clause_index(tables, inst));
            if self.eh_stamps_[filter as usize] == stamp {
                i = inst.next;
                continue;
            }
            self.eh_stamps_[filter as usize] = stamp;
            let map = &mut tables.map;
            crate::compat::cpp_try!(vector::push(map, filter as i32));
            crate::compat::cpp_try!(vector::push(map, inst.immediate as i32));
            translate = translate || filter as i64 != inst.immediate;
            i = inst.next;
        }
        let landing = &mut tables.landings[at];
        landing.map_count = (tables.map.len() as u32).wrapping_sub(landing.map_first) / 2;
        let mut c = 0;
        while c < landing.count && !translate {
            let filter = tables.filters[landing.first.wrapping_add(c) as usize];
            translate = filter > 0 && self.eh_stamps_[filter as usize] != stamp;
            c = c.wrapping_add(1);
        }
        self.eh_translate_[at] = translate as u8;
        Ok(())
    }
    pub(super) fn eh_build_tables(
        &mut self,
        demand: &ExceptionDemand<'_>,
        tables: &mut ExceptionTables,
        landings: u32,
    ) -> Result<(), Error> {
        let n = self.blocks_.len() as u32;
        for b in 0..n {
            if self.blocks_[b as usize].reachable
                && self.eh_landing_node_[b as usize] != kNoId
                && self.eh_entry_selector(demand.body, b) == 0
                && (self.eh_landing_mask(demand.body, b) & !1u64) != 0
            {
                for k in
                    demand.graph.preds_first[b as usize]..demand.graph.preds_first[b as usize + 1]
                {
                    if self.blocks_[demand.graph.preds[k as usize] as usize].reachable
                        && self.eh_in_[demand.graph.preds[k as usize] as usize] != kNoId
                    {
                        crate::compat::cpp_try!(
                            demand
                                .diagnostic
                                .eh_fail(c"a jump into a landing with catch clauses")
                        );
                    }
                }
            }
        }
        self.eh_chains_.clear();
        crate::compat::cpp_try!(vector::assign(&mut self.eh_work_, n as usize, 0,));
        crate::compat::cpp_try!(self.eh_choose_indexes(&demand.diagnostic, tables, demand.body));
        crate::compat::cpp_try!(vector::assign(
            &mut self.eh_stamps_,
            tables.types.len() + 1,
            0,
        ));
        self.eh_stamp_ = 0;
        crate::compat::cpp_try!(vector::assign(
            &mut self.eh_translate_,
            landings as usize,
            0,
        ));
        // C++ vector::resize value-initializes this aggregate to zero.
        crate::compat::cpp_try!(vector::resize(
            &mut tables.landings,
            landings as usize,
            ExceptionLanding {
                pad: 0,
                select: 0,
                first: 0,
                count: 0,
                map_first: 0,
                map_count: 0,
            },
        ));
        for b in 0..n {
            if self.eh_landing_index_[b as usize] != kNoId {
                crate::compat::cpp_try!(self.eh_build_landing(
                    demand,
                    tables,
                    b,
                    self.eh_landing_index_[b as usize]
                ));
            }
        }
        self.eh_raw_ = false;
        for l in 0..landings {
            self.eh_raw_ = self.eh_raw_ || self.eh_translate_[l as usize] != 0;
        }
        Ok(())
    }
    pub fn eh_selects(&self, b: u32, index: u32) -> bool {
        self.eh_translate_[index as usize] != 0
            || (self.eh_raw_ && self.eh_resumed_[b as usize] != 0)
    }
}
