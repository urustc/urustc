//! Translation of dev/src/wasm/wide_locals.cpp.
use super::{
    function_ir_h::for_each_operand_const,
    lowir_instruction_h::kNoId,
    lowir_types_h::{Opcode, TypeKind, ValueKind},
    wasm_selector_h::Selector,
};
use crate::compat::{BadAlloc, vector};

impl Selector<'_> {
    pub(super) fn plan_wide_locals(&mut self) -> Result<(), BadAlloc> {
        vector::assign(&mut self.wide_locals_, self.body_.temps.len(), kNoId)?;
        let mut memory = Vec::new();
        vector::assign(&mut memory, self.body_.temps.len(), 0u8)?;
        for &block in &self.body_.layout {
            let mut i = self.body_.blocks[block as usize].first;
            while i != kNoId {
                let inst = &self.body_.instructions[i as usize];
                let scalar = match inst.op {
                    Opcode::Const
                    | Opcode::Copy
                    | Opcode::Binary
                    | Opcode::Unary
                    | Opcode::Compare => inst.r#type.kind() == TypeKind::I128,
                    Opcode::Convert
                    | Opcode::FenvConvert
                    | Opcode::Phi
                    | Opcode::Return
                    | Opcode::Branch
                    | Opcode::Store => true,
                    Opcode::Call => {
                        if inst.result != kNoId {
                            memory[inst.result as usize] = 1;
                        }
                        let signature = self.program_.call_signature(inst);
                        if let Some(signature) = signature {
                            for p in 0..inst.extra_count {
                                let v =
                                    self.body_.operands[inst.extra_first.wrapping_add(p) as usize];
                                if v.is(ValueKind::Temp)
                                    && p < signature.parameter_count
                                    && self.program_.parameters
                                        [signature.first_parameter.wrapping_add(p) as usize]
                                        .r#type
                                        .kind()
                                        != TypeKind::I128
                                {
                                    memory[v.index as usize] = 1;
                                }
                            }
                        }
                        signature.is_some()
                    }
                    _ => false,
                };
                if !scalar {
                    if inst.result != kNoId {
                        memory[inst.result as usize] = 1;
                    }
                    for_each_operand_const(self.body_, inst, |v| -> Result<(), BadAlloc> {
                        if v.is(ValueKind::Temp) {
                            memory[v.index as usize] = 1;
                        }
                        Ok(())
                    })?;
                }
                i = inst.next;
            }
        }
        for (i, temp) in self.body_.temps.iter().enumerate() {
            if temp.r#type.kind() == TypeKind::I128 && memory[i] == 0 {
                self.wide_locals_[i] = 0;
            }
        }
        Ok(())
    }
}
