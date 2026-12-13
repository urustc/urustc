//! Translation of dev/src/native/asm/binding.h.
use super::{
    asm_model_h as model,
    assembly_parser_h::Instruction,
    lowir_types_h::{Type, TypeKind},
    mir_h::Reg,
    native_asm_constraints_h::{AssemblyBinding, assembly_mask_register, assembly_vector_register},
    native_asm_inline_module_h::InlineAssemblyModule,
};
use crate::compat::shared::{InplaceShared, Shared};
pub fn wide_assembly_operand(r#type: Type) -> bool {
    r#type.is_object() && (r#type.bytes() == 32 || r#type.bytes() == 64)
}
pub fn integer_assembly_object(ty: Type) -> TypeKind {
    if ty.is_object() {
        match ty.bytes() {
            1 => return TypeKind::U8,
            2 => return TypeKind::U16,
            4 => return TypeKind::U32,
            8 => return TypeKind::I64,
            _ => (),
        }
    }
    TypeKind::Void
}
pub fn assembly_transfer_required(r#type: Type, reg: Reg) -> bool {
    wide_assembly_operand(r#type)
        || (assembly_vector_register(reg) && reg >= 32)
        || assembly_mask_register(reg)
}
pub struct UnwindCall {
    pub instruction: u32,
    pub stack: u32,
}

#[repr(C)]
pub struct AssemblyPlan {
    pub base_: AssemblyBinding,
    pub definition: u32,
    pub transfer_register: model::Register,
    pub transfer_bytes: u16,
    pub transfer_store: bool,
    pub exit_operand: u32,
    pub reads: u32,
    pub writes: u32,
    pub instructions: Vec<Instruction>,
    pub unwind_calls: Vec<UnwindCall>,
    pub module_instruction_positions: Vec<u32>,
    pub may_unwind: bool,
    pub module: Option<InplaceShared<InlineAssemblyModule>>,
    pub module_exit_targets: Vec<u32>,
}
impl Default for AssemblyPlan {
    fn default() -> Self {
        Self {
            base_: Default::default(),
            definition: 0,
            transfer_register: Default::default(),
            transfer_bytes: 0,
            transfer_store: false,
            exit_operand: model::kNoId,
            reads: 0,
            writes: 0,
            instructions: Vec::new(),
            unwind_calls: Vec::new(),
            module_instruction_positions: Vec::new(),
            may_unwind: false,
            module: None,
            module_exit_targets: Vec::new(),
        }
    }
}
impl Drop for AssemblyPlan {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.module_exit_targets));
        drop(self.module.take());
        drop(std::mem::take(&mut self.module_instruction_positions));
        drop(std::mem::take(&mut self.unwind_calls));
        drop(std::mem::take(&mut self.instructions));
    }
}
#[derive(Default)]
pub struct AssemblySites {
    pub plans: Vec<Shared<AssemblyPlan>>,
}
// Clients store immutable plan views after publication. Shared retains raw
// identity, so const qualification needs no second Rust owner/allocation type.
pub use super::native_asm_binding_cpp::{bind_assembly, prepare_assembly_source};
pub use super::native_asm_exits_cpp::append_assembly_exits;
