//! Translation of dev/src/machine/phi_inputs.cpp.
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_program_h::FunctionBody;
use super::phi_inputs_h::PhiInputs;
use crate::compat::{BadAlloc, sort, vector};

impl PhiInputs {
    pub fn reset(&mut self, instructions: usize) -> Result<(), BadAlloc> {
        vector::assign(&mut self.first_, instructions, kNoId)?;
        self.pairs_.clear();
        Ok(())
    }

    pub fn incoming(
        &mut self,
        body: &FunctionBody,
        id: u32,
        predecessor: u32,
    ) -> Result<Value, BadAlloc> {
        let phi = &body.instructions[id as usize];
        let mut value = Value::none();
        if phi.extra_count <= 16 {
            let mut k = 0u32;
            while k.wrapping_add(1) < phi.extra_count {
                if body.operands[phi.extra_first.wrapping_add(k) as usize].index == predecessor {
                    value = body.operands[phi.extra_first.wrapping_add(k).wrapping_add(1) as usize];
                }
                k = k.wrapping_add(2);
            }
            return Ok(value);
        }
        if self.first_[id as usize] == kNoId {
            self.first_[id as usize] = self.pairs_.len() as u32;
            let mut k = 0u32;
            while k.wrapping_add(1) < phi.extra_count {
                vector::push(
                    &mut self.pairs_,
                    (
                        body.operands[phi.extra_first.wrapping_add(k) as usize].index,
                        k.wrapping_add(1),
                    ),
                )?;
                k = k.wrapping_add(2);
            }
            sort::sort(
                &mut self.pairs_[self.first_[id as usize] as usize..],
                |a, b| a < b,
            );
        }
        let first = self.first_[id as usize] as usize;
        let mut past = first;
        let mut count = (phi.extra_count / 2) as usize;
        while count != 0 {
            let step = count / 2;
            let it = past + step;
            if (predecessor, u32::MAX) < self.pairs_[it] {
                count = step;
            } else {
                past = it + 1;
                count -= step + 1;
            }
        }
        if past != first && self.pairs_[past - 1].0 == predecessor {
            value = body.operands[phi.extra_first.wrapping_add(self.pairs_[past - 1].1) as usize];
        }
        Ok(value)
    }
}
