use super::asm_model_h as model;
use super::lowir_instruction_h::{DebugLocation, Instruction, Literal, SymbolId, Value};
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::{FunctionBody, Program};
use super::lowir_types_h::{Opcode, Type, TypeKind};
use crate::compat::{byte_string::ByteString, nullable_owned::NullableOwned};
pub use model::{
    Alternative as AssemblyAlternative, Dialect as AssemblyDialect, Immediate as AssemblyImmediate,
    Memory as AssemblyMemory, Piece as AssemblyPiece, Register as AssemblyRegister,
    RegisterGroup as AssemblyRegisterGroup,
};
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblyOperand {
    pub base_: model::Operand,
    pub r#type: Type,
}
impl Default for AssemblyOperand {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            r#type: Type::scalar(TypeKind::Void),
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblyTemplate {
    pub base_: model::Template,
    pub name: NameId,
    pub location: DebugLocation,
}
#[repr(C)]
pub struct AssemblyFunction {
    pub symbol: SymbolId,
    pub unwind: model::FunctionUnwind,
    pub body: NullableOwned<FunctionBody>,
}
#[derive(Default)]
pub struct AssemblyGlobal {
    pub definition: u32,
    pub arguments: Vec<Value>,
    pub literals: Vec<Literal>,
}
impl Drop for AssemblyGlobal {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.literals));
    }
}
pub struct AssemblyModule {
    pub text: ByteString,
    pub templates: Vec<AssemblyTemplate>,
    pub operands: Vec<AssemblyOperand>,
    pub alternatives: Vec<AssemblyAlternative>,
    pub groups: Vec<AssemblyRegisterGroup>,
    pub immediates: Vec<AssemblyImmediate>,
    pub pieces: Vec<AssemblyPiece>,
    pub registers: Vec<AssemblyRegister>,
    pub clobbers: Vec<AssemblyRegister>,
    pub functions: Vec<AssemblyFunction>,
    pub globals: Vec<AssemblyGlobal>,
}
impl Default for AssemblyModule {
    fn default() -> Self {
        Self {
            text: ByteString::new(),
            templates: Vec::new(),
            operands: Vec::new(),
            alternatives: Vec::new(),
            groups: Vec::new(),
            immediates: Vec::new(),
            pieces: Vec::new(),
            registers: Vec::new(),
            clobbers: Vec::new(),
            functions: Vec::new(),
            globals: Vec::new(),
        }
    }
}
impl Drop for AssemblyModule {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.globals));
        drop(std::mem::take(&mut self.functions));
        drop(std::mem::take(&mut self.clobbers));
        drop(std::mem::take(&mut self.registers));
        drop(std::mem::take(&mut self.pieces));
        drop(std::mem::take(&mut self.immediates));
        drop(std::mem::take(&mut self.groups));
        drop(std::mem::take(&mut self.alternatives));
        drop(std::mem::take(&mut self.operands));
        drop(std::mem::take(&mut self.templates));
    }
}
/// An opaque use of a single pointer in a register. There is no assembly
/// text that could name the frame directly. The instruction still has its
/// read/write memory effect, including on memory reached via its operand.
pub fn empty_pointer_barrier(program: &Program, inst: &Instruction) -> bool {
    if inst.op != Opcode::Asm || inst.extra_count != 1 {
        return false;
    }
    let Some(module) = program.assembly.get() else {
        return false;
    };
    let Some(template) = module.templates.get(inst.immediate as usize) else {
        return false;
    };
    let t = template.base_;
    if t.piece_count != 0
        || t.memory != AssemblyMemory::ReadWrite
        || t.properties != model::AP_SIDE_EFFECT
        || t.state_read != 0
        || t.state_write != 0
        || t.clobber_count != 0
        || t.environment != 0
        || t.operand_count != 1
        || t.argument_count != 1
    {
        return false;
    }
    let Some(operand) = module.operands.get(t.first_operand as usize) else {
        return false;
    };
    let op = operand.base_;
    operand.r#type.is_pointer()
        && op.flags == model::AO_READ
        && op.input == 0
        && !op.input_storage
        && op.output == model::kNoId
        && op.alternative_count == 1
        && module
            .alternatives
            .get(op.first_alternative as usize)
            .is_some_and(|a| {
                a.locations == model::AL_REGISTER && a.matching == model::kNoId && !a.early_write
            })
}

pub fn assembly_may_unwind(program: &Program, inst: &Instruction) -> bool {
    inst.op == Opcode::Asm
        && program.assembly.get().is_some_and(|module| {
            (inst.immediate as u64) < module.templates.len() as u64
                && module.templates[inst.immediate as usize].base_.properties & model::AP_UNWIND
                    != 0
        })
}

pub use super::lowir_assembly_functions_cpp::{
    find_assembly_function, retain_assembly_function, validate_assembly_functions,
};
pub use super::lowir_assembly_globals_cpp::validate_assembly_globals;

impl Default for AssemblyTemplate {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            name: 0,
            location: DebugLocation {
                file: 0,
                line: 0,
                column: 0,
                scope: 0,
            },
        }
    }
}
