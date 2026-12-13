//! Translation of dev/src/lower/vtable_lowering.cpp: segment offsets,
//! slot anchors, entry adjustments, table symbols and thunk emission.
#![forbid(unsafe_code)]

use super::abi_encoder_h::AbiTarget;
use super::abi_mangle_h::*;
use super::entity_records_h::{BaseClass, ClassEntity};
use super::flat_map_h::FlatMapHash;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::FunctionLoweringScope;
use super::function_records_h::FunctionEntity;
use super::ir_symbol_model_h::*;
use super::lowir_builder_cpp::integer_literal;
use super::lowir_instruction_h::{Constant, Literal, SignatureId, SymbolId, kNoId};
use super::lowir_program_h::{DataItem, Global, JumpThunk, Signature, SymbolKind, SymbolMetadata};
use super::lowir_types_h::{
    DataItemKind, GlobalInit, Type as IrType, TypeKind as IrKind, ValueKind,
};
use super::member_pointer_representation_cpp::{AbiTableHeaderBytes, AbiWordType};
use super::pointer_map_h::PointerMap;
use super::program_lowering_cpp::BaseRouteFailure;
use super::program_lowering_h::*;
use super::semantic_graph_h::ScopeKind;
use super::semantic_types_h::{Access, Type as SemanticType, TypeKind as SemanticKind};
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::cxx_abi;
use super::token_kind_h::TokenKind;
use super::vtable_records_h::{SlotKind, VirtualBaseCount, VirtualBaseView, VtableGroup};
use crate::compat::{BadAlloc, byte_string::ByteString, decimal, node::Must as _, vector};
use std::ptr;

impl FlatMapHash<ThunkKey> for ThunkHash {
    fn hash(&self, key: &ThunkKey) -> u64 {
        (key.function as u64).wrapping_mul(0x9E3779B97F4A7C15)
            ^ key.adjustment as u64
            ^ ((key.vcall as u64) << 40)
            ^ (((key.variant as u64) << 1 | key.internal as u64) << 56)
            ^ (key.result_via as u64).wrapping_mul(31)
            ^ ((key.result_offset as u64) << 20)
    }
}

fn BaseClassOf(base: &BaseClass) -> &ClassEntity {
    base.base.get().must()
}

pub fn OnPrimaryChain(group: &VtableGroup, mut segment: u32) -> bool {
    let segments = group.segments_slice();
    while segment != 0 && segments[segment as usize].shared {
        segment = segments[segment as usize].parent;
    }
    segment == 0
}

pub(super) fn SingleInheritance(entity: &ClassEntity) -> bool {
    entity.bases.get().is_some_and(|base| {
        base.next.is_null()
            && !base.is_virtual.get()
            && base.access.get() == Access::Public
            && base.offset.get() == 0
    })
}

const kFlagWork: u32 = 1 << 16;

pub fn AddressItem(program: &ProgramHandle<'_>, symbol: SymbolId, addend: i64) -> DataItem {
    let mut item = DataItem {
        kind: DataItemKind::Scalar,
        r#type: IrType::scalar(IrKind::Void),
        constant: Constant {
            kind: ValueKind::None,
            float_kind: IrKind::Void,
            bits: Literal { low: 0, high: 0 },
        },
        address: 0,
        amount: 0,
    };
    item.kind = DataItemKind::Address;
    item.r#type = program.pointer_type();
    item.address = symbol;
    item.amount = addend;
    item
}

pub fn EntryItem(program: &ProgramHandle<'_>, target: SymbolId) -> DataItem {
    let mut item = if target != kNoId {
        AddressItem(program, target, 0)
    } else {
        ScalarItem(IrKind::Ptr, 0)
    };
    item.r#type = program.pointer_type();
    item
}

pub fn ScalarItem(kind: IrKind, value: u64) -> DataItem {
    let mut item = DataItem {
        kind: DataItemKind::Scalar,
        r#type: IrType::scalar(IrKind::Void),
        constant: Constant {
            kind: ValueKind::None,
            float_kind: IrKind::Void,
            bits: Literal { low: 0, high: 0 },
        },
        address: 0,
        amount: 0,
    };
    item.kind = DataItemKind::Scalar;
    item.r#type = IrType::scalar(kind);
    item.constant.kind = ValueKind::Integer;
    item.constant.float_kind = IrKind::Void;
    item.constant.bits = integer_literal(value as i64);
    item
}

impl ProgramLowering<'_> {
    pub fn instantiated_elsewhere(entity: &ClassEntity) -> bool {
        let mut cls = Some(entity);
        while let Some(current) = cls
            && let Some(templ) = current.templ.get()
        {
            if templ.explicit_instantiation.get() {
                return false;
            }
            if templ.extern_instantiation.get() {
                return true;
            }
            cls = current
                .base
                .owner
                .get()
                .filter(|owner| owner.kind == ScopeKind::Class)
                .and_then(|owner| owner.entity.get_as::<ClassEntity>());
        }
        false
    }

    pub fn emits_vtable(entity: &ClassEntity) -> bool {
        let key = entity
            .virtuals
            .get()
            .and_then(|virtuals| virtuals.key_function.get());
        key.is_none_or(|key| key.defined.get()) && !Self::instantiated_elsewhere(entity)
    }

    pub fn data_item(&self, item: &DataItem) -> Result<u32, BadAlloc> {
        crate::compat::cpp_try!(self.program_.push_data_item(*item));
        Ok(self.program_.data_items_len().wrapping_sub(1) as u32)
    }

    #[inline(never)]
    pub fn define_data(
        &self,
        symbol: SymbolId,
        first: u32,
        mut metadata: SymbolMetadata,
    ) -> Result<(), BadAlloc> {
        let mut global = Global {
            typed: false,
            r#type: IrType::scalar(IrKind::Void),
            init: GlobalInit::None,
            constant: Constant {
                kind: ValueKind::None,
                float_kind: IrKind::Void,
                bits: Literal { low: 0, high: 0 },
            },
            address: 0,
            addend: 0,
            first_item: 0,
            item_count: 0,
        };
        global.init = GlobalInit::Data;
        global.first_item = first;
        global.item_count = self.program_.data_items_len().wrapping_sub(first as usize) as u32;
        let entry = self.program_.symbol(symbol as usize);
        if entry.kind != SymbolKind::GlobalDefinition {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.counters_
                    .globals
                    .set(self.counters_.globals.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                {
                    let mut counter = self.counters_.globals.get();
                    counter.pre_increment();
                    self.counters_.globals.set(counter);
                }
            }
        }
        if super::lowir_program_h::is_global_kind(entry.kind) {
            self.program_.set_global(entry.detail as usize, global);
            self.program_
                .set_symbol_kind(symbol as usize, SymbolKind::GlobalDefinition);
        } else {
            crate::compat::cpp_try!(self.program_.declare_global(
                symbol,
                SymbolKind::GlobalDefinition,
                &global,
            ));
        }
        metadata.facts.storage = GSM_READONLY;
        if self.symbol_objects_.at(symbol as usize) != 0 {
            metadata.object = self.symbol_objects_.at(symbol as usize);
        }
        self.program_.set_symbol_metadata(symbol as usize, metadata);
        Ok(())
    }

    pub fn pure_virtual_symbol(&self) -> Result<SymbolId, SymbolFailure> {
        if self.pure_virtual_.get() != kNoId {
            return Ok(self.pure_virtual_.get());
        }
        let spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"__cxa_pure_virtual"));
        self.pure_virtual_.set(crate::compat::cpp_try!(
            self.new_symbol(spelling.as_bytes())
        ));
        drop(spelling);
        let handler = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 0,
            result: IrType::scalar(IrKind::Void),
            boundary: Default::default(),
        };
        let signature = crate::compat::cpp_try!(self.program_.add_signature(&handler));
        self.program_
            .set_signature_unwind(signature as usize, CUM_NO);
        self.program_
            .set_signature_returns(signature as usize, CRM_NORETURN);
        crate::compat::cpp_try!(self.program_.declare_function(
            self.pure_virtual_.get(),
            SymbolKind::FunctionDeclaration,
            signature,
        ));
        self.program_
            .set_symbol_role(self.pure_virtual_.get() as usize, SR_PURE_VIRTUAL);
        self.program_
            .set_symbol_binding(self.pure_virtual_.get() as usize, SBM_STRONG);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .declarations
                .set(self.counters_.declarations.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.declarations.get();
                counter.pre_increment();
                self.counters_.declarations.set(counter);
            }
        }
        Ok(self.pure_virtual_.get())
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn result_adjustment(
        &self,
        overrider: &'u FunctionEntity,
        introducer: &'u FunctionEntity,
        out: &mut ResultAdjustment<'u>,
        through: Option<&'u ClassEntity>,
    ) -> Result<bool, BaseRouteFailure> {
        let adjustment = crate::compat::cpp_try!(self.result_adjustment_for(
            overrider,
            introducer,
            through,
            |class| self.size_of(class.base.r#type.get().must(), 0),
            |from, to| self.base_route(from, to, 0),
        ));
        if let Some(adjustment) = adjustment {
            *out = adjustment;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn covariant_entry(
        &self,
        function: &'u FunctionEntity,
        kind: SlotKind,
        introducer: &'u FunctionEntity,
        through: &'u ClassEntity,
        result: &mut ResultAdjustment<'u>,
    ) -> Result<bool, BaseRouteFailure> {
        Ok(kind == SlotKind::Function
            && !ptr::eq(function, introducer)
            && crate::compat::cpp_try!(self.result_adjustment(
                function,
                introducer,
                result,
                Some(through),
            )))
    }

    pub fn entry_adjustment(
        &self,
        context: &TableContext<'u>,
        segment: u32,
        slot: u32,
    ) -> Result<ThisAdjustment, BaseRouteFailure> {
        let class = context.cls;
        let group = class.virtuals.get().must().group.get().must();
        let segments = group.segments_slice();
        let part = &segments[segment as usize];
        let entry = &group.entries_slice()[part.first_entry.wrapping_add(slot) as usize];
        let overrider_at = crate::compat::cpp_try!(self.context_at(context, entry.overrider));
        let part_cls = part.cls.get().must();
        crate::compat::cpp_try!(self.analyzer().virtual_slots(part_cls));
        let slots = part_cls.virtuals.get().must().vtable_slice();
        let declared = slots[slot as usize].function.get().must();
        let mut place = segment;
        let mut within = part.within;
        let mut unused = false;
        let anchor = crate::compat::cpp_try!(self.slot_anchor(context, segment, slot, &mut unused));
        if let Some(anchor) = anchor {
            let offset = crate::compat::cpp_try!(self.virtual_base_offset(context.cls, anchor));
            within = crate::compat::cpp_try!(self.group_segment(context.cls, offset, anchor));
            place = within;
        }
        if unused {
            return Ok(ThisAdjustment {
                offset: 0,
                vcall: 0,
                unused: true,
            });
        }
        let level_at = crate::compat::cpp_try!(self.context_at(context, place));
        let mut result: ResultAdjustment<'u> = crate::compat::zeroed::zeroed();
        let entry_fn = entry.function.get().must();
        if level_at == overrider_at
            && !(entry_fn.pure.get() || entry_fn.deleted.get())
            && !crate::compat::cpp_try!(self.covariant_entry(
                entry_fn,
                entry.kind,
                slots[slot as usize].adjusted.get().must(),
                part_cls,
                &mut result,
            ))
        {
            return Ok(ThisAdjustment {
                offset: 0,
                vcall: 0,
                unused: false,
            });
        }
        if within != 0 && segments[entry.overrider as usize].within != within {
            let offset =
                crate::compat::cpp_try!(self.context_at(context, within)).wrapping_sub(level_at);
            let vcall = crate::compat::cpp_try!(
                self.itanium_vcall_offset(segments[within as usize].cls.get().must(), declared)
            );
            return Ok(ThisAdjustment {
                offset,
                vcall,
                unused: false,
            });
        }
        Ok(ThisAdjustment {
            offset: overrider_at.wrapping_sub(level_at),
            vcall: 0,
            unused: false,
        })
    }

    pub fn slot_anchor(
        &self,
        context: &TableContext<'u>,
        segment: u32,
        slot: u32,
        unused: &mut bool,
    ) -> Result<Option<&'u ClassEntity>, BaseRouteFailure> {
        let class = context.cls;
        let group = class.virtuals.get().must().group.get().must();
        let part = &group.segments_slice()[segment as usize];
        let entry = &group.entries_slice()[part.first_entry.wrapping_add(slot) as usize];
        *unused = false;
        let mut chain = Vec::new();
        let mut link = Some(part.cls.get().must());
        while let Some(class) = link {
            let Some(virtuals) = class.virtuals.get() else {
                break;
            };
            if slot >= virtuals.vtable_size() {
                break;
            }
            crate::compat::cpp_try!(vector::push(&mut chain, class));
            link = virtuals.primary_base.get().map(BaseClassOf);
        }
        let depth = chain.len();
        if depth == 0 {
            return Ok(None);
        }
        let mut lost = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut lost, depth, 0u8));
        let mut place = crate::compat::cpp_try!(self.context_at(context, segment));
        for k in 1..depth {
            let previous = chain[k - 1];
            let primary = previous.virtuals.get().must().primary_base.get().must();
            if !primary.is_virtual.get() {
                continue;
            }
            let at = crate::compat::cpp_try!(self.virtual_base_offset(context.complete, chain[k]))
                as i64;
            lost[k] = u8::from(at != place);
            place = at;
        }
        let mut parent = depth - 1;
        for j in 0..depth {
            let class = chain[j];
            crate::compat::cpp_try!(self.analyzer().virtual_slots(class));
            let function = class.virtuals.get().must().vtable_slice()[slot as usize]
                .function
                .get()
                .must();
            if function.base.owner.ptr() == class.scope.ptr() {
                parent = j;
                break;
            }
            if j + 1 < depth && lost[j + 1] != 0 {
                *unused = true;
            }
        }
        let mut result: ResultAdjustment<'u> = crate::compat::zeroed::zeroed();
        let function = entry.function.get().must();
        let part_cls = part.cls.get().must();
        if !(function.pure.get() || function.deleted.get()) && entry.kind == SlotKind::Function && {
            crate::compat::cpp_try!(self.analyzer().virtual_slots(part_cls));
            let adjusted = part_cls.virtuals.get().must().vtable_slice()[slot as usize]
                .adjusted
                .get()
                .must();
            !ptr::eq(function, adjusted)
                && crate::compat::cpp_try!(self.result_adjustment(
                    function,
                    adjusted,
                    &mut result,
                    Some(part_cls),
                ))
        } {
            let class = chain[parent];
            if function.base.owner.ptr() == class.scope.ptr() && parent + 1 < depth {
                parent += 1;
            }
            while parent + 1 < depth
                && crate::compat::cpp_try!(self.own_entry_thunk(chain[parent], slot))
            {
                if lost[parent + 1] != 0 {
                    *unused = true;
                }
                parent += 1;
            }
        }
        let mut anchor = None;
        for k in 1..=parent {
            let previous = chain[k - 1];
            let primary = previous.virtuals.get().must().primary_base.get().must();
            if primary.is_virtual.get() {
                anchor = Some(chain[k]);
            }
        }
        Ok(anchor)
    }

    pub fn construction_adjustment(
        &self,
        context: &TableContext<'u>,
        segment: u32,
        slot: u32,
    ) -> Result<ThisAdjustment, BaseRouteFailure> {
        let group = context.cls.virtuals.get().must().group.get().must();
        let part = group.segments_slice()[segment as usize];
        if group.entries_slice()[part.first_entry.wrapping_add(slot) as usize].kind
            != SlotKind::Function
        {
            return Ok(ThisAdjustment {
                offset: 0,
                vcall: 0,
                unused: true,
            });
        }
        if part.shared {
            self.entry_adjustment(context, segment, slot)
        } else {
            self.entry_adjustment(
                &TableContext {
                    complete: context.cls,
                    cls: context.cls,
                    offset: 0,
                    construction: false,
                },
                segment,
                slot,
            )
        }
    }

    pub fn own_entry_thunk(
        &self,
        cls: &'u ClassEntity,
        slot: u32,
    ) -> Result<bool, BaseRouteFailure> {
        crate::compat::cpp_try!(self.analyzer().virtual_slots(cls));
        let virtuals = cls.virtuals.get().must();
        let slots = virtuals.vtable_slice();
        let group = virtuals.group.get();
        let function = if let Some(group) = group {
            group.entries_slice()[slot as usize].function.get().must()
        } else {
            slots[slot as usize].function.get().must()
        };
        let kind = if let Some(group) = group {
            group.entries_slice()[slot as usize].kind
        } else {
            slots[slot as usize].kind
        };
        if function.pure.get() || function.deleted.get() {
            return Ok(false);
        }
        let mut result: ResultAdjustment<'u> = crate::compat::zeroed::zeroed();
        if crate::compat::cpp_try!(self.covariant_entry(
            function,
            kind,
            slots[slot as usize].adjusted.get().must(),
            cls,
            &mut result,
        )) {
            return Ok(true);
        }
        if group.is_none() {
            return Ok(false);
        }
        let adjustment = crate::compat::cpp_try!(self.entry_adjustment(
            &TableContext {
                complete: cls,
                cls,
                offset: 0,
                construction: false,
            },
            0,
            slot,
        ));
        Ok(adjustment.offset != 0 || adjustment.vcall != 0)
    }

    #[inline(never)]
    pub fn segment_offsets(&self, entity: &'u ClassEntity) -> Result<usize, BaseRouteFailure> {
        let found = self.offset_tables_.find(ptr::from_ref(entity).cast());
        if found != PointerMap::kMissing {
            return Ok(found as usize);
        }
        crate::compat::cpp_try!(self.size_of(entity.base.r#type.get().must(), 0));
        let group = entity.virtuals.get().must().group.get().must();
        let segments = group.segments_slice();
        let first = self.segment_offsets_.len() as u32;
        crate::compat::cpp_try!(self.segment_offsets_.push(0));
        for (idx, segment) in segments.iter().enumerate().skip(1) {
            let parent = if segment.within == idx as u32 {
                0u64
            } else {
                self.segment_offsets_
                    .at(first.wrapping_add(segment.parent) as usize)
            };
            crate::compat::cpp_try!(
                self.segment_offsets_
                    .push(parent.wrapping_add(segment.base.get().must().offset.get()),)
            );
        }
        crate::compat::cpp_try!(self.offset_tables_.set(ptr::from_ref(entity).cast(), first));
        Ok(first as usize)
    }

    pub fn class_object(
        &self,
        entity: &'u ClassEntity,
        kind: AbiTargetKind,
    ) -> Result<ByteString, SymbolFailure> {
        let target = AbiTarget {
            kind,
            node: crate::compat::cpp_try!(self.abi_type(entity.base.r#type.get().must())),
            ..Default::default()
        };
        let mut out = ByteString::new();
        crate::compat::cpp_try!(
            self.abi_graph_
                .encode_with(&self.encoder_, &target, &mut out)
        );
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .mangled_names
                .set(self.counters_.mangled_names.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.mangled_names.get();
                counter.pre_increment();
                self.counters_.mangled_names.set(counter);
            }
        }
        Ok(out)
    }

    pub fn inheritance_flags(&self, entity: &'u ClassEntity) -> Result<u32, BadAlloc> {
        self.flag_marks_.clear();
        let (mut flags, mut work) = (0, 0u32);
        crate::compat::cpp_try!(self.flag_stack_.assign(1, entity));
        while let Some(cls) = self.flag_stack_.pop() {
            let mut base = cls.bases.get();
            while let Some(current) = base {
                work = work.wrapping_add(1);
                if work > kFlagWork {
                    return Ok(1);
                }
                let next = BaseClassOf(current);
                let next_key = ptr::from_ref(next).cast();
                let found = self.flag_marks_.find(next_key);
                let seen = if found == PointerMap::kMissing {
                    0
                } else {
                    found
                };
                if current.is_virtual.get() {
                    flags |= if seen & 1 != 0 { 1 } else { 0 };
                    if seen & 2 != 0 {
                        flags |= 2;
                        base = current.next.get();
                        continue;
                    }
                    crate::compat::cpp_try!(self.flag_marks_.set(next_key, seen | 2));
                } else {
                    flags |= if seen != 0 { 1 } else { 0 };
                    crate::compat::cpp_try!(self.flag_marks_.set(next_key, seen | 1));
                }
                crate::compat::cpp_try!(self.flag_stack_.push(next));
                base = current.next.get();
            }
        }
        Ok(flags)
    }

    pub fn class_global(
        &self,
        entity: &'u ClassEntity,
        kind: AbiTargetKind,
        prefix: &[u8],
        internal_data: bool,
    ) -> Result<SymbolId, SymbolFailure> {
        let object = crate::compat::cpp_try!(self.class_object(entity, kind));
        let internal = internal_data
            || crate::compat::cpp_try!(self.entity_locality(&entity.base)) != Locality::External;
        let mut spelling = crate::compat::cpp_try!(ByteString::from_bytes(prefix));
        if internal && entity.base.owner.get().must().kind != ScopeKind::Namespace {
            let mut text = crate::compat::cpp_try!(self.class_object(entity, ABI_TARGET_TYPE));
            crate::compat::cpp_try!(text.insert_prefix(b"type_"));
            crate::compat::cpp_try!(spelling.append(text.as_bytes()));
        } else if kind == ABI_TARGET_VTABLE {
            let mut text = crate::compat::cpp_try!(self.class_spelling(entity));
            crate::compat::cpp_try!(text.append(b"__vtable"));
            spelling = text;
        } else {
            if kind == ABI_TARGET_TYPEINFO_NAME {
                crate::compat::cpp_try!(spelling.append(b"_"));
            }
            crate::compat::cpp_try!(spelling.append(if entity.key.get() == TokenKind::KW_CLASS {
                b"class_"
            } else if entity.key.get() == TokenKind::KW_UNION {
                b"union_"
            } else {
                b"struct_"
            }));
            let name = crate::compat::cpp_try!(self.class_spelling(entity));
            crate::compat::cpp_try!(spelling.append(name.as_bytes()));
        }
        let symbol = if internal {
            let s = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
            {
                let stored = crate::compat::cpp_try!(self.local_object(object.as_bytes(), false));
                self.symbol_objects_.set_at(s as usize, stored);
            }
            s
        } else {
            crate::compat::cpp_try!(self.external_symbol(object.as_bytes(), spelling.as_bytes()))
        };
        if self.program_.symbol(symbol as usize).kind == SymbolKind::Unresolved {
            let mut pending = PendingDeclaration {
                symbol: 0,
                function: false,
                variant: EntryVariant::Complete,
                signature: 0,
                typed: false,
                r#type: IrType::scalar(IrKind::Void),
                metadata: SymbolMetadata::default(),
                defined_here: false,
            };
            pending.symbol = symbol;
            pending.function = false;
            pending.typed = false;
            pending.metadata.facts.binding = if internal { SBM_INTERNAL } else { SBM_STRONG };
            if !internal {
                pending.metadata.facts.visibility = self.class_visibility(entity, false);
            }
            if self.symbol_objects_.at(symbol as usize) != 0 {
                pending.metadata.object = self.symbol_objects_.at(symbol as usize);
            }
            crate::compat::cpp_try!(self.set_pending(symbol, &pending, None));
        }
        Ok(symbol)
    }

    pub fn vtable_symbol(&self, entity: &'u ClassEntity) -> Result<SymbolId, SymbolFailure> {
        let found = self.vtables_.find(ptr::from_ref(entity).cast());
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        let symbol = crate::compat::cpp_try!(self.class_global(
            entity,
            ABI_TARGET_VTABLE,
            b"__vtable_",
            false,
        ));
        crate::compat::cpp_try!(self.vtables_.set(ptr::from_ref(entity).cast(), symbol));
        if self.program_.symbol(symbol as usize).kind == SymbolKind::Unresolved
            && ProgramLowering::emits_vtable(entity)
        {
            crate::compat::cpp_try!(self.define_vtable(entity));
        }
        Ok(symbol)
    }

    pub fn local_type_information(&self, ty: &'u SemanticType) -> bool {
        if !self.host_objects_.get() {
            return false;
        }
        let mut ty = ty.canonical_type().unqualified_type();
        loop {
            if ty.kind == SemanticKind::MemberPointer {
                let owner = ty.owner_type().must().unqualified_type().class_entity();
                if owner.is_some_and(|owner| !owner.complete.get()) {
                    return true;
                }
            } else if ty.kind == SemanticKind::Class {
                return !ty.class_entity().must().complete.get();
            } else if ty.kind != SemanticKind::Pointer {
                return false;
            }
            ty = ty.element_type().must().unqualified_type();
        }
    }

    pub fn local_class_information(&self, entity: &'u ClassEntity) -> bool {
        self.host_objects_.get() && !entity.complete.get()
    }

    #[inline(never)]
    pub fn typeinfo_symbol(
        &self,
        entity: &'u ClassEntity,
        derived: bool,
    ) -> Result<SymbolId, SymbolFailure> {
        let found = self.typeinfos_.find(ptr::from_ref(entity).cast());
        let mut symbol = found;
        if found == PointerMap::kMissing {
            symbol = crate::compat::cpp_try!(self.class_global(
                entity,
                ABI_TARGET_TYPEINFO,
                b"__rtti_",
                self.local_class_information(entity),
            ));
            crate::compat::cpp_try!(self.typeinfos_.set(ptr::from_ref(entity).cast(), symbol));
        }
        if self.program_.symbol(symbol as usize).kind == SymbolKind::Unresolved
            && (!entity.polymorphic.get()
                || (derived && !ProgramLowering::instantiated_elsewhere(entity))
                || ProgramLowering::emits_vtable(entity))
        {
            crate::compat::cpp_try!(self.define_typeinfo(entity, symbol));
        }
        Ok(symbol)
    }

    pub fn typeinfo_name(&self, entity: &'u ClassEntity) -> Result<SymbolId, SymbolFailure> {
        let found = self.typeinfo_names_.find(ptr::from_ref(entity).cast());
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        let symbol = crate::compat::cpp_try!(self.class_global(
            entity,
            ABI_TARGET_TYPEINFO_NAME,
            b"__typeinfo_name_",
            false,
        ));
        crate::compat::cpp_try!(
            self.typeinfo_names_
                .set(ptr::from_ref(entity).cast(), symbol)
        );
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            return Ok(symbol);
        }
        let mut name = crate::compat::cpp_try!(self.class_object(entity, ABI_TARGET_TYPE));
        let prefix = if self.object_mode_.get()
            && crate::compat::cpp_try!(self.private_entity_name(&entity.base))
        {
            b"*" as &[u8]
        } else {
            b""
        };
        crate::compat::cpp_try!(name.insert_prefix(prefix));
        let first = self.program_.data_items_len() as u32;
        for &c in name.as_bytes() {
            crate::compat::cpp_try!(self.data_item(&ScalarItem(IrKind::I8, u64::from(c))));
        }
        crate::compat::cpp_try!(self.data_item(&ScalarItem(IrKind::I8, 0)));
        let mut metadata = SymbolMetadata::default();
        metadata.facts.binding =
            if crate::compat::cpp_try!(self.entity_locality(&entity.base)) != Locality::External {
                SBM_INTERNAL
            } else {
                SBM_WEAK
            };
        if metadata.facts.binding != SBM_INTERNAL {
            metadata.facts.visibility = self.class_visibility(entity, true);
        }
        crate::compat::cpp_try!(self.define_data(symbol, first, metadata));
        Ok(symbol)
    }

    pub fn define_typeinfo(
        &self,
        entity: &'u ClassEntity,
        symbol: SymbolId,
    ) -> Result<(), SymbolFailure> {
        if entity.complete.get() {
            crate::compat::cpp_try!(self.size_of(entity.base.r#type.get().must(), 0));
        }
        let single = SingleInheritance(entity);
        let kind = crate::compat::cpp_try!(self.rtti_vtable(if entity.bases.is_null() {
            TypeInfoKind::Class
        } else if single {
            TypeInfoKind::SingleInheritance
        } else {
            TypeInfoKind::MultipleInheritance
        }));
        let name = crate::compat::cpp_try!(self.typeinfo_name(entity));
        let mut bases = Vec::new();
        let mut base = entity.bases.get();
        while let Some(current) = base {
            let id = crate::compat::cpp_try!(self.typeinfo_symbol(BaseClassOf(current), true));
            crate::compat::cpp_try!(vector::push(&mut bases, id));
            base = current.next.get();
        }
        let first = crate::compat::cpp_try!(self.data_item(&AddressItem(
            &self.program_,
            kind,
            i64::from(AbiTableHeaderBytes(self.program_.target())),
        )));
        crate::compat::cpp_try!(self.data_item(&AddressItem(&self.program_, name, 0)));
        if single {
            crate::compat::cpp_try!(self.data_item(&AddressItem(&self.program_, bases[0], 0)));
        } else if !entity.bases.is_null() {
            let flags = crate::compat::cpp_try!(self.inheritance_flags(entity));
            crate::compat::cpp_try!(self.data_item(&ScalarItem(IrKind::I32, u64::from(flags))));
            crate::compat::cpp_try!(self.data_item(&ScalarItem(IrKind::I32, bases.len() as u64)));
            let mut index = 0;
            let mut base = entity.bases.get();
            while let Some(current) = base {
                crate::compat::cpp_try!(self.data_item(&AddressItem(
                    &self.program_,
                    bases[index],
                    0,
                )));
                let flags = if current.access.get() == Access::Public {
                    2
                } else {
                    0
                } | if current.is_virtual.get() { 1 } else { 0 };
                let offset = if current.is_virtual.get() {
                    crate::compat::cpp_try!(
                        self.vbase_row_offset(entity, Some(BaseClassOf(current)))
                    ) as u64
                } else {
                    current.offset.get()
                };
                crate::compat::cpp_try!(self.data_item(&ScalarItem(
                    AbiWordType(self.program_.target()).kind(),
                    (offset << 8) | flags,
                )));
                base = current.next.get();
                index += 1;
            }
        }
        let mut metadata = SymbolMetadata::default();
        metadata.facts.binding = if self.local_class_information(entity)
            || crate::compat::cpp_try!(self.entity_locality(&entity.base)) != Locality::External
        {
            SBM_INTERNAL
        } else {
            SBM_WEAK
        };
        if metadata.facts.binding != SBM_INTERNAL {
            metadata.facts.visibility = self.class_visibility(entity, true);
        }
        crate::compat::cpp_try!(self.define_data(symbol, first, metadata));
        Ok(())
    }

    pub fn argument_signature(
        &self,
        function: &'u FunctionEntity,
    ) -> Result<SignatureId, SymbolFailure> {
        let signature = crate::compat::cpp_try!(self.function_signature(
            function,
            false,
            EntryVariant::Complete,
        ));
        let boundary = self.program_.signature(signature as usize);
        for i in 0..boundary.parameter_count {
            let name = crate::compat::cpp_try!(self.argument_name(i));
            self.program_
                .set_parameter_name(boundary.first_parameter.wrapping_add(i) as usize, name);
        }
        Ok(signature)
    }

    #[inline(never)]
    pub fn virtual_call_signature(
        &self,
        function: &'u FunctionEntity,
    ) -> Result<SignatureId, SymbolFailure> {
        let known = self
            .virtual_signatures_
            .find(ptr::from_ref(function).cast());
        if known != PointerMap::kMissing {
            return Ok(known);
        }
        let signature = crate::compat::cpp_try!(self.argument_signature(function));
        crate::compat::cpp_try!(
            self.virtual_signatures_
                .set(ptr::from_ref(function).cast(), signature)
        );
        Ok(signature)
    }

    pub fn define_vtable(&self, entity: &'u ClassEntity) -> Result<(), SymbolFailure> {
        let symbol = self.vtables_.find(ptr::from_ref(entity).cast());
        let mut targets = Vec::new();
        let size = entity.virtuals.get().must().vtable_size();
        crate::compat::cpp_try!(vector::reserve(&mut targets, size.wrapping_add(1) as usize));
        let info = crate::compat::cpp_try!(self.typeinfo_symbol(entity, false));
        crate::compat::cpp_try!(vector::push(&mut targets, info));
        let key = entity.virtuals.get().must().key_function.get();
        let mut metadata = SymbolMetadata::default();
        metadata.facts.binding =
            if crate::compat::cpp_try!(self.entity_locality(&entity.base)) != Locality::External {
                SBM_INTERNAL
            } else if key.is_some_and(|key| !key.is_inline.get()) {
                SBM_STRONG
            } else {
                SBM_WEAK
            };
        if metadata.facts.binding != SBM_INTERNAL {
            metadata.facts.visibility = self.class_visibility(entity, true);
        }
        crate::compat::cpp_try!(self.analyzer().virtual_slots(entity));
        let virtuals = entity.virtuals.get().must();
        let slots = virtuals.vtable_slice();
        let own_group = virtuals.group.get();
        for i in 0..size {
            let target = if let Some(own_group) = own_group {
                let entry = &own_group.entries_slice()[i as usize];
                let adjustment = crate::compat::cpp_try!(self.entry_adjustment(
                    &TableContext {
                        complete: entity,
                        cls: entity,
                        offset: 0,
                        construction: false,
                    },
                    0,
                    i,
                ));
                crate::compat::cpp_try!(self.table_entry(
                    entry.function.get().must(),
                    entry.kind,
                    adjustment,
                    (
                        metadata.facts.binding.0,
                        slots[i as usize].adjusted.get().must()
                    ),
                    entity,
                    false,
                ))
            } else {
                let slot = &slots[i as usize];
                crate::compat::cpp_try!(self.table_entry(
                    slot.function.get().must(),
                    slot.kind,
                    ThisAdjustment {
                        offset: 0,
                        vcall: 0,
                        unused: false,
                    },
                    (metadata.facts.binding.0, slot.adjusted.get().must()),
                    entity,
                    false,
                ))
            };
            crate::compat::cpp_try!(vector::push(&mut targets, target));
        }
        let one_object = self.object_mode_.get() && own_group.is_some();
        let primary_slots = targets.len();
        if one_object {
            crate::compat::cpp_try!(self.group_targets(
                entity,
                metadata.facts.binding.0,
                &mut targets,
            ));
        }
        let first = self.program_.data_items_len() as u32;
        crate::compat::cpp_try!(self.table_rows(
            &TableContext {
                complete: entity,
                cls: entity,
                offset: 0,
                construction: false,
            },
            0,
        ));
        crate::compat::cpp_try!(
            self.data_item(&ScalarItem(AbiWordType(self.program_.target()).kind(), 0))
        );
        for (i, target) in targets.iter().take(primary_slots).enumerate() {
            crate::compat::cpp_try!(self.data_item(&if i == 0 {
                AddressItem(&self.program_, *target, 0)
            } else {
                EntryItem(&self.program_, *target)
            }));
        }
        if one_object {
            crate::compat::cpp_try!(self.group_items(entity, &targets[primary_slots..]));
            crate::compat::cpp_try!(self.define_data(symbol, first, metadata));
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.counters_
                    .vtables
                    .set(self.counters_.vtables.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                {
                    let mut counter = self.counters_.vtables.get();
                    counter.pre_increment();
                    self.counters_.vtables.set(counter);
                }
            }
        } else {
            crate::compat::cpp_try!(self.define_data(symbol, first, metadata));
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.counters_
                    .vtables
                    .set(self.counters_.vtables.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                {
                    let mut counter = self.counters_.vtables.get();
                    counter.pre_increment();
                    self.counters_.vtables.set(counter);
                }
            }
            if own_group.is_some() {
                crate::compat::cpp_try!(self.define_views(entity, metadata.facts.binding.0));
            }
        }
        crate::compat::cpp_try!(self.maybe_define_fundamental_rtti(
            entity,
            symbol,
            metadata.facts.visibility,
        ));
        if VirtualBaseCount(entity) != 0 {
            crate::compat::cpp_try!(self.vtt_symbol(entity));
        }
        let mut base = if own_group.is_some() && !self.host_objects_.get() {
            entity.bases.get()
        } else {
            None
        };
        while let Some(current) = base {
            crate::compat::cpp_try!(self.class_table(Some(BaseClassOf(current))));
            base = current.next.get();
        }
        Ok(())
    }

    #[inline(never)]
    pub fn table_entry(
        &self,
        function: &'u FunctionEntity,
        kind: SlotKind,
        adjustment: ThisAdjustment,
        (binding, introducer): (u8, &'u FunctionEntity),
        through: &'u ClassEntity,
        strong: bool,
    ) -> Result<SymbolId, SymbolFailure> {
        if adjustment.unused {
            return Ok(kNoId);
        }
        if function.pure.get() || function.deleted.get() {
            return self.pure_virtual_symbol();
        }
        let mut result: ResultAdjustment<'u> = crate::compat::zeroed::zeroed();
        let covariant = crate::compat::cpp_try!(self.covariant_entry(
            function,
            kind,
            introducer,
            through,
            &mut result,
        ));
        if kind == SlotKind::CompleteDestructor {
            crate::compat::cpp_try!(self.demand_vtable_entries(function));
        } else if kind == SlotKind::Function {
            crate::compat::cpp_try!(self.demand(function, EntryVariant::Complete));
        }
        let variant = if kind == SlotKind::DeletingDestructor {
            EntryVariant::Deleting
        } else {
            EntryVariant::Complete
        };
        if adjustment.offset != 0 || adjustment.vcall != 0 || covariant {
            return self.thunk_symbol(
                function,
                variant,
                adjustment,
                binding,
                if covariant { Some(&result) } else { None },
                strong,
            );
        }
        self.entry_symbol(function, variant)
    }

    pub fn view_targets(
        &self,
        entity: &'u ClassEntity,
        segment: u32,
        binding: u8,
        targets: &mut Vec<SymbolId>,
    ) -> Result<(), SymbolFailure> {
        let group = entity.virtuals.get().must().group.get().must();
        let part = &group.segments_slice()[segment as usize];
        let part_cls = part.cls.get().must();
        crate::compat::cpp_try!(self.analyzer().virtual_slots(part_cls));
        let part_virtuals = part_cls.virtuals.get().must();
        let own = part_virtuals.vtable_slice();
        let entries = group.entries_slice();
        for slot in 0..part_virtuals.vtable_size() {
            let entry = &entries[part.first_entry.wrapping_add(slot) as usize];
            let adjustment = crate::compat::cpp_try!(self.entry_adjustment(
                &TableContext {
                    complete: entity,
                    cls: entity,
                    offset: 0,
                    construction: false,
                },
                segment,
                slot,
            ));
            let target = crate::compat::cpp_try!(self.table_entry(
                entry.function.get().must(),
                entry.kind,
                adjustment,
                (binding, own[slot as usize].adjusted.get().must()),
                part_cls,
                false,
            ));
            crate::compat::cpp_try!(vector::push(targets, target));
        }
        Ok(())
    }

    pub fn view_items<'t>(
        &self,
        entity: &'u ClassEntity,
        segment: u32,
        targets: &'t [SymbolId],
    ) -> Result<&'t [SymbolId], SymbolFailure> {
        let group = entity.virtuals.get().must().group.get().must();
        let offsets = crate::compat::cpp_try!(self.segment_offsets(entity));
        let part = group.segments_slice()[segment as usize];
        crate::compat::cpp_try!(self.table_rows(
            &TableContext {
                complete: entity,
                cls: entity,
                offset: 0,
                construction: false,
            },
            segment,
        ));
        let seg_offset = self.segment_offsets_.at(offsets + segment as usize);
        crate::compat::cpp_try!(self.data_item(&ScalarItem(
            AbiWordType(self.program_.target()).kind(),
            (seg_offset as i64).wrapping_neg() as u64,
        )));
        let info = crate::compat::cpp_try!(self.typeinfo_symbol(entity, false));
        crate::compat::cpp_try!(self.data_item(&AddressItem(&self.program_, info, 0)));
        let count = part.cls.get().must().virtuals.get().must().vtable_size() as usize;
        for &target in &targets[..count] {
            crate::compat::cpp_try!(self.data_item(&EntryItem(&self.program_, target)));
        }
        Ok(&targets[count..])
    }

    pub fn group_targets(
        &self,
        entity: &'u ClassEntity,
        binding: u8,
        targets: &mut Vec<SymbolId>,
    ) -> Result<(), SymbolFailure> {
        let group = entity.virtuals.get().must().group.get().must();
        let segments = group.segments_slice();
        for i in 1..(segments.len() as u32) {
            if !segments[i as usize].shared {
                crate::compat::cpp_try!(self.view_targets(entity, i, binding, targets));
            }
        }
        Ok(())
    }

    pub fn group_items(
        &self,
        entity: &'u ClassEntity,
        mut targets: &[SymbolId],
    ) -> Result<(), SymbolFailure> {
        let group = entity.virtuals.get().must().group.get().must();
        let segments = group.segments_slice();
        for i in 1..(segments.len() as u32) {
            if !segments[i as usize].shared {
                targets = crate::compat::cpp_try!(self.view_items(entity, i, targets));
            }
        }
        Ok(())
    }

    pub fn define_views(&self, entity: &'u ClassEntity, binding: u8) -> Result<(), SymbolFailure> {
        let group = entity.virtuals.get().must().group.get().must();
        let segments = group.segments_slice();
        let offsets = crate::compat::cpp_try!(self.segment_offsets(entity));
        let first_symbol = self.view_symbols_.len() as u32;
        let root = self.vtables_.find(ptr::from_ref(entity).cast());
        crate::compat::cpp_try!(self.view_symbols_.push(root));
        for i in 1..(segments.len() as u32) {
            let segment = &segments[i as usize];
            if segment.shared {
                crate::compat::cpp_try!(self.view_symbols_.push(kNoId));
                continue;
            }
            let base = crate::compat::cpp_try!(self.class_spelling(segment.cls.get().must()));
            let number = crate::compat::cpp_try!(decimal::unsigned(
                self.segment_offsets_.at(offsets + i as usize),
            ));
            let mut spelling = crate::compat::cpp_try!(self.class_spelling(entity));
            crate::compat::cpp_try!(spelling.append(b"____view__"));
            crate::compat::cpp_try!(spelling.append(base.as_bytes()));
            crate::compat::cpp_try!(spelling.append(b"__"));
            crate::compat::cpp_try!(spelling.append(number.as_bytes()));
            crate::compat::cpp_try!(spelling.append(b"__vtable"));
            let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
            crate::compat::cpp_try!(self.view_symbols_.push(symbol));
            drop(spelling);
            drop(number);
        }
        crate::compat::cpp_try!(
            self.view_tables_
                .set(ptr::from_ref(entity).cast(), first_symbol)
        );
        let mut targets = Vec::new();
        for i in 1..(segments.len() as u32) {
            if segments[i as usize].shared {
                continue;
            }
            targets.clear();
            crate::compat::cpp_try!(self.view_targets(entity, i, binding, &mut targets));
            let first = self.program_.data_items_len() as u32;
            crate::compat::cpp_try!(self.view_items(entity, i, &targets));
            let mut metadata = SymbolMetadata::default();
            metadata.facts.binding = SBM_INTERNAL;
            crate::compat::cpp_try!(self.define_data(
                self.view_symbols_.at(first_symbol.wrapping_add(i) as usize),
                first,
                metadata,
            ));
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.counters_
                    .vtables
                    .set(self.counters_.vtables.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                {
                    let mut counter = self.counters_.vtables.get();
                    counter.pre_increment();
                    self.counters_.vtables.set(counter);
                }
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub fn table_address(
        &self,
        entity: &'u ClassEntity,
        mut segment: u32,
    ) -> Result<TableAddress, SymbolFailure> {
        let group = entity.virtuals.get().must().group.get();
        if let Some(group) = group {
            let segments = group.segments_slice();
            while segment != 0 && segments[segment as usize].shared {
                segment = segments[segment as usize].parent;
            }
        }
        let table = crate::compat::cpp_try!(self.vtable_symbol(entity));
        let rows = |i| self.row_count(group, i).map(u64::from);
        let target = self.program_.target();
        let header = u64::from(AbiTableHeaderBytes(target));
        let word = u64::from(cxx_abi(target).word_bytes);
        if segment == 0 {
            return Ok(TableAddress {
                symbol: table,
                addend: (header + word * crate::compat::cpp_try!(rows(0))) as i64,
            });
        }
        let entity_key = ptr::from_ref(entity).cast();
        let views = self.view_tables_.find(entity_key);
        if views != PointerMap::kMissing {
            return Ok(TableAddress {
                symbol: self.view_symbols_.at(views.wrapping_add(segment) as usize),
                addend: (header + word * crate::compat::cpp_try!(rows(segment))) as i64,
            });
        }
        let known = self.external_groups_.find(entity_key);
        if known != PointerMap::kMissing {
            return Ok(TableAddress {
                symbol: table,
                addend: self
                    .external_points_
                    .at(known.wrapping_add(segment) as usize) as i64,
            });
        }
        let first = self.external_points_.len() as u32;
        let mut position = (2u64
            + crate::compat::cpp_try!(rows(0))
            + u64::from(entity.virtuals.get().must().vtable_size()))
        .wrapping_mul(word);
        let point = header + word * crate::compat::cpp_try!(rows(0));
        crate::compat::cpp_try!(self.external_points_.push(point));
        let segments = group.must().segments_slice();
        for i in 1..(segments.len() as u32) {
            let part = segments[i as usize];
            let own = if part.shared {
                0
            } else {
                crate::compat::cpp_try!(rows(i))
            };
            crate::compat::cpp_try!(self.external_points_.push(if part.shared {
                0
            } else {
                position.wrapping_add(word * own).wrapping_add(header)
            }));
            if !part.shared {
                position = position.wrapping_add(
                    (2u64
                        + own
                        + u64::from(part.cls.get().must().virtuals.get().must().vtable_size()))
                    .wrapping_mul(word),
                );
            }
        }
        crate::compat::cpp_try!(self.external_groups_.set(entity_key, first));
        Ok(TableAddress {
            symbol: table,
            addend: self
                .external_points_
                .at(first.wrapping_add(segment) as usize) as i64,
        })
    }

    pub fn thunk_symbol(
        &self,
        function: &'u FunctionEntity,
        variant: EntryVariant,
        adjustment: ThisAdjustment,
        binding: u8,
        result: Option<&ResultAdjustment<'u>>,
        strong: bool,
    ) -> Result<SymbolId, SymbolFailure> {
        let internal = binding == SBM_INTERNAL.0;
        let key = ThunkKey {
            function,
            adjustment: adjustment.offset,
            vcall: adjustment.vcall,
            variant,
            internal,
            result_from: result
                .and_then(|r| r.from)
                .map_or(ptr::null(), ptr::from_ref),
            result_via: result
                .and_then(|r| r.via)
                .map_or(ptr::null(), ptr::from_ref),
            result_offset: result.map_or(0, |r| r.offset),
        };
        let known = self.thunk_symbols_.find(&key);
        if let Some(known) = known {
            let at = known as usize;
            if strong && !internal {
                {
                    let mut updated = self.thunks_.at(at);
                    updated.strong = true;
                    self.thunks_.set_at(at, updated);
                }
                let symbol = self.thunks_.at(at).symbol;
                if self.program_.symbol(symbol as usize).kind == SymbolKind::FunctionDefinition {
                    self.program_
                        .set_symbol_binding(symbol as usize, SBM_STRONG);
                }
            }
            return Ok(self.thunks_.at(at).symbol);
        }
        let mut target = AbiTarget {
            kind: ABI_TARGET_THUNK,
            node: crate::compat::cpp_try!(self.function_encoding(function, variant)),
            ..Default::default()
        };
        target.this_adjustment.offset = adjustment.offset;
        target.this_adjustment.is_virtual = adjustment.vcall != 0;
        target.this_adjustment.vcall_offset = adjustment.vcall;
        let mut vbase_offset = 0;
        if let Some(result) = result {
            target.has_result_adjustment = true;
            target.result_adjustment.offset = result.offset;
            target.result_adjustment.is_virtual = result.via.is_some();
            if let Some(via) = result.via {
                vbase_offset = crate::compat::cpp_try!(
                    self.itanium_vbase_offset_offset(result.from.must(), via)
                );
                target.result_adjustment.vcall_offset = vbase_offset;
            }
        }
        let mut object = ByteString::new();
        crate::compat::cpp_try!(
            self.abi_graph_
                .encode_with(&self.encoder_, &target, &mut object)
        );
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .mangled_names
                .set(self.counters_.mangled_names.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.mangled_names.get();
                counter.pre_increment();
                self.counters_.mangled_names.set(counter);
            }
        }
        let entry = crate::compat::cpp_try!(self.entry_symbol(function, variant));
        let magnitude = |value: i64| {
            decimal::unsigned(if value < 0 {
                value.wrapping_neg() as u64
            } else {
                value as u64
            })
        };
        let returned = result.map_or(0, |r| r.offset);
        let returned_number = crate::compat::cpp_try!(magnitude(returned));
        let adjustment_number = crate::compat::cpp_try!(magnitude(adjustment.offset));
        let name = self.program_.symbol(entry as usize).name;
        let mut spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"_"));
        crate::compat::cpp_try!(self.program_.append_spelling(name, &mut spelling));
        crate::compat::cpp_try!(spelling.append(b"__vtable_return_adjust__this_"));
        crate::compat::cpp_try!(spelling.append(if adjustment.offset < 0 {
            b"neg"
        } else {
            b"pos"
        }));
        crate::compat::cpp_try!(spelling.append(adjustment_number.as_bytes()));
        crate::compat::cpp_try!(spelling.append(b"__return_"));
        crate::compat::cpp_try!(spelling.append(if returned < 0 { b"neg" } else { b"pos" }));
        crate::compat::cpp_try!(spelling.append(returned_number.as_bytes()));
        drop(adjustment_number);
        drop(returned_number);
        if adjustment.vcall != 0 {
            let number = crate::compat::cpp_try!(magnitude(adjustment.vcall));
            let mut part = crate::compat::cpp_try!(ByteString::from_bytes(b"__vcall_"));
            crate::compat::cpp_try!(part.append(if adjustment.vcall < 0 { b"n" } else { b"p" }));
            crate::compat::cpp_try!(part.append(number.as_bytes()));
            crate::compat::cpp_try!(spelling.append(part.as_bytes()));
            drop(part);
            drop(number);
        }
        if result.is_some_and(|r| r.via.is_some()) {
            let number = crate::compat::cpp_try!(magnitude(vbase_offset));
            let mut part = crate::compat::cpp_try!(ByteString::from_bytes(b"__virtual_"));
            crate::compat::cpp_try!(part.append(if vbase_offset < 0 { b"n" } else { b"p" }));
            crate::compat::cpp_try!(part.append(number.as_bytes()));
            crate::compat::cpp_try!(spelling.append(part.as_bytes()));
            drop(part);
            drop(number);
        }
        let symbol = if internal {
            let s = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
            {
                let stored = crate::compat::cpp_try!(self.local_object(object.as_bytes(), false));
                self.symbol_objects_.set_at(s as usize, stored);
            }
            s
        } else {
            crate::compat::cpp_try!(self.external_symbol(object.as_bytes(), spelling.as_bytes()))
        };
        let signature = crate::compat::cpp_try!(self.argument_signature(function));
        let pointer = self.program_.pointer_type();
        self.program_
            .with_signature_mut(signature as usize, |boundary| {
                if variant == EntryVariant::Deleting {
                    boundary.boundary.this_return = false;
                } else if boundary.boundary.this_return {
                    boundary.boundary.this_return = false;
                    boundary.result = pointer;
                }
            });
        let this_index = if variant == EntryVariant::Complete
            && crate::compat::cpp_try!(self.indirect_result_function(function))
        {
            1
        } else {
            0
        };
        let first = self.program_.signature(signature as usize).first_parameter;
        self.program_
            .set_parameter_object_bytes(first.wrapping_add(this_index) as usize, 0);
        let variadic = function.base.r#type.get().must().canonical_type().variadic;
        if self.object_mode_.get() && variadic && result.is_some() {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"a covariant thunk of a variadic function",
            ))
            .into());
        }
        let jump =
            self.object_mode_.get() && (variadic || (self.host_objects_.get() && result.is_none()));
        crate::compat::cpp_try!(
            self.thunk_symbols_
                .insert(&key, &(self.thunks_.len() as u32))
        );
        crate::compat::cpp_try!(self.thunks_.push(Thunk {
            symbol,
            target: entry,
            this_index,
            adjustment,
            has_result: result.is_some(),
            result: if let Some(result) = result {
                *result
            } else {
                crate::compat::zeroed::zeroed()
            },
            jump,
            signature,
            internal,
            strong: strong && !internal,
            function,
            variant,
        }));
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            {
                let at_index = self.thunks_.len() - 1;
                let mut updated = self.thunks_.at(at_index);
                updated.target = kNoId;
                self.thunks_.set_at(at_index, updated);
            }
            return Ok(symbol);
        }
        let mut pending = PendingDeclaration {
            symbol: 0,
            function: false,
            variant: EntryVariant::Complete,
            signature: 0,
            typed: false,
            r#type: IrType::scalar(IrKind::Void),
            metadata: SymbolMetadata::default(),
            defined_here: false,
        };
        pending.symbol = symbol;
        pending.function = true;
        pending.signature = signature;
        pending.metadata.facts.binding = if internal { SBM_INTERNAL } else { SBM_STRONG };
        if !internal {
            pending.metadata.facts.visibility = self.function_visibility(function);
        }
        if self.symbol_objects_.at(symbol as usize) != 0 {
            pending.metadata.object = self.symbol_objects_.at(symbol as usize);
        }
        crate::compat::cpp_try!(self.set_pending(symbol, &pending, None));
        Ok(symbol)
    }

    #[inline(never)]
    pub fn definition_thunks(
        &self,
        function: &'u FunctionEntity,
        binding: u8,
    ) -> Result<(), SymbolFailure> {
        if binding == SBM_INTERNAL.0 {
            return Ok(());
        }
        if function.pure.get() || function.deleted.get() {
            return Ok(());
        }
        let Some(cls) = function
            .base
            .owner
            .get()
            .must()
            .entity
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .class_entity()
        else {
            return Ok(());
        };
        if cls.virtuals.is_null() {
            return Ok(());
        }
        let cls_key = ptr::from_ref(cls).cast();
        if self.definition_thunk_classes_.find(cls_key) == PointerMap::kMissing {
            if self.definition_thunk_classes_.find(ptr::null()) == PointerMap::kMissing {
                crate::compat::cpp_try!(self.definition_thunk_classes_.set(ptr::null(), 1));
                let analyzer = self.analyzer();
                for i in 0..analyzer.grouped_classes_len() {
                    let grouped = analyzer.grouped_class_at(i);
                    let mut sensitive = false;
                    let group = grouped.virtuals.get().must().group.get().must();
                    let segments = group.segments_slice();
                    let mut s = 1u32;
                    while (s as usize) < segments.len() && !sensitive {
                        let part = segments[s as usize];
                        sensitive = part.shared && part.within == s;
                        s += 1;
                    }
                    let mut base = grouped.bases.get();
                    while let Some(current) = base
                        && !sensitive
                    {
                        sensitive = self.construction_sensitive_.find(current.base.ptr().cast())
                            != PointerMap::kMissing;
                        base = current.next.get();
                    }
                    let vbases = VirtualBaseView(grouped);
                    let mut i = 0;
                    while i < vbases.len() && !sensitive {
                        sensitive = self
                            .construction_sensitive_
                            .find(vbases[i].base_record().base.ptr().cast())
                            != PointerMap::kMissing;
                        i += 1;
                    }
                    if sensitive {
                        crate::compat::cpp_try!(
                            self.construction_sensitive_
                                .set(ptr::from_ref(grouped).cast(), 1)
                        );
                    }
                }
                let analyzer = self.analyzer();
                for i in 0..analyzer.grouped_classes_len() {
                    let grouped = analyzer.grouped_class_at(i);
                    let grouped_key = ptr::from_ref(grouped).cast();
                    if self.definition_thunk_classes_.find(grouped_key) == PointerMap::kMissing {
                        crate::compat::cpp_try!(self.definition_thunk_classes_.set(grouped_key, 1));
                        crate::compat::cpp_try!(self.index_definition_thunks(grouped));
                    }
                }
            }
            if self.definition_thunk_classes_.find(cls_key) == PointerMap::kMissing {
                crate::compat::cpp_try!(self.definition_thunk_classes_.set(cls_key, 1));
                crate::compat::cpp_try!(self.index_definition_thunks(cls));
            }
        }
        let mut i = self
            .definition_thunk_heads_
            .find(ptr::from_ref(function).cast());
        while i != PointerMap::kMissing {
            let entry = self.definition_thunks_.at(i as usize);
            crate::compat::cpp_try!(self.table_entry(
                function,
                entry.kind,
                entry.adjustment,
                (binding, entry.introducer.must()),
                entry.through.must(),
                binding == SBM_STRONG.0,
            ));
            i = entry.next;
        }
        Ok(())
    }

    pub fn note_definition_thunk(
        &self,
        function: &'u FunctionEntity,
        kind: SlotKind,
        adjustment: ThisAdjustment,
        introducer: &'u FunctionEntity,
        through: &'u ClassEntity,
    ) -> Result<(), SymbolFailure> {
        let mut result: ResultAdjustment<'u> = crate::compat::zeroed::zeroed();
        let covariant = !function.pure.get()
            && !function.deleted.get()
            && crate::compat::cpp_try!(self.covariant_entry(
                function,
                kind,
                introducer,
                through,
                &mut result,
            ));
        if function.pure.get()
            || function.deleted.get()
            || (adjustment.offset == 0 && adjustment.vcall == 0 && !covariant)
        {
            return Ok(());
        }
        crate::compat::cpp_try!(
            self.push_definition_thunk(function, kind, through, adjustment, introducer)
        );
        Ok(())
    }

    pub fn push_definition_thunk(
        &self,
        function: &'u FunctionEntity,
        kind: SlotKind,
        through: &'u ClassEntity,
        adjustment: ThisAdjustment,
        introducer: &'u FunctionEntity,
    ) -> Result<(), BadAlloc> {
        let key = DefinitionKey {
            function,
            introducer,
            offset: adjustment.offset,
            vcall: adjustment.vcall,
            kind,
            through,
        };
        let fn_key = ptr::from_ref(function).cast();
        let head = self.definition_thunk_heads_.find(fn_key);
        let mut index = self.definition_thunks_.len() as u32;
        let known = self.definition_thunk_seen_.find(&key);
        if let Some(known) = known {
            index = known;
            if index == head {
                return Ok(());
            }
            let old = self.definition_thunks_.at(index as usize);
            {
                let mut updated = self.definition_thunks_.at(old.previous as usize);
                updated.next = old.next;
                self.definition_thunks_
                    .set_at(old.previous as usize, updated);
            }
            if old.next != PointerMap::kMissing {
                {
                    let mut updated = self.definition_thunks_.at(old.next as usize);
                    updated.previous = old.previous;
                    self.definition_thunks_.set_at(old.next as usize, updated);
                }
            }
        } else {
            crate::compat::cpp_try!(self.definition_thunk_seen_.insert(&key, &index));
            crate::compat::cpp_try!(self.definition_thunks_.push(DefinitionThunk {
                kind,
                through: Some(through),
                adjustment,
                introducer: Some(introducer),
                next: 0,
                previous: 0,
            }));
        }
        {
            let mut updated = self.definition_thunks_.at(index as usize);
            updated.next = head;
            self.definition_thunks_.set_at(index as usize, updated);
        }
        {
            let stored = PointerMap::kMissing;
            let mut updated = self.definition_thunks_.at(index as usize);
            updated.previous = stored;
            self.definition_thunks_.set_at(index as usize, updated);
        }
        if head != PointerMap::kMissing {
            {
                let mut updated = self.definition_thunks_.at(head as usize);
                updated.previous = index;
                self.definition_thunks_.set_at(head as usize, updated);
            }
        }
        crate::compat::cpp_try!(self.definition_thunk_heads_.set(fn_key, index));
        Ok(())
    }

    pub fn index_construction_thunks(
        &self,
        complete: &'u ClassEntity,
        cls: &'u ClassEntity,
        offset: u64,
        top: bool,
    ) -> Result<(), SymbolFailure> {
        if self.construction_sensitive_.find(ptr::from_ref(cls).cast()) == PointerMap::kMissing {
            return Ok(());
        }
        if !top {
            let group = cls.virtuals.get().must().group.get().must();
            let segments = group.segments_slice();
            let entries = group.entries_slice();
            let order = crate::compat::cpp_try!(self.vtt_pointer_order(cls));
            let context = TableContext {
                complete,
                cls,
                offset,
                construction: true,
            };
            let mut k = 0u32;
            while k <= self.vtt_order_store_.at(order as usize) {
                let segment = crate::compat::cpp_try!(self.construction_owner(
                    complete,
                    cls,
                    offset,
                    if k == 0 {
                        0
                    } else {
                        self.vtt_order_store_.at(order.wrapping_add(k) as usize)
                    },
                ));
                let part = &segments[segment as usize];
                let part_class = part.cls.get().must();
                crate::compat::cpp_try!(self.analyzer().virtual_slots(part_class));
                let virtuals = part_class.virtuals.get().must();
                let own = virtuals.vtable_slice();
                for slot in 0..virtuals.vtable_size() {
                    let entry = &entries[part.first_entry.wrapping_add(slot) as usize];
                    let adjustment = crate::compat::cpp_try!(
                        self.construction_adjustment(&context, segment, slot)
                    );
                    crate::compat::cpp_try!(self.note_definition_thunk(
                        entry.function.get().must(),
                        entry.kind,
                        adjustment,
                        own[slot as usize].adjusted.get().must(),
                        part_class,
                    ));
                }
                k = k.wrapping_add(1);
            }
        }
        let mut bases = cls.bases.get();
        while let Some(base) = bases {
            let next = BaseClassOf(base);
            if !base.is_virtual.get() && VirtualBaseCount(next) != 0 {
                crate::compat::cpp_try!(self.index_construction_thunks(
                    complete,
                    next,
                    offset.wrapping_add(base.offset.get()),
                    false,
                ));
            }
            bases = base.next.get();
        }
        if top {
            for vbase in VirtualBaseView(complete) {
                let base = vbase.base_record();
                let next = BaseClassOf(base);
                if VirtualBaseCount(next) != 0 {
                    crate::compat::cpp_try!(self.index_construction_thunks(
                        complete,
                        next,
                        base.offset.get(),
                        false,
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn index_definition_thunks(&self, cls: &'u ClassEntity) -> Result<(), SymbolFailure> {
        let note = |function: &'u FunctionEntity,
                    kind,
                    adjustment,
                    introducer: &'u FunctionEntity,
                    table: &'u ClassEntity,
                    slot: u32|
         -> Result<(), SymbolFailure> {
            crate::compat::cpp_try!(
                self.note_definition_thunk(function, kind, adjustment, introducer, table)
            );
            if function.pure.get() || function.deleted.get() {
                return Ok(());
            }
            let owner = function
                .base
                .owner
                .get()
                .must()
                .entity
                .get()
                .must()
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
                .must();
            let mut level = None;
            let mut below = true;
            let mut link = Some(table);
            while let Some(current) = link
                && let Some(virtuals) = current.virtuals.get()
                && below
            {
                below = !ptr::eq(current, owner);
                link = virtuals.primary_base.get().map(BaseClassOf);
            }
            let mut link = Some(table);
            while let Some(current) = link
                && let Some(virtuals) = current.virtuals.get()
                && slot < virtuals.vtable_size()
            {
                below = below || ptr::eq(current, owner);
                let Some(primary) = virtuals.primary_base.get() else {
                    break;
                };
                let next = BaseClassOf(primary);
                if below
                    && primary.is_virtual.get()
                    && slot < next.virtuals.get().must().vtable_size()
                {
                    level = Some(next);
                }
                link = Some(next);
            }
            if let Some(level) = level {
                let vcall = crate::compat::cpp_try!(self.itanium_vcall_offset(level, function));
                crate::compat::cpp_try!(self.note_definition_thunk(
                    function,
                    kind,
                    ThisAdjustment {
                        offset: 0,
                        vcall,
                        unused: false,
                    },
                    introducer,
                    table,
                ));
            }
            Ok(())
        };
        if VirtualBaseCount(cls) != 0 {
            crate::compat::cpp_try!(self.index_construction_thunks(cls, cls, 0, true));
        }
        crate::compat::cpp_try!(self.analyzer().virtual_slots(cls));
        let virtuals = cls.virtuals.get().must();
        let slots = virtuals.vtable_slice();
        let group = virtuals.group.get();
        for i in 0..virtuals.vtable_size() {
            if let Some(group) = group {
                let entry = &group.entries_slice()[i as usize];
                let adjustment = crate::compat::cpp_try!(self.entry_adjustment(
                    &TableContext {
                        complete: cls,
                        cls,
                        offset: 0,
                        construction: false,
                    },
                    0,
                    i,
                ));
                crate::compat::cpp_try!(note(
                    entry.function.get().must(),
                    entry.kind,
                    adjustment,
                    slots[i as usize].adjusted.get().must(),
                    cls,
                    i,
                ));
            } else {
                let slot = &slots[i as usize];
                crate::compat::cpp_try!(note(
                    slot.function.get().must(),
                    slot.kind,
                    ThisAdjustment {
                        offset: 0,
                        vcall: 0,
                        unused: false,
                    },
                    slot.adjusted.get().must(),
                    cls,
                    i,
                ));
            }
        }
        let Some(group) = group else {
            return Ok(());
        };
        let segments = group.segments_slice();
        let entries = group.entries_slice();
        for segment in 1..(segments.len() as u32) {
            let part = &segments[segment as usize];
            if part.shared {
                continue;
            }
            let part_cls = part.cls.get().must();
            crate::compat::cpp_try!(self.analyzer().virtual_slots(part_cls));
            let part_virtuals = part_cls.virtuals.get().must();
            let own = part_virtuals.vtable_slice();
            for slot in 0..part_virtuals.vtable_size() {
                let entry = &entries[part.first_entry.wrapping_add(slot) as usize];
                let adjustment = crate::compat::cpp_try!(self.entry_adjustment(
                    &TableContext {
                        complete: cls,
                        cls,
                        offset: 0,
                        construction: false,
                    },
                    segment,
                    slot,
                ));
                crate::compat::cpp_try!(note(
                    entry.function.get().must(),
                    entry.kind,
                    adjustment,
                    own[slot as usize].adjusted.get().must(),
                    part_cls,
                    slot,
                ));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub fn emit_thunk(&self, thunk: &Thunk<'u>) -> Result<(), EmissionFailure> {
        if thunk.target == kNoId
            || (self.program_.symbol(thunk.target as usize).kind != SymbolKind::FunctionDefinition
                && !self.program_.has_assembly_function(thunk.target))
            || self.program_.symbol(thunk.symbol as usize).kind != SymbolKind::Unresolved
        {
            return Ok(());
        }
        crate::compat::cpp_try!(self.program_.declare_function(
            thunk.symbol,
            SymbolKind::FunctionDefinition,
            thunk.signature,
        ));
        self.program_.set_symbol_binding(
            thunk.symbol as usize,
            if thunk.internal {
                SBM_INTERNAL
            } else if thunk.strong {
                SBM_STRONG
            } else {
                SBM_WEAK
            },
        );
        if !thunk.internal {
            let visibility = self.function_visibility(thunk.function);
            self.program_
                .set_symbol_visibility(thunk.symbol as usize, visibility);
        }
        if self.symbol_objects_.at(thunk.symbol as usize) != 0 {
            self.program_.set_symbol_object(
                thunk.symbol as usize,
                self.symbol_objects_.at(thunk.symbol as usize),
            );
        }
        crate::compat::cpp_try!(self.note_thunk_family(
            thunk,
            || thunk.function.destructor.get(),
            || self.unit_local_function(thunk.function),
            || self.function_object(thunk.function, EntryVariant::Base),
        ));
        if thunk.jump {
            crate::compat::cpp_try!(self.program_.push_jump_thunk(JumpThunk {
                symbol: thunk.symbol,
                target: thunk.target,
                this_index: thunk.this_index,
                adjustment: thunk.adjustment.offset,
                vcall_offset: thunk.adjustment.vcall,
            }));
            if self.stream_reads_jump_thunks() {
                crate::compat::cpp_try!(self.stream_append(thunk.symbol));
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.counters_
                        .functions
                        .set(self.counters_.functions.get().wrapping_add(1));
                }
                #[cfg(feature = "telemetry-off")]
                {
                    {
                        let mut counter = self.counters_.functions.get();
                        counter.pre_increment();
                        self.counters_.functions.set(counter);
                    }
                }
                return Ok(());
            }
        }
        {
            let body = crate::compat::cpp_try!(FunctionLoweringScope::new(
                self,
                thunk.symbol,
                None,
                EntryVariant::Complete,
            ));
            crate::compat::cpp_try!(body.lowering().lower_thunk(
                thunk.symbol,
                thunk.target,
                thunk.this_index,
                thunk.adjustment.offset,
                thunk.adjustment.vcall,
                if thunk.has_result {
                    Some(&thunk.result)
                } else {
                    None
                },
            ));
        }
        crate::compat::cpp_try!(self.release_definition(thunk.symbol));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .functions
                .set(self.counters_.functions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.functions.get();
                counter.pre_increment();
                self.counters_.functions.set(counter);
            }
        }
        Ok(())
    }
}
