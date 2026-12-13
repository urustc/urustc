//! Translation of dev/src/lower/automatic_initialization.cpp.
#![forbid(unsafe_code)]
use super::conversions_h::ClassOf;
use super::entity_records_h::VariableEntity;
use super::function_lowering_cpp::{AutoInitType, EmissionFailure};
use super::function_lowering_h::{FunctionLowering, Place, RValue};
use super::ir_symbol_model_h::IPK_NONE;
use super::lowir_instruction_h::{BlockId, Value, kNoId};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, Opcode, Type as IrType, TypeKind as IrKind,
};
use super::semantic_types_h::{Type, TypeKind, kVolatile};
use crate::compat::{BadAlloc, bit_vector::BitVector, cpp_try, node::Must as _, vector};

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub(super) fn auto_init_eligible(&self, variable: &VariableEntity) -> bool {
        !variable.uninitialized().get()
            && !variable.is_constexpr.get()
            && !variable.base.r#type.get().must().is_reference()
            && !variable.c_stack_pointer().get()
            && variable.asm_gpr() == 0
    }

    #[inline(never)]
    pub(super) fn initialize_automatic(
        &self,
        variable: &'u VariableEntity,
        storage: Value,
        written: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        if !self.auto_init_eligible(variable) {
            return Ok(());
        }
        let ty = self.auto_init_declared_type(variable);
        let aggregate = ty.record().kind == TypeKind::Array || !ClassOf(ty.record()).is_null();
        if written && (!aggregate || self.unreachable_storage_.get()) {
            return Ok(());
        }
        let bytes = cpp_try!(self.auto_init_type_size(ty, location));
        if bytes == 0 {
            return Ok(());
        }
        let alignment = u64::from(variable.alignment_request.get())
            .max(cpp_try!(self.auto_init_type_alignment(ty, location)));
        if !self.unreachable_storage_.get() {
            cpp_try!(self.emit_auto_init(ty, storage, bytes, alignment));
        }
        if !written {
            cpp_try!(self.ensure_auto_init_flow());
            cpp_try!(self.append_auto_init_local(ty, storage, bytes, alignment));
        }
        Ok(())
    }

    fn emit_auto_init(
        &self,
        ty: AutoInitType<'u>,
        storage: Value,
        bytes: u64,
        alignment: u64,
    ) -> Result<(), EmissionFailure> {
        let value_type = cpp_try!(self.auto_init_storage_type(ty));
        if value_type.is_object() {
            if Self::volatile_auto_init(ty.record()) {
                let size = IrType::scalar(IrKind::I64);
                let count = cpp_try!(self.integer(size, bytes));
                cpp_try!(self.zero_volatile_range(storage, &count));
            } else {
                cpp_try!(self.zero_bytes(storage, bytes, alignment));
            }
            if !self.lowering_.analyzer().c_source() {
                cpp_try!(self.auto_init_null_member_pointers(ty, storage));
            }
            return Ok(());
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = storage;
        Self::qualify(&mut place, ty.record());
        let zero = cpp_try!(self.auto_init_zero_value(ty));
        self.store_initializer(value_type, &zero, &place)
    }

    pub(super) fn volatile_auto_init(mut ty: &Type) -> bool {
        while let Some(element) = ty.array_element() {
            ty = element;
        }
        ty.cv & kVolatile != 0
    }

    #[inline(never)]
    pub(super) fn zero_volatile_range(
        &self,
        storage: Value,
        bytes: &RValue,
    ) -> Result<(), EmissionFailure> {
        let byte = IrType::scalar(IrKind::I8);
        let mut cursor: Place = crate::compat::zeroed::zeroed();
        cursor.storage = Value::slot(cpp_try!(
            self.generated_slot(SlotKind::ConstructorArrayIndex, bytes.r#type)
        ));
        let zero = cpp_try!(self.integer(bytes.r#type, 0));
        cpp_try!(self.store(bytes.r#type, &zero, &cursor));
        let test = cpp_try!(self.new_block(BlockKind::WhileCond));
        let body = cpp_try!(self.new_block(BlockKind::WhileBody));
        let end = cpp_try!(self.new_block(BlockKind::WhileEnd));
        cpp_try!(self.jump(test));
        cpp_try!(self.place(test));
        let offset = cpp_try!(self.load(bytes.r#type, &cursor));
        let more = cpp_try!(self.compare(ComparePredicate::Ult, bytes.r#type, &offset, bytes));
        cpp_try!(self.branch(&more, body, end));
        cpp_try!(self.place(body));
        let element = Place {
            storage: cpp_try!(self.index(byte, IPK_NONE.0, storage, &offset)).value,
            is_volatile: true,
            ..cursor
        };
        let zero = cpp_try!(self.integer(byte, 0));
        cpp_try!(self.store(byte, &zero, &element));
        let one = cpp_try!(self.integer(bytes.r#type, 1));
        let next = cpp_try!(self.binary(BinaryOp::Add, bytes.r#type, &offset, &one, 0));
        cpp_try!(self.store(bytes.r#type, &next, &cursor));
        cpp_try!(self.jump(test));
        self.place(end)
    }

    pub(super) fn close_auto_init_scope(&self, parent: u32) {
        let last_descendant = self.auto_init_local_count() as u32;
        while self.auto_init_current_.get() != parent {
            let index = self.auto_init_current_.get().wrapping_sub(1);
            let previous = self.set_auto_init_descendant(index as usize, last_descendant);
            self.auto_init_current_.set(previous);
        }
    }

    pub(super) fn record_auto_init_edge(&self) -> Result<(), BadAlloc> {
        cpp_try!(self.ensure_auto_init_flow());
        let instruction = self.auto_init_last_instruction();
        self.append_auto_init_edge(instruction, self.auto_init_current_.get())
    }

    fn common_auto_init_scope(&self, mut target: u32, source: u32) -> u32 {
        while target != 0 {
            let local = self.auto_init_local((target - 1) as usize);
            if target <= source && source <= local.last_descendant {
                break;
            }
            target = local.parent;
        }
        target
    }

    fn place_indirect_auto_inits(&self, common: u32) -> Result<(), EmissionFailure> {
        let mut bypassed = cpp_try!(BitVector::filled(self.auto_init_local_count(), false));
        let mut any = false;
        for index in 0..self.auto_init_code_label_count() {
            let block = self.auto_init_code_label_block(index);
            let Some(mut node) = self.auto_init_label(block) else {
                continue;
            };
            while node != 0 && !bypassed.get((node - 1) as usize) {
                let local = self.auto_init_local((node - 1) as usize);
                if node <= common && common <= local.last_descendant {
                    break;
                }
                bypassed.set((node - 1) as usize, true);
                any = true;
                node = local.parent;
            }
        }
        if !any {
            return Ok(());
        }
        let first = self.builder_.tracking_layout_len();
        let entry = self.builder_.tracking_layout_block(0);
        let start = cpp_try!(self.new_block(BlockKind::Goto));
        cpp_try!(self.place(start));
        for i in 0..self.auto_init_local_count() {
            if !bypassed.get(i) {
                continue;
            }
            let (ty, storage, bytes, alignment) = self.auto_init_local_emission(i);
            cpp_try!(self.emit_auto_init(ty, storage, bytes, alignment));
        }
        cpp_try!(self.jump(entry));
        self.builder_.rotate_tracking_layout(0, first);
        Ok(())
    }

    #[inline(never)]
    pub(super) fn place_auto_init_edges(&self) -> Result<(), EmissionFailure> {
        struct Entry {
            block: BlockId,
            target: BlockId,
            first: u32,
            common: u32,
        }
        self.close_auto_init_scope(0);
        if self.auto_init_labels_empty() {
            return Ok(());
        }
        let mut entries = Vec::new();
        let mut indirect_scope = kNoId;
        for i in 0..self.auto_init_edge_count() {
            let edge = self.auto_init_edge(i);
            let instruction = edge.instruction as usize;
            let inst = self.auto_init_instruction(instruction);
            let mut redirect = |destination: Value| -> Result<Option<Value>, BadAlloc> {
                let target = destination.index;
                let Some(first) = self.auto_init_label(target) else {
                    return Ok(None);
                };
                let common = self.common_auto_init_scope(first, edge.from);
                if first == common {
                    return Ok(None);
                }
                let entry = cpp_try!(self.new_block(BlockKind::Goto));
                cpp_try!(vector::push(
                    &mut entries,
                    Entry {
                        block: entry,
                        target,
                        first,
                        common
                    }
                ));
                Ok(Some(Value::block(entry)))
            };
            if inst.op == Opcode::IndirectJump {
                indirect_scope = if indirect_scope == kNoId {
                    edge.from
                } else {
                    self.common_auto_init_scope(indirect_scope, edge.from)
                };
            } else if inst.op == Opcode::Jump {
                if let Some(value) = cpp_try!(redirect(inst.ops[0])) {
                    self.auto_init_set_inline(instruction, 0, value);
                }
            } else {
                if let Some(value) = cpp_try!(redirect(inst.ops[1])) {
                    self.auto_init_set_inline(instruction, 1, value);
                }
                if inst.op == Opcode::Branch {
                    if let Some(value) = cpp_try!(redirect(inst.ops[2])) {
                        self.auto_init_set_inline(instruction, 2, value);
                    }
                } else {
                    for i in (1..inst.extra_count).step_by(2) {
                        let operand = (inst.extra_first + i) as usize;
                        if let Some(value) = cpp_try!(redirect(self.auto_init_extra(operand))) {
                            self.auto_init_set_extra(operand, value);
                        }
                    }
                }
            }
        }
        let mut skipped = Vec::new();
        for entry in &entries {
            cpp_try!(self.place(entry.block));
            let mut node = entry.first;
            while node != entry.common {
                cpp_try!(vector::push(&mut skipped, node));
                node = self.auto_init_local((node - 1) as usize).parent;
            }
            for &node in skipped.iter().rev() {
                let (ty, storage, bytes, alignment) =
                    self.auto_init_local_emission((node - 1) as usize);
                cpp_try!(self.emit_auto_init(ty, storage, bytes, alignment));
            }
            skipped.clear();
            cpp_try!(self.jump(entry.target));
        }
        if indirect_scope != kNoId {
            cpp_try!(self.place_indirect_auto_inits(indirect_scope));
        }
        Ok(())
    }
}
