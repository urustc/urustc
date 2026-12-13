//! Translation of dev/src/lower/source_vectors.cpp.
#![forbid(unsafe_code)]
use super::ir_symbol_model_h::{CFXM_READNONE, CUM_NO, SBM_INTERNAL};
use super::lowir_instruction_h::*;
use super::lowir_model_h::spelling_VectorOp;
use super::lowir_program_h::{FunctionBody, Parameter, Signature, SymbolKind};
use super::lowir_types_h::{Opcode, Type, TypeKind, ValueKind, VectorOp, VectorShape, shape_of};
use super::program_lowering_h::{LoweringError, ProgramHandle, ProgramLowering};
use super::source_inlining_cpp::SourceInliningFailure;
use super::source_inlining_h::SourceInlining;
use crate::compat::{BadAlloc, byte_string::ByteString, vector};

impl SourceInlining {
    pub fn vector_function(&self, operation: VectorOp) -> SymbolId {
        for &(symbol, known) in &self.vectors_ {
            if known == operation {
                return symbol;
            }
        }
        kNoId
    }

    pub fn add_vector_function(
        &mut self,
        program: &ProgramHandle<'_>,
        symbol: SymbolId,
        operation: VectorOp,
    ) -> Result<SymbolId, BadAlloc> {
        let mut signature = Signature {
            first_parameter: program.parameters_len() as u32,
            parameter_count: 3,
            result: Type::scalar(TypeKind::V128),
            boundary: Default::default(),
        };
        signature.boundary.effects = CFXM_READNONE;
        signature.boundary.unwind = CUM_NO;
        for i in 0..3 {
            let name: &[u8] = if i == 0 {
                b"first"
            } else if i == 1 {
                b"second"
            } else {
                b"selector"
            };
            let parameter = Parameter {
                name: crate::compat::cpp_try!(program.intern_bytes(name)),
                r#type: Type::scalar(if i < 2 { TypeKind::V128 } else { TypeKind::I32 }),
                metadata: Default::default(),
            };
            crate::compat::cpp_try!(program.push_parameter(parameter));
        }
        let signature = crate::compat::cpp_try!(program.add_signature(&signature));
        crate::compat::cpp_try!(program.declare_function(
            symbol,
            SymbolKind::FunctionDeclaration,
            signature
        ));
        program.set_symbol_binding(symbol as usize, SBM_INTERNAL);
        crate::compat::cpp_try!(vector::push(&mut self.vectors_, (symbol, operation)));
        Ok(symbol)
    }

    pub(super) fn vector_call(
        &self,
        instruction: &Instruction,
        operation: Option<&mut VectorOp>,
    ) -> bool {
        vector_call_in(&self.vectors_, instruction, operation)
    }

    #[inline(never)]
    pub(super) fn select_vectors(
        &mut self,
        program: &ProgramHandle<'_>,
    ) -> Result<(), SourceInliningFailure> {
        for &symbol in &self.deferred_ {
            program.select_vector_definition(symbol, &self.vectors_)?;
        }
        Ok(())
    }
}

fn vector_call_in(
    vectors: &[(SymbolId, VectorOp)],
    instruction: &Instruction,
    operation: Option<&mut VectorOp>,
) -> bool {
    if instruction.op != Opcode::Call || !instruction.ops[0].is(ValueKind::Symbol) {
        return false;
    }
    for &(symbol, known) in vectors {
        if symbol == instruction.ops[0].index {
            if let Some(operation) = operation {
                *operation = known;
            }
            return true;
        }
    }
    false
}

pub(super) fn pending_vector_calls(body: &FunctionBody, vectors: &[(SymbolId, VectorOp)]) -> bool {
    let mut pending = false;
    for &block in &body.layout {
        let mut i = body.blocks[block as usize].first;
        while i != kNoId {
            pending = pending || vector_call_in(vectors, &body.instructions[i as usize], None);
            i = body.instructions[i as usize].next;
        }
    }
    pending
}

pub(super) fn rewrite_proved_vectors(
    original: &mut FunctionBody,
    proof: &FunctionBody,
    vectors: &[(SymbolId, VectorOp)],
) -> Result<(), SourceInliningFailure> {
    for &block in &original.layout {
        let mut i = original.blocks[block as usize].first;
        while i != kNoId {
            let instruction = original.instructions[i as usize];
            let mut operation = VectorOp::Pzero;
            let known = &proof.instructions[i as usize];
            if vector_call_in(vectors, &instruction, Some(&mut operation))
                && vector_call_in(vectors, known, None)
            {
                let mut selector = Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                };
                if super::scalar_fold_h::literal_constant(
                    proof,
                    proof.operands[(known.extra_first + 2) as usize],
                    &mut selector,
                ) && selector.kind == ValueKind::Integer
                {
                    let count = selector.bits.low;
                    if operation >= VectorOp::Dpps
                        && operation <= VectorOp::Roundsd
                        && (count > 255 || selector.bits.high != 0)
                    {
                        return Err(SourceInliningFailure::Lowering(crate::compat::cpp_try!(
                            LoweringError::new(
                                0,
                                c"a vector selector outside the unsigned-byte range after substitution"
                            )
                        )));
                    }
                    let zero = (operation == VectorOp::Palignr && count >= 32)
                        || ((operation == VectorOp::Pslldq || operation == VectorOp::Psrldq)
                            && count >= 16);
                    let first = original.operands[instruction.extra_first as usize];
                    let second = original.operands[(instruction.extra_first + 1) as usize];
                    {
                        let instruction = &mut original.instructions[i as usize];
                        instruction.op = Opcode::Vector;
                        instruction.sub = if zero { VectorOp::Pzero } else { operation }.0 as _;
                        instruction.ops[0] = if zero { Value::none() } else { first };
                        instruction.ops[1] =
                            if !zero && shape_of(operation) == VectorShape::BinaryImmediate {
                                second
                            } else {
                                Value::none()
                            };
                    }
                    let immediate = if zero {
                        Value::none()
                    } else {
                        crate::compat::cpp_try!(super::function_ir_cpp::literal_value_in(
                            &mut original.literals,
                            ValueKind::Integer,
                            TypeKind::Void,
                            Literal {
                                low: count & 255,
                                high: 0
                            }
                        ))
                    };
                    let instruction = &mut original.instructions[i as usize];
                    instruction.ops[2] = immediate;
                    instruction.immediate = 0;
                    instruction.extra_first = 0;
                    instruction.extra_count = 0;
                    instruction.flags = 0;
                }
            }
            i = instruction.next;
        }
    }
    Ok(())
}

impl ProgramLowering<'_> {
    #[inline(never)]
    pub(super) fn source_vector_function(
        &self,
        operation: VectorOp,
    ) -> Result<SymbolId, SourceInliningFailure> {
        self.ensure_source_inlining()?;
        let known = self.known_source_vector(operation);
        if known != kNoId {
            return Ok(known);
        }
        let mut name = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_vector_"));
        crate::compat::cpp_try!(name.append(spelling_VectorOp(operation).to_bytes()));
        // new_symbol(name.c_str()) constructs a second string that lives
        // through the return expression, including declaration and cache growth.
        let spelling = crate::compat::cpp_try!(ByteString::from_bytes(name.as_bytes()));
        let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        Ok(crate::compat::cpp_try!(
            self.publish_source_vector(symbol, operation)
        ))
    }
}
