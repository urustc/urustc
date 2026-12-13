//! Translation of dev/src/machine/exception_predecessors.h.
use super::lowir_instruction_h::kNoId;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::Opcode;
use super::machine_exception_analysis_h::ExceptionAnalysis;
use crate::compat::{BadAlloc, sort, vector};

pub fn exception_predecessors(
    body: &FunctionBody,
    eh: &ExceptionAnalysis,
    mut number: impl FnMut(u32) -> u32,
    mut live: impl FnMut(u32) -> bool,
    mut has_phi: impl FnMut(u32) -> bool,
    first: &mut [u32],
    preds: &mut Vec<u32>,
) -> Result<bool, BadAlloc> {
    let mut landing = Vec::new();
    for b in 0..eh.eh_landing_index_.len() {
        let index = eh.eh_landing_index_[b];
        if index == kNoId {
            continue;
        }
        if index as usize >= landing.len() {
            crate::compat::cpp_try!(vector::resize(&mut landing, index as usize + 1, kNoId));
        }
        landing[index as usize] = b as u32;
    }
    let mut edges = Vec::new();
    for b in 0..eh.blocks_.len() {
        if !eh.blocks_[b].reachable {
            continue;
        }
        let mut i = body.blocks[eh.blocks_[b].id as usize].first;
        while i != kNoId {
            let site = eh.eh_sites_[i as usize];
            if site != 0 && live(i) {
                let op = body.instructions[i as usize].op;
                let mut to = kNoId;
                if matches!(op, Opcode::Call | Opcode::Asm) && ((site - 1) as usize) < landing.len()
                {
                    to = landing[(site - 1) as usize];
                } else if (op == Opcode::Resume || op == Opcode::Jump)
                    && site != ExceptionAnalysis::kResumeTerminal
                {
                    to = site - 1;
                }
                if to != kNoId {
                    if has_phi(to) {
                        return Ok(false);
                    }
                    crate::compat::cpp_try!(vector::push(
                        &mut edges,
                        (number(to), number(b as u32))
                    ));
                }
            }
            i = body.instructions[i as usize].next;
        }
    }
    sort::sort(&mut edges, |a, b| a < b);
    edges.dedup();
    for &(to, _) in &edges {
        first[to as usize + 1] += 1;
    }
    for b in 1..first.len() {
        first[b] += first[b - 1];
    }
    crate::compat::cpp_try!(vector::reserve(preds, edges.len()));
    for &(_, from) in &edges {
        crate::compat::cpp_try!(vector::push(preds, from));
    }
    Ok(true)
}
