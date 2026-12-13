//! Translation of dev/src/machine/phi_inputs.h.

#[derive(Default)]
pub struct PhiInputs {
    pub(super) first_: Vec<u32>,
    pub(super) pairs_: Vec<(u32, u32)>,
}

impl Drop for PhiInputs {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.pairs_));
        drop(std::mem::take(&mut self.first_));
    }
}

use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{Opcode, ValueKind};
use crate::compat::{BadAlloc, sort, vector};

#[derive(Default)]
pub struct PhiWebs {
    parent_: Vec<u32>,
}

impl PhiWebs {
    pub fn reset(&mut self, count: u32) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(vector::resize(&mut self.parent_, count as usize, 0));
        for i in 0..count {
            self.parent_[i as usize] = i;
        }
        Ok(())
    }

    pub fn empty(&self) -> bool {
        self.parent_.is_empty()
    }

    pub fn root(&mut self, mut id: u32) -> u32 {
        while self.parent_[id as usize] != id {
            let parent = self.parent_[self.parent_[id as usize] as usize];
            self.parent_[id as usize] = parent;
            id = parent;
        }
        id
    }

    pub fn join(&mut self, a: u32, b: u32) {
        let right = self.root(b);
        let left = self.root(a);
        self.parent_[left as usize] = right;
    }
}

#[derive(Default)]
pub struct PhiFanout {
    inputs_: Vec<u64>,
}

impl PhiFanout {
    pub fn read(
        &mut self,
        body: &FunctionBody,
        block: u32,
        mut resolve: impl FnMut(Value) -> Value,
    ) -> Result<(), BadAlloc> {
        self.inputs_.clear();
        let mut i = body.blocks[block as usize].first;
        while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
            let phi = &body.instructions[i as usize];
            let mut k = 0;
            while k + 1 < phi.extra_count {
                let input = resolve(body.operands[(phi.extra_first + k + 1) as usize]);
                if input.kind == ValueKind::Temp {
                    let pred = body.operands[(phi.extra_first + k) as usize].index;
                    crate::compat::cpp_try!(vector::push(
                        &mut self.inputs_,
                        Self::key(pred, input.index)
                    ));
                }
                k += 2;
            }
            i = phi.next;
        }
        sort::sort(&mut self.inputs_, |a, b| a < b);
        let mut repeated = 0;
        let mut first = 0;
        while first < self.inputs_.len() {
            let mut last = first + 1;
            while last < self.inputs_.len() && self.inputs_[last] == self.inputs_[first] {
                last += 1;
            }
            if last - first > 1 {
                self.inputs_[repeated] = self.inputs_[first];
                repeated += 1;
            }
            first = last;
        }
        self.inputs_.truncate(repeated);
        Ok(())
    }

    pub fn contains(&self, pred: u32, id: u32) -> bool {
        self.inputs_.binary_search(&Self::key(pred, id)).is_ok()
    }

    fn key(pred: u32, id: u32) -> u64 {
        (u64::from(pred) << 32) | u64::from(id)
    }
}
