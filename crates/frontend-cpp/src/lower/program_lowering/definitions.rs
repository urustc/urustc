//! Translation of dev/src/lower/program_lowering.cpp.
#![forbid(unsafe_code)]
use super::abi_graph_h::{AbiGraph, GraphError};
use super::analyzer_h::{Analyzer, AnalyzerFailure};
use super::ast_declarations_h::{Decl, DeclKind, SimpleDecl};
use super::ast_types_h::{DeclSpecKind, DeclSpecifier, Initializer, InitializerKind};
use super::constant_values_h::ConstValue;
use super::debug_info_h::DebugFailure;
use super::entity_records_h::{ClassEntity, Entity, VariableEntity};
use super::flat_map_h::FlatMap;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::FunctionLoweringScope;
use super::function_records_h::{CopyKind, FunctionEntity, InlineOnlyDefinition};
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::lowir_instruction_h::{Constant, DebugLocation, Literal, SymbolId, kNoId};
use super::lowir_model_h::ExceptionAbi;
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::{Global, Program, SymbolKind};
use super::lowir_types_h::{
    GlobalInit, IF_SIGNATURE, Opcode, Type as IrType, TypeKind as IrTypeKind, ValueKind,
};
use super::member_pointer_representation_cpp::{AbiWordType, MemberFunctionBitsType};
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::*;
use super::semantic_graph_h::ScopeKind;
use super::semantic_types_h::{Type as SemanticType, TypeKind as SemanticTypeKind};
use super::semantic_unit_h::SemanticGraph;
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::{
    ExtendedFloat, Target, cxx_abi, data_layout, is_wasm, needs_aggregate_shape,
};
use super::vtable_records_h::VirtualBaseCount;
use crate::compat::derived::{Derived as _, GraphRef};
use crate::compat::node::{Must as _, Node, RefNode};
use crate::compat::owned::Owned;
use crate::compat::recycled_slot::{RecycledFlatMapPool, RecycledVecPool};
use crate::compat::reentrant::Slot;
use crate::compat::{
    BadAlloc,
    bit_vector::BitVector,
    byte_string::{ByteString, StringError},
    decimal,
    hash_map::UnorderedMap,
    nullable_owned::NullableOwned,
    vector,
};
use std::cell::RefCell;
use std::ptr;

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn debug_location(&self, location: u32) -> Result<DebugLocation, DebugFailure> {
        let none = DebugLocation {
            file: 0,
            line: 0,
            column: 0,
            scope: 0,
        };
        let Some(positions) = self.positions_.get() else {
            return Ok(none);
        };
        let mut file = crate::compat::cpp_try!(positions.file_of(location));
        if !self.debug_file_.string_eq(file.as_bytes()) {
            self.debug_file_name_.set(0);
            let mut token = !file.as_bytes().is_empty();
            for &c in file.as_bytes() {
                token = token
                    && c != b' '
                    && c != b'\t'
                    && c != b'\n'
                    && c != b'\r'
                    && c != b','
                    && c != b'('
                    && c != b')';
            }
            if token {
                self.debug_file_name_
                    .set(crate::compat::cpp_try!(self.intern_bytes(file.as_bytes())));
            }
            self.debug_file_.swap_string(&mut file);
        }
        let line = crate::compat::cpp_try!(positions.line_of(location));
        let column = crate::compat::cpp_try!(positions.column_of(location));
        if self.debug_file_name_.get() == 0
            || line == 0
            || column == 0
            || line > 0xffffffff
            || column > 0xffffffff
        {
            return Ok(none);
        }
        Ok(DebugLocation {
            file: self.debug_file_name_.get(),
            line: line as u32,
            column: column as u32,
            scope: 0,
        })
    }
}

impl<'a> ProgramLowering<'a> {
    #[inline(never)]
    pub fn new(program: &'a mut Program) -> Result<Self, GraphError> {
        let mut persistent = Persistent {
            code_labels_pool_: RecycledVecPool::new(),
            result_adjustments_pool_: RecycledFlatMapPool::new(),
            c_array_images_: RefCell::new(NullableOwned::default()),
            assembly_environment_base_: Slot::new(0),
            program_: ProgramHandle::new(program),
            counters_: LoweringCounters::default(),
            symbols_: Slot::new(PointerMap::new()),
            c_constant_index_: Slot::new(PointerMap::new()),
            c_constant_definitions_pool_: RecycledVecPool::new(),
            demanded_c_constants_: Slot::new(Vec::new()),
            defer_c_constants_: Slot::new(false),
            demanded_pool_: RecycledVecPool::new(),
            inline_copies_: Slot::new(PointerMap::new()),
            pending_copies_pool_: RecycledVecPool::new(),
            held_definitions_: Slot::new(Vec::new()),
            source_inlining_: RefCell::new(NullableOwned::default()),
            queued_: Slot::new(PointerMap::new()),
            queued_base_: Slot::new(PointerMap::new()),
            queued_deleting_: Slot::new(PointerMap::new()),
            base_symbols_: Slot::new(PointerMap::new()),
            deleting_symbols_: Slot::new(PointerMap::new()),
            vtables_: Slot::new(PointerMap::new()),
            typeinfos_: Slot::new(PointerMap::new()),
            base_misses_: Slot::new(PointerMap::new()),
            typeinfo_names_: Slot::new(PointerMap::new()),
            virtual_signatures_: Slot::new(PointerMap::new()),
            rtti_vtables_: Slot::new([kNoId; TypeInfoKind::Count as usize]),
            runtime_functions_: Slot::new([kNoId; RuntimeFunction::Count as usize]),
            void_information_: Slot::new(kNoId),
            type_informations_: Slot::new(PointerMap::new()),
            exception_informations_: Slot::new(PointerMap::new()),
            thrown_types_: Slot::new(PointerMap::new()),
            defined_informations_: Slot::new(PointerMap::new()),
            itanium_row_lists_: Slot::new(PointerMap::new()),
            itanium_row_heads_: Slot::new(Vec::new()),
            itanium_row_store_pool_: RecycledVecPool::new(),
            itanium_vbase_positions_: Slot::new(FlatMap::new()),
            itanium_vcall_positions_: Slot::new(FlatMap::new()),
            itanium_chain_pool_: RecycledVecPool::new(),
            itanium_row_base_: Slot::new(0),
            itanium_signatures_: Slot::new(FlatMap::new()),
            itanium_row_values_: Slot::new(Vec::new()),
            group_segments_: Slot::new(FlatMap::new()),
            caller_destroyed_types_: Slot::new(PointerMap::new()),
            element_temporaries_: Slot::new(PointerMap::new()),
            data_member_pointer_classes_: Slot::new(PointerMap::new()),
            changeable_classes_: Slot::new(PointerMap::new()),
            null_piece_spans_: Slot::new(PointerMap::new()),
            null_spans_: Slot::new(Vec::new()),
            null_piece_store_pool_: RecycledVecPool::new(),
            flag_stack_pool_: RecycledVecPool::new(),
            flag_marks_: Slot::new(PointerMap::new()),
            cast_hints_: Slot::new(FlatMap::new()),
            hint_facts_taken_: Slot::new(false),
            hint_overflow_: Slot::new(false),
            hint_index_: Slot::new(PointerMap::new()),
            hint_facts_: Slot::new(Vec::new()),
            hint_stack_pool_: RecycledVecPool::new(),
            pure_virtual_: Slot::new(kNoId),
            aggregate_helpers_pool_: RecycledVecPool::new(),
            helper_index_: Slot::new(PointerMap::new()),
            tls_wrappers_: Slot::new(PointerMap::new()),
            inert_destructors_: Slot::new(PointerMap::new()),
            contained_destructors_: Slot::new(PointerMap::new()),
            rooted_destructors_: Slot::new(PointerMap::new()),
            completed_: Slot::new(Vec::new()),
            family_members_: Slot::new(Vec::new()),
            identities_: Slot::new(PointerMap::new()),
            local_identities_: Slot::new(0),
            direct_classes_: Slot::new(PointerMap::new()),
            object_classes_: Slot::new(PointerMap::new()),
            aggregate_shapes_: Slot::new(PointerMap::new()),
            constructor_free_: Slot::new(PointerMap::new()),
            empty_list_constructs_: Slot::new(PointerMap::new()),
            terminate_helper_: Slot::new(kNoId),
            std_terminate_: Slot::new(kNoId),
            terminate_pending_: Slot::new(false),
            pending_helper_: Slot::new(0),
            thunks_pool_: RecycledVecPool::new(),
            pending_thunk_: Slot::new(0),
            thunk_symbols_: Slot::new(FlatMap::new()),
            definition_thunk_classes_: Slot::new(PointerMap::new()),
            definition_thunk_heads_: Slot::new(PointerMap::new()),
            definition_thunks_pool_: RecycledVecPool::new(),
            definition_thunk_seen_: Slot::new(FlatMap::new()),
            construction_sensitive_: Slot::new(PointerMap::new()),
            view_tables_: Slot::new(PointerMap::new()),
            view_symbols_: Slot::new(Vec::new()),
            offset_tables_: Slot::new(PointerMap::new()),
            segment_offsets_: Slot::new(Vec::new()),
            external_groups_: Slot::new(PointerMap::new()),
            external_points_: Slot::new(Vec::new()),
            vbase_rows_: Slot::new(PointerMap::new()),
            vbase_row_store_pool_: RecycledVecPool::new(),
            virtual_base_places_: Slot::new(FlatMap::new()),
            base_routes_pool_: RecycledFlatMapPool::new(),
            nonvirtual_lists_: Slot::new(PointerMap::new()),
            nonvirtual_store_pool_: RecycledVecPool::new(),
            virtual_holders_: Slot::new(FlatMap::new()),
            holder_walk_pool_: RecycledVecPool::new(),
            virtual_orders_: Slot::new(PointerMap::new()),
            virtual_order_store_pool_: RecycledVecPool::new(),
            order_stack_pool_: RecycledVecPool::new(),
            order_positions_: Slot::new(PointerMap::new()),
            order_listed_: Slot::new(Vec::new()),
            vtt_sizes_: Slot::new(PointerMap::new()),
            vtts_: Slot::new(PointerMap::new()),
            vtt_base_positions_: Slot::new(PointerMap::new()),
            vtt_segments_: Slot::new(PointerMap::new()),
            vtt_segment_store_: Slot::new(Vec::new()),
            vtt_orders_: Slot::new(PointerMap::new()),
            vtt_order_store_: Slot::new(Vec::new()),
            vtt_subobjects_: Slot::new(FlatMap::new()),
            vtt_walked_: Slot::new(PointerMap::new()),
            construction_tables_: Slot::new(FlatMap::new()),
            construction_symbols_: Slot::new(Vec::new()),
            construction_points_: Slot::new(Vec::new()),
            context_owners_: Slot::new(FlatMap::new()),
            context_owner_store_: Slot::new(Vec::new()),
            owner_heads_: Slot::new(PointerMap::new()),
            owner_chain_: Slot::new(PointerMap::new()),
            entry_aliases_: Slot::new(Vec::new()),
            source_object_aliases_pool_: RecycledVecPool::new(),
            secondary_roles_: Slot::new(BitVector::new()),
            by_object_: Slot::new(Vec::new()),
            next_suffix_: Slot::new(Vec::new()),
            pending_index_: Slot::new(Vec::new()),
            pending_entities_pool_: RecycledVecPool::new(),
            pending_: Slot::new(Vec::new()),
            abi_graph_: AbiGraphSlot::new(crate::compat::cpp_try!(AbiGraph::new())),
            encoder_: RefCell::new(NullableOwned::default()),
            abi_types_: Slot::new(PointerMap::new()),
            class_names_: Slot::new(PointerMap::new()),
            placeholder_nodes_: Slot::new(PointerMap::new()),
            parameter_declarations_: Slot::new(PointerMap::new()),
            head_declaration_index_: Slot::new(PointerMap::new()),
            head_declarations_: Slot::new(Vec::new()),
            abi_scratch_: RefVec::new(Vec::new()),
            abi_type_tags_: RefVec::new(Vec::new()),
            abi_used_tags_: RefVec::new(Vec::new()),
            encodings_underway_pool_: RecycledVecPool::new(),
            abi_own_level_: Slot::new(0),
            abi_bound_pattern_: Slot::new(false),
            abi_level_dependent_: Slot::new(false),
            localities_: Slot::new(PointerMap::new()),
            unnamed_ordinals_: Slot::new(PointerMap::new()),
            weak_references_: Slot::new(Vec::new()),
            anonymous_ordinals_: Slot::new(PointerMap::new()),
            anonymous_counts_: Slot::new(PointerMap::new()),
            anonymous_total_: Slot::new(0),
            local_discriminators_: Slot::new(PointerMap::new()),
            local_name_counts_: Slot::new(FlatMap::new()),
            local_class_heads_: Slot::new(PointerMap::new()),
            local_class_next_: Slot::new(Vec::new()),
            local_classes_linked_: Slot::new(false),
            shared_locals_: Slot::new(PointerMap::new()),
            label_identities_: Slot::new(PointerMap::new()),
            class_spelling_index_: Slot::new(PointerMap::new()),
            class_spellings_: RefCell::new(Vec::new()),
            init_state_: RefCell::new(None),
            init_symbol_: Slot::new(kNoId),
            finalizers_: Slot::new(Vec::new()),
            string_literals_: Slot::new(0),
            static_temporaries_: Slot::new(0),
            initializer_list_backings_: Slot::new(0),
            owned_temporaries_: Slot::new(Vec::new()),
            constant_temporaries_: Slot::new(PointerMap::new()),
            compound_globals_: Slot::new(PointerMap::new()),
            local_static_index_: Slot::new(PointerMap::new()),
            local_statics_: Slot::new(Vec::new()),
            atexit_: Slot::new(kNoId),
            cxa_atexit_: Slot::new(kNoId),
            thread_atexit_: Slot::new(kNoId),
            fegetround_: Slot::new(kNoId),
            trap_: Slot::new(kNoId),
            memset_: Slot::new(kNoId),
            soft_float_helpers_: Slot::new(Vec::new()),
            complex_helpers_: Slot::new(Vec::new()),
            dso_handle_: Slot::new(kNoId),
            guard_functions_: Slot::new([kNoId; 3]),
            noop_coroutine_: Slot::new(kNoId),
            thread_local_init_: Slot::new(kNoId),
            thread_local_guard_: Slot::new(kNoId),
            thread_local_inits_: Slot::new(Vec::new()),
            constexpr_images_: RefCell::new(UnorderedMap::new()),
            string_objects_: Slot::new(Vec::new()),
            string_object_count_: Slot::new(0),
            string_units_: RefVec::new(Vec::new()),
            predefined_symbols_: Slot::new(PointerMap::new()),
            linkage_extern_: Slot::new(false),
            reference_index_: Slot::new(PointerMap::new()),
            reference_targets_pool_: RecycledVecPool::new(),
            entry_name_: 0,
            this_name_: 0,
            ret_name_: 0,
            other_name_: 0,
            unnamed_slot_name_: 0,
            range_for_names_: [0; 4],
            vtt_name_: Slot::new(0),
            argument_names_: Slot::new(Vec::new()),
            symbol_objects_: Slot::new(Vec::new()),
            overload_ordinals_: Slot::new(PointerMap::new()),
            call_signatures_: Slot::new(PointerMap::new()),
            nothrow_call_signatures_: Slot::new(PointerMap::new()),
            fenv_library_signatures_: Slot::new(FlatMap::new()),
            slot_name_marks_: Slot::new(Vec::new()),
            slot_epoch_: Slot::new(0),
            stream_: RefCell::new(None),
            debug_locations_: Slot::new(false),
            debug_types_: Slot::new(false),
            debug_file_: Slot::new(ByteString::new()),
            debug_file_name_: Slot::new(0),
            merge_inline_variables_: Slot::new(false),
            object_mode_: Slot::new(false),
            c_constant_demand_: Slot::new(false),
            host_objects_: Slot::new(false),
            macho_objects_: Slot::new(false),
            optimizing_: Slot::new(false),
            optimized_c_source_: Slot::new(false),
            strict_aliasing_: Slot::new(true),
            zero_automatic_variables_: Slot::new(false),
            default_visibility_: Slot::new(super::ir_symbol_model_h::SV_DEFAULT),
            visibility_inlines_hidden_: Slot::new(false),
            popcnt_: Slot::new(false),
            exceptions_: Slot::new(true),
            may_alias_kinds_: Slot::new(0),
            stack_base_: Slot::new(0),
            stack_budget_: super::stack_budget_h::stack_budget_bytes(),
        };
        crate::compat::cpp_try!(Self::intern_builtin_names(&mut persistent));
        Ok(ProgramLowering::from_persistent(persistent))
    }

    fn intern_builtin_names(persistent: &mut Persistent<'a>) -> Result<(), GraphError> {
        persistent.entry_name_ =
            crate::compat::cpp_try!(persistent.program_.intern_bytes(&b"entry"[..5]));
        persistent.this_name_ =
            crate::compat::cpp_try!(persistent.program_.intern_bytes(&b"this"[..4]));
        persistent.ret_name_ =
            crate::compat::cpp_try!(persistent.program_.intern_bytes(&b"ret"[..3]));
        persistent.other_name_ =
            crate::compat::cpp_try!(persistent.program_.intern_bytes(&b"other"[..5]));
        persistent.unnamed_slot_name_ =
            crate::compat::cpp_try!(persistent.program_.intern_bytes(&b"__slot"[..6]));
        persistent.range_for_names_[0] =
            crate::compat::cpp_try!(persistent.program_.intern_bytes(&b"__range"[..7]));
        persistent.range_for_names_[1] =
            crate::compat::cpp_try!(persistent.program_.intern_bytes(&b"__begin"[..7]));
        persistent.range_for_names_[2] =
            crate::compat::cpp_try!(persistent.program_.intern_bytes(&b"__end"[..5]));
        persistent.range_for_names_[3] =
            crate::compat::cpp_try!(persistent.program_.intern_bytes(&b"__idx"[..5]));

        Ok(())
    }
}

impl ProgramLowering<'_> {
    pub fn claim_slot_name(&self, name: NameId, scope: u32) -> Result<bool, BadAlloc> {
        if self.slot_name_marks_.len() <= name as usize {
            let size =
                (name.wrapping_add(1) as usize).max(self.slot_name_marks_.len().wrapping_mul(2));
            crate::compat::cpp_try!(self.slot_name_marks_.resize(size, 0,));
        }
        if self.slot_name_marks_.at(name as usize) == scope {
            return Ok(false);
        }
        self.slot_name_marks_.set_at(name as usize, scope);
        Ok(true)
    }
    #[inline(never)]
    pub fn argument_name(&self, index: u32) -> Result<NameId, StringError> {
        while self.argument_names_.len() <= index as usize {
            let mut spelling =
                crate::compat::cpp_try!(decimal::unsigned(self.argument_names_.len() as u64,));
            crate::compat::cpp_try!(spelling.insert_prefix(b"arg"));
            let name = crate::compat::cpp_try!(self.intern_bytes(spelling.as_bytes()));
            crate::compat::cpp_try!(self.argument_names_.push(name));
        }
        Ok(self.argument_names_.at(index as usize))
    }
    #[inline(never)]
    pub fn parameter_name(&self, name: &Identifier) -> Result<NameId, StringError> {
        let spelling = name.spelling_bytes();
        let mut prefix = spelling;
        while let Some((byte, before)) = prefix.split_last() {
            if !byte.is_ascii_digit() {
                break;
            }
            prefix = before;
        }
        let digits = prefix.len();
        if digits == spelling.len() || digits < 7 || &prefix[digits - 6..] != b"__pack" {
            return Ok(crate::compat::cpp_try!(self.intern_bytes(spelling)));
        }
        let mut text = crate::compat::cpp_try!(ByteString::from_bytes(&prefix[..digits - 6]));
        let number = name.spelling_suffix_cstr(digits);
        let index =
            crate::compat::host_integer::unsigned_long_terminated(number.to_bytes_with_nul());
        if index != 0 {
            let mut suffix = crate::compat::cpp_try!(decimal::unsigned(index.wrapping_add(1)));
            crate::compat::cpp_try!(suffix.insert_prefix(b"__pack"));
            crate::compat::cpp_try!(text.append(suffix.as_bytes()));
        }
        Ok(crate::compat::cpp_try!(self.intern_bytes(text.as_bytes())))
    }
}

// Result carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum BaseRouteFailure as BaseRouteFailureKind {
        Allocation(BadAlloc),
        Analysis(AnalyzerFailure),
        Lowering(LoweringError),
    }
}
impl From<BadAlloc> for BaseRouteFailure {
    fn from(e: BadAlloc) -> Self {
        Self::Allocation(e)
    }
}
impl From<AnalyzerFailure> for BaseRouteFailure {
    fn from(e: AnalyzerFailure) -> Self {
        Self::Analysis(e)
    }
}
impl From<LoweringError> for BaseRouteFailure {
    fn from(e: LoweringError) -> Self {
        Self::Lowering(e)
    }
}
const kListedBases: u32 = 8;

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn size_of(
        &self,
        r#type: &'u SemanticType,
        location: u32,
    ) -> Result<u64, BaseRouteFailure> {
        if r#type.runtime_array() {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a runtime array has no fixed storage size",
            ))
            .into());
        }
        let (mut size, mut alignment) = (0, 0);
        if r#type.is_reference() {
            return Ok(8);
        }
        let analyzer = self.analyzer();
        if r#type.kind == SemanticTypeKind::Array && !r#type.has_array_bound() && analyzer.hosted()
        {
            return Ok(0);
        }
        if !crate::compat::cpp_try!(analyzer.object_layout(r#type, &mut size, &mut alignment)) {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"the size of an incomplete type",
            ))
            .into());
        }
        Ok(size)
    }

    pub fn base_path_offset(
        &self,
        derived: &'u ClassEntity,
        base: &'u ClassEntity,
        offset: &mut u64,
        location: u32,
    ) -> Result<bool, BaseRouteFailure> {
        self.base_misses_.clear();
        self.base_path_search(derived, base, offset, location)
    }

    pub(super) fn base_path_search(
        &self,
        derived: &'u ClassEntity,
        base: &'u ClassEntity,
        offset: &mut u64,
        location: u32,
    ) -> Result<bool, BaseRouteFailure> {
        let mut total = 0u64;
        let mut cls: Option<&'u ClassEntity> = Some(derived);
        while cls.is_none_or(|c| !ptr::eq(c, base)) {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.counters_
                    .base_steps
                    .set(self.counters_.base_steps.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                {
                    let mut counter = self.counters_.base_steps.get();
                    counter.pre_increment();
                    self.counters_.base_steps.set(counter);
                }
            }
            let Some(current) = cls else {
                return Ok(false);
            };
            let Some(step) = current.bases.get() else {
                return Ok(false);
            };
            crate::compat::cpp_try!(self.size_of(current.base.r#type.get().must(), location));
            if step.next.is_null() && step.is_virtual.get() {
                return Ok(false);
            }
            if !step.next.is_null() {
                let direct = crate::compat::cpp_try!(self.analyzer().direct_base(current, base));
                if let Some(direct) = direct {
                    *offset = total.wrapping_add(direct.offset.get());
                    return Ok(true);
                }
                let listed =
                    current.base_count.get() >= kListedBases && VirtualBaseCount(current) != 0;
                let mut at = if listed {
                    crate::compat::cpp_try!(self.nonvirtual_bases(current))
                } else {
                    0
                };
                let mut edge = if listed {
                    self.nonvirtual_store_.at(at as usize)
                } else {
                    Some(step)
                };
                while let Some(e) = edge {
                    let next = e.base.get();
                    if !e.is_virtual.get()
                        && let Some(next) = next
                    {
                        if ptr::eq(next, base) {
                            *offset = total.wrapping_add(e.offset.get());
                            return Ok(true);
                        }
                        if !next.bases.is_null()
                            && self.base_misses_.find(ptr::from_ref(next).cast())
                                == PointerMap::kMissing
                        {
                            let mut inner = 0;
                            if crate::compat::cpp_try!(
                                self.base_path_search(next, base, &mut inner, location)
                            ) {
                                *offset = total.wrapping_add(e.offset.get()).wrapping_add(inner);
                                return Ok(true);
                            }
                            crate::compat::cpp_try!(
                                self.base_misses_.set(ptr::from_ref(next).cast(), 1)
                            );
                        }
                    }
                    edge = if listed {
                        at = at.wrapping_add(1);
                        self.nonvirtual_store_.at(at as usize)
                    } else {
                        e.next.get()
                    };
                }
                return Ok(false);
            }
            total = total.wrapping_add(step.offset.get());
            cls = step.base.get();
        }
        *offset = total;
        Ok(true)
    }

    pub(super) fn nonvirtual_bases(&self, cls: &'u ClassEntity) -> Result<u32, BadAlloc> {
        let key = ptr::from_ref(cls).cast();
        let found = self.nonvirtual_lists_.find(key);
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        let first = self.nonvirtual_store_.len() as u32;
        let mut base = cls.bases.get();
        while let Some(current) = base {
            if !current.is_virtual.get() {
                crate::compat::cpp_try!(self.nonvirtual_store_.push(Some(current)));
            }
            base = current.next.get();
        }
        crate::compat::cpp_try!(self.nonvirtual_store_.push(None));
        crate::compat::cpp_try!(self.nonvirtual_lists_.set(key, first));
        Ok(first)
    }

    pub fn alignment_of(
        &self,
        mut r#type: &'u SemanticType,
        location: u32,
    ) -> Result<u64, BaseRouteFailure> {
        while r#type.runtime_array() {
            r#type = r#type.element_type().must();
        }
        let (mut size, mut alignment) = (0, 0);
        if r#type.is_reference() {
            return Ok(8);
        }
        if !crate::compat::cpp_try!(self.analyzer().object_layout(
            r#type,
            &mut size,
            &mut alignment,
        )) {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"the alignment of an incomplete type",
            ))
            .into());
        }
        Ok(alignment)
    }

    pub fn emitted_at_definition(&self, function: Option<&'u FunctionEntity>) -> bool {
        let Some(function) = function else {
            return false;
        };
        if self.analyzer().c_source()
            && function.is_inline.get()
            && !function.internal_linkage.get()
        {
            return !InlineOnlyDefinition(function, true);
        }
        let graph = self.unit_graph();
        let used_c_definition = function.c_linkage.get()
            && function.internal_linkage.get()
            && function.used().get()
            && graph
                .startup_functions
                .index
                .find(ptr::from_ref(function).cast())
                == PointerMap::kMissing
            && graph
                .shutdown_functions
                .index
                .find(ptr::from_ref(function).cast())
                == PointerMap::kMissing;
        !function.templated.get()
            && (used_c_definition
                || (!function.is_inline.get()
                    && !(function.internal_linkage.get()
                        && (function.unanalyzed_body().get() || function.always_inline().get()))))
    }

    pub fn demand(
        &self,
        mut function: &'u FunctionEntity,
        mut variant: EntryVariant,
    ) -> Result<(), SymbolFailure> {
        if function.is_consteval().get() {
            return Ok(());
        }
        if let Some(denoted) = function.denotes.get() {
            function = denoted;
        }
        if variant == EntryVariant::Base
            && !function.constructor.get()
            && !(function.destructor.get() && function.is_virtual.get())
            && !ProgramLowering::HiddenBaseParameters(function, variant)
        {
            variant = EntryVariant::Complete;
        }
        self.demand_entry(function, variant)
    }

    pub fn demand_destruction(
        &self,
        mut destructor: &'u FunctionEntity,
    ) -> Result<(), SymbolFailure> {
        if let Some(denoted) = destructor.denotes.get() {
            destructor = denoted;
        }
        if self.host_objects_.get() {
            crate::compat::cpp_try!(self.demand_entry(destructor, EntryVariant::Complete));
            return Ok(());
        }
        if destructor.is_virtual.get()
            || ProgramLowering::HiddenBaseParameters(destructor, EntryVariant::Base)
        {
            crate::compat::cpp_try!(self.demand_entry(destructor, EntryVariant::Base));
        }
        if destructor.is_virtual.get() {
            crate::compat::cpp_try!(self.demand_entry(destructor, EntryVariant::Deleting));
        }
        self.demand_entry(destructor, EntryVariant::Complete)
    }

    pub fn demand_base_entry(&self, function: &'u FunctionEntity) -> Result<(), SymbolFailure> {
        let target = function.denotes.get().unwrap_or(function);
        self.demand_entry(target, EntryVariant::Base)
    }

    pub fn demand_vtable_entries(
        &self,
        destructor: &'u FunctionEntity,
    ) -> Result<(), SymbolFailure> {
        crate::compat::cpp_try!(self.demand_entry(destructor, EntryVariant::Deleting));
        self.demand_entry(destructor, EntryVariant::Complete)
    }

    #[inline(never)]
    pub fn demand_entry(
        &self,
        function: &'u FunctionEntity,
        variant: EntryVariant,
    ) -> Result<(), SymbolFailure> {
        let assignment = function.copy_kind.get() == CopyKind::CopyAssignment
            || function.copy_kind.get() == CopyKind::MoveAssignment;
        let synthesized = (function.implicit.get()
            || function.defaulted.get()
            || (function.synthesized.get() && function.is_inline.get()))
            && (assignment
                || function.copy_kind.get() != CopyKind::None
                || (!function.trivial.get()
                    && (function.constructor.get() || function.destructor.get())));
        if InlineOnlyDefinition(function, self.analyzer().c_source()) {
            return Ok(());
        }
        if !synthesized && function.instantiated.get() {
            if Analyzer::InstantiationSuppressed_function(function)
                || !crate::compat::cpp_try!(self.analyzer().instantiate_definition_ref(function))
            {
                return Ok(());
            }
        } else if !synthesized
            && (self.emitted_at_definition(Some(function))
                || !function.defined.get()
                || function.body.is_null())
        {
            return Ok(());
        }
        let queued = match variant {
            EntryVariant::Base => &self.queued_base_,
            EntryVariant::Deleting => &self.queued_deleting_,
            EntryVariant::Complete => &self.queued_,
        };
        let key = ptr::from_ref(function).cast();
        if queued.find(key) != PointerMap::kMissing {
            return Ok(());
        }
        crate::compat::cpp_try!(queued.set(key, 1));
        let mut scope = function.base.owner.get();
        while function.names_enclosing_statics.get()
            && let Some(current) = scope
            && current.kind != ScopeKind::Namespace
            && function
                .base
                .owner
                .get()
                .is_some_and(|owner| owner.kind == ScopeKind::Class)
        {
            if current.kind == ScopeKind::Function
                && let Some(owner_function) = current.entity.get_as::<FunctionEntity>()
            {
                crate::compat::cpp_try!(self.demand(owner_function, EntryVariant::Complete));
                break;
            }
            scope = current.parent.get();
        }
        crate::compat::cpp_try!(self.demanded_.push(Demanded { function, variant }));
        Ok(())
    }

    #[inline(never)]
    pub fn evaluated_value(
        &self,
        variable: &'u VariableEntity,
    ) -> Result<Option<&'u ConstValue>, AnalyzerFailure> {
        if self.has_analyzer() {
            self.analyzer().evaluated_value(variable)
        } else {
            Ok(None)
        }
    }

    pub fn immediate_conversion(
        &self,
        expr: Option<Node<'u, super::ast_expressions_h::Expr>>,
    ) -> Option<&'u ConstValue> {
        if self.has_analyzer()
            && let Some(expr) = expr
        {
            self.analyzer().immediate_conversion(expr.get())
        } else {
            None
        }
    }

    #[inline(never)]
    pub fn immediate_construction(&self, key: *const std::ffi::c_void) -> Option<&'u ConstValue> {
        if self.has_analyzer() {
            self.analyzer().immediate_construction(key)
        } else {
            None
        }
    }

    pub fn member_offset(
        &self,
        member: &'u VariableEntity,
        location: u32,
    ) -> Result<u64, BaseRouteFailure> {
        let mut offset = 0;
        if !crate::compat::cpp_try!(self.analyzer().member_offset(member, &mut offset))
            || member.bit_field.get()
        {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a member without a byte offset",
            ))
            .into());
        }
        Ok(offset)
    }

    pub fn member_bit_offset(
        &self,
        member: &'u VariableEntity,
        location: u32,
    ) -> Result<u64, BaseRouteFailure> {
        let mut offset = 0;
        if !crate::compat::cpp_try!(self.analyzer().member_offset(member, &mut offset))
            || member.data_member.is_null()
        {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a member without an offset",
            ))
            .into());
        }
        Ok(member.data_member.get().must().offset.get())
    }

    pub fn member_home(
        &self,
        member: &'u VariableEntity,
        offset: &mut u64,
        location: u32,
    ) -> Result<Option<&'u ClassEntity>, BaseRouteFailure> {
        self.member_holder(member, None, offset, location)
    }

    pub fn member_holder(
        &self,
        member: &'u VariableEntity,
        within: Option<&'u ClassEntity>,
        offset: &mut u64,
        location: u32,
    ) -> Result<Option<&'u ClassEntity>, BaseRouteFailure> {
        use super::entity_records_h::{AnonymousFieldOf, CAnonymousField};
        use super::semantic_graph_h::VisitAnonymousFieldRef;

        *offset = 0;
        let mut home = super::conversions_h::ClassOfRef(
            member
                .base
                .owner
                .get()
                .must()
                .entity
                .get()
                .must()
                .r#type
                .get()
                .must(),
        );
        if CAnonymousField::matches(member) {
            let owner = member.base.owner.get().must();
            let name = member.base.name.borrow().must();
            let alias = self
                .analyzer()
                .names_
                .find(owner, name)
                .and_then(|entry| entry.value)
                .and_then(|binding| binding.as_ref().entity.handle())
                .and_then(|entity| entity.downcast::<VariableEntity>())
                .and_then(AnonymousFieldOf)
                .must();
            debug_assert!(ptr::eq(&alias.get().base, member));
            VisitAnonymousFieldRef(alias, &mut |storage| {
                *offset = offset.wrapping_add(self.member_offset(storage, location)?);
                Ok::<(), BaseRouteFailure>(())
            })?;
        }
        while let Some(class) = home {
            if within.is_some_and(|w| ptr::eq(class, w)) {
                break;
            }
            if !class.anonymous.get() {
                break;
            }
            let Some(storage) = class.storage.get() else {
                break;
            };
            let entity = storage.entity.get().must();
            let owner = entity.owner.get().must();
            if owner.kind != ScopeKind::Class {
                break;
            }
            let object = storage.entity.get_as::<VariableEntity>().must();
            *offset = offset.wrapping_add(crate::compat::cpp_try!(
                self.member_offset(object, location)
            ));
            home = super::conversions_h::ClassOfRef(owner.entity.get().must().r#type.get().must());
        }
        Ok(home)
    }

    pub fn anonymous_home(
        &self,
        mut cls: &'u ClassEntity,
        offset: &mut u64,
        location: u32,
    ) -> Result<&'u ClassEntity, BaseRouteFailure> {
        *offset = 0;
        loop {
            if !cls.anonymous.get() {
                break;
            }
            let Some(storage) = cls.storage.get() else {
                break;
            };
            let entity = storage.entity.get().must();
            let owner = entity.owner.get().must();
            if owner.kind != ScopeKind::Class {
                break;
            }
            let object = storage.entity.get_as::<VariableEntity>().must();
            *offset = offset.wrapping_add(crate::compat::cpp_try!(
                self.member_offset(object, location)
            ));
            cls = super::conversions_h::ClassOfRef(owner.entity.get().must().r#type.get().must())
                .must();
        }
        Ok(cls)
    }

    pub fn member_home_offset(
        &self,
        member: &'u VariableEntity,
        location: u32,
    ) -> Result<u64, BaseRouteFailure> {
        let mut anonymous = 0;
        crate::compat::cpp_try!(self.member_home(member, &mut anonymous, location));
        Ok(anonymous.wrapping_add(crate::compat::cpp_try!(
            self.member_offset(member, location)
        )))
    }

    #[inline(never)]
    pub fn function_nothrow(&self, function: &'u FunctionEntity) -> Result<bool, SymbolFailure> {
        if function.noexcept_pending.get() && self.has_analyzer() {
            Ok(crate::compat::cpp_try!(
                self.analyzer().function_nothrow(function)
            ))
        } else {
            Ok(function.nothrow.get())
        }
    }

    #[inline(never)]
    pub fn aggregate_shape(
        &self,
        ty: Option<&'u SemanticType>,
    ) -> Result<super::ir_symbol_model_h::AggregateShape, SymbolFailure> {
        self.aggregate_shape_with(ty.must(), &|owner, leaf| owner.storage_type(leaf))
    }

    #[inline(never)]
    pub fn storage_type(&self, qualified: &'u SemanticType) -> Result<IrType, SymbolFailure> {
        let r#type = qualified.unqualified_type();
        match r#type.kind {
            SemanticTypeKind::Fundamental => {
                let kind = match r#type.fundamental {
                    FundamentalType::Bool
                    | FundamentalType::UnsignedChar
                    | FundamentalType::Char8T => Some(IrTypeKind::U8),
                    FundamentalType::Char => Some(if r#type.layout_flags.plain_char_unsigned() {
                        IrTypeKind::U8
                    } else {
                        IrTypeKind::I8
                    }),
                    FundamentalType::SignedChar => Some(IrTypeKind::I8),
                    FundamentalType::ShortInt => Some(IrTypeKind::I16),
                    FundamentalType::UnsignedShortInt | FundamentalType::Char16T => {
                        Some(IrTypeKind::U16)
                    }
                    FundamentalType::WcharT => {
                        Some(if r#type.layout_flags.target() == Target::AArch64Linux {
                            IrTypeKind::U32
                        } else {
                            IrTypeKind::I32
                        })
                    }
                    FundamentalType::Int => Some(IrTypeKind::I32),
                    FundamentalType::UnsignedInt | FundamentalType::Char32T => {
                        Some(IrTypeKind::U32)
                    }
                    FundamentalType::LongInt => Some(
                        if data_layout(r#type.layout_flags.target()).long_bytes == 4 {
                            IrTypeKind::I32
                        } else {
                            IrTypeKind::I64
                        },
                    ),
                    FundamentalType::UnsignedLongInt => Some(
                        if data_layout(r#type.layout_flags.target()).long_bytes == 4 {
                            IrTypeKind::U32
                        } else {
                            IrTypeKind::I64
                        },
                    ),
                    FundamentalType::LongLongInt | FundamentalType::UnsignedLongLongInt => {
                        Some(IrTypeKind::I64)
                    }
                    FundamentalType::Float | FundamentalType::Float32 => Some(IrTypeKind::F32),
                    FundamentalType::Double
                    | FundamentalType::Float64
                    | FundamentalType::Float32x => Some(IrTypeKind::F64),
                    FundamentalType::LongDouble | FundamentalType::Float64x => {
                        let target = r#type.layout_flags.target();
                        if data_layout(target).long_double_format == ExtendedFloat::Binary64 {
                            return Ok(IrType::scalar(IrTypeKind::F64));
                        }
                        if data_layout(target).long_double_format == ExtendedFloat::Binary128 {
                            return Ok(IrType::object(
                                16,
                                if data_layout(target).long_double_alignment == 8 {
                                    3
                                } else {
                                    4
                                },
                            ));
                        }
                        Some(IrTypeKind::F80)
                    }
                    FundamentalType::Float16
                    | FundamentalType::BFloat16
                    | FundamentalType::StorageHalf => return Ok(IrType::object(2, 1)),
                    FundamentalType::Float128 | FundamentalType::GnuFloat128 => {
                        return Ok(IrType::object(
                            16,
                            if data_layout(r#type.layout_flags.target()).long_double_alignment == 8
                            {
                                3
                            } else {
                                4
                            },
                        ));
                    }
                    FundamentalType::Int128 | FundamentalType::UnsignedInt128 => {
                        Some(IrTypeKind::I128)
                    }
                    FundamentalType::NullptrT => Some(
                        if data_layout(r#type.layout_flags.target()).pointer_bytes == 4 {
                            IrTypeKind::U32
                        } else {
                            IrTypeKind::I64
                        },
                    ),
                    FundamentalType::Void => Some(IrTypeKind::Void),
                    _ => None,
                };
                if let Some(kind) = kind {
                    return Ok(IrType::scalar(kind));
                }
            }
            SemanticTypeKind::Enum => {
                if let Some(entity) = r#type.enum_entity()
                    && let Some(underlying) = entity.underlying.get()
                {
                    return self.storage_type(underlying);
                }
            }
            SemanticTypeKind::BitInt => {
                let storage = super::integral_arithmetic_h::BitIntStorage(r#type);
                return self.storage_type(self.unit_graph().types.fundamental_ref(storage).must());
            }
            SemanticTypeKind::Pointer
            | SemanticTypeKind::BlockPointer
            | SemanticTypeKind::LValueReference
            | SemanticTypeKind::RValueReference
            | SemanticTypeKind::Function => return Ok(self.program_.pointer_type()),
            SemanticTypeKind::MemberPointer => {
                let target = self.program_.target();
                if r#type.element_type().must().kind != SemanticTypeKind::Function {
                    return Ok(AbiWordType(target));
                }
                return Ok(if cxx_abi(target).indirect_member_function {
                    IrType::object(8, 2)
                } else {
                    MemberFunctionBitsType(target)
                });
            }
            SemanticTypeKind::Vector
            | SemanticTypeKind::Complex
            | SemanticTypeKind::Array
            | SemanticTypeKind::Class => {
                if r#type.kind == SemanticTypeKind::Vector
                    && crate::compat::cpp_try!(self.register_vector(r#type))
                {
                    return Ok(IrType::scalar(IrTypeKind::V128));
                }
                let mut size = 0;
                let mut alignment = 0;
                if crate::compat::cpp_try!(self.analyzer().object_layout(
                    qualified,
                    &mut size,
                    &mut alignment,
                )) {
                    let mut log2 = 0u32;
                    while 1u64.wrapping_shl(log2) < alignment {
                        log2 = log2.wrapping_add(1);
                    }
                    return Ok(IrType::object(
                        if size != 0 { size } else { alignment },
                        log2,
                    ));
                }
            }
            _ => {}
        }
        Err(crate::compat::cpp_try!(LoweringError::new(
            0,
            c"a type outside the procedural lowering slice",
        ))
        .into())
    }
}

// Result carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum ReleaseFailure as ReleaseFailureKind {
        Symbol(SymbolFailure),
        Source(super::source_inlining_cpp::SourceInliningFailure),
        Stream(super::allocation_cpp::Error),
    }
}
impl From<SymbolFailure> for ReleaseFailure {
    fn from(e: SymbolFailure) -> Self {
        Self::Symbol(e)
    }
}
impl From<BadAlloc> for ReleaseFailure {
    fn from(e: BadAlloc) -> Self {
        Self::Symbol(e.into())
    }
}
impl From<super::source_inlining_cpp::SourceInliningFailure> for ReleaseFailure {
    fn from(e: super::source_inlining_cpp::SourceInliningFailure) -> Self {
        Self::Source(e)
    }
}
impl From<super::allocation_cpp::Error> for ReleaseFailure {
    fn from(e: super::allocation_cpp::Error) -> Self {
        Self::Stream(e)
    }
}

impl ProgramLowering<'_> {
    #[inline(never)]
    pub fn release_definition(&self, symbol: SymbolId) -> Result<(), ReleaseFailure> {
        self.release_with_boundaries(symbol, || self.state_forward_boundaries(symbol))
    }

    #[inline(never)]
    pub fn state_forward_boundaries(&self, symbol: SymbolId) -> Result<(), SymbolFailure> {
        self.forward_boundaries_with(symbol, |_, pending| Ok(pending.signature))
    }

    fn release_with_boundaries(
        &self,
        symbol: SymbolId,
        boundaries: impl FnOnce() -> Result<(), SymbolFailure>,
    ) -> Result<(), ReleaseFailure> {
        if !self.exceptions_.get() {
            let definition = self.program_.symbol(symbol as usize);
            if definition.kind == SymbolKind::FunctionDefinition
                && self.program_.has_function_body(definition.detail as usize)
            {
                crate::compat::cpp_try!(self.remove_exception_regions(symbol));
            }
        }
        if !self.source_inlining_.try_borrow().must().is_null() {
            let deferred = crate::compat::cpp_try!(
                self.source_inlining_
                    .try_borrow_mut()
                    .must()
                    .get_mut()
                    .must()
                    .defer(&self.program_, symbol)
            );
            if deferred {
                return Ok(());
            }
        }
        if !self.streaming() || !self.object_mode_.get() {
            crate::compat::cpp_try!(self.completed_.push(symbol));
        }
        if !self.streaming() {
            return Ok(());
        }
        if self.stream_needs_boundaries() {
            crate::compat::cpp_try!(boundaries());
        }
        crate::compat::cpp_try!(self.stream_append(symbol));
        let detail = self.program_.symbol(symbol as usize).detail;
        self.program_.reset_function_body(detail as usize);
        Ok(())
    }

    // An active unit can resolve an unrecorded signature from its semantic graph.
    fn forward_boundaries_with(
        &self,
        symbol: SymbolId,
        signature_of: impl Fn(usize, &PendingDeclaration) -> Result<u32, SymbolFailure>,
    ) -> Result<(), SymbolFailure> {
        let detail = self.program_.symbol(symbol as usize).detail as usize;
        let mut i = 0usize;
        loop {
            let next_callee = self.program_.with_program(|p| {
                let body = p.functions[detail].body.get().must();
                let instructions = &body.instructions;
                while i < instructions.len() {
                    let inst = instructions[i];
                    i += 1;
                    if inst.op != Opcode::Call
                        || inst.flags & IF_SIGNATURE.0 != 0
                        || !inst.ops[0].is(ValueKind::Symbol)
                    {
                        continue;
                    }
                    let callee = inst.ops[0].index;
                    if p.symbols[callee as usize].kind != SymbolKind::Unresolved
                        || p.forward_boundary(callee) != kNoId
                    {
                        continue;
                    }
                    return Some(callee);
                }
                None
            });
            let Some(callee) = next_callee else {
                break;
            };
            let index = if (callee as usize) < self.pending_index_.len() {
                self.pending_index_.at(callee as usize)
            } else {
                0
            };
            if index == 0 || !self.pending_.at(index as usize - 1).function {
                continue;
            }
            let at_index = index as usize - 1;
            let pending = self.pending_.at(at_index);
            let signature = crate::compat::cpp_try!(signature_of(at_index, &pending));
            if signature != kNoId {
                crate::compat::cpp_try!(self.program_.set_forward_boundary(callee, signature));
                self.program_.set_symbol_forward_metadata(
                    callee as usize,
                    pending.metadata.facts.linkage,
                    pending.metadata.object,
                );
            }
        }
        Ok(())
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn release_definition(&self, symbol: SymbolId) -> Result<(), ReleaseFailure> {
        self.release_with_boundaries(symbol, || self.state_forward_boundaries(symbol))
    }

    #[inline(never)]
    pub fn state_forward_boundaries(&self, symbol: SymbolId) -> Result<(), SymbolFailure> {
        self.forward_boundaries_with(symbol, |at_index, pending| {
            if pending.signature == kNoId
                && let Some(entity) = self.pending_entity(at_index)
            {
                let signature = crate::compat::cpp_try!(self.function_signature(
                    entity,
                    false,
                    pending.variant,
                ));
                let mut updated = self.pending_.at(at_index);
                updated.signature = signature;
                self.pending_.set_at(at_index, updated);
            }
            Ok(self.pending_.at(at_index).signature)
        })
    }
}

impl ProgramLowering<'_> {
    pub fn terminate_function(&self) -> Result<SymbolId, SymbolFailure> {
        if self.std_terminate_.get() != kNoId {
            return Ok(self.std_terminate_.get());
        }
        let spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"std_terminate"));
        self.std_terminate_.set(crate::compat::cpp_try!(
            self.new_symbol(spelling.as_bytes())
        ));
        drop(spelling);
        let mut ending = super::lowir_program_h::Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 0,
            result: super::lowir_types_h::Type::scalar(super::lowir_types_h::TypeKind::Void),
            boundary: super::lowir_program_h::BoundaryMetadata::default(),
        };
        ending.boundary.unwind = super::ir_symbol_model_h::CUM_NO;
        ending.boundary.returns = super::ir_symbol_model_h::CRM_NORETURN;
        let signature = crate::compat::cpp_try!(self.program_.add_signature(&ending));
        crate::compat::cpp_try!(self.program_.declare_function(
            self.std_terminate_.get(),
            SymbolKind::FunctionDeclaration,
            signature,
        ));
        self.program_.set_symbol_role(
            self.std_terminate_.get() as usize,
            super::ir_symbol_model_h::SR_TERMINATE,
        );
        self.program_.set_symbol_binding(
            self.std_terminate_.get() as usize,
            super::ir_symbol_model_h::SBM_STRONG,
        );
        let object = crate::compat::cpp_try!(self.intern_bytes(&b"_ZSt9terminatev\0"[..15]));
        self.program_
            .set_symbol_object(self.std_terminate_.get() as usize, object);
        Ok(self.std_terminate_.get())
    }

    #[inline(never)]
    pub fn terminate_helper(&self) -> Result<SymbolId, SymbolFailure> {
        if self.terminate_helper_.get() != kNoId {
            return Ok(self.terminate_helper_.get());
        }
        let pointer = self.program_.pointer_type();
        crate::compat::cpp_try!(self.runtime_function(RuntimeFunction::BeginCatch));
        crate::compat::cpp_try!(self.terminate_function());
        let spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"cppgm_call_terminate"));
        self.terminate_helper_.set(crate::compat::cpp_try!(
            self.new_symbol(spelling.as_bytes())
        ));
        drop(spelling);
        let mut helper = super::lowir_program_h::Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 1,
            result: super::lowir_types_h::Type::scalar(super::lowir_types_h::TypeKind::Void),
            boundary: super::lowir_program_h::BoundaryMetadata::default(),
        };
        let exception = super::lowir_program_h::Parameter {
            name: crate::compat::cpp_try!(self.intern_bytes(&b"exception_object"[..16])),
            r#type: pointer,
            metadata: super::ir_symbol_model_h::ParameterMetadata::default(),
        };
        crate::compat::cpp_try!(self.program_.push_parameter(exception));
        helper.boundary.unwind = super::ir_symbol_model_h::CUM_NO;
        helper.boundary.returns = super::ir_symbol_model_h::CRM_NORETURN;
        let signature = crate::compat::cpp_try!(self.program_.add_signature(&helper));
        crate::compat::cpp_try!(self.program_.declare_function(
            self.terminate_helper_.get(),
            SymbolKind::FunctionDefinition,
            signature,
        ));
        self.program_.set_symbol_binding(
            self.terminate_helper_.get() as usize,
            super::ir_symbol_model_h::SBM_INTERNAL,
        );
        self.program_.or_symbol_flags(
            self.terminate_helper_.get() as usize,
            super::ir_symbol_model_h::SF_NO_INLINE.0,
        );
        self.terminate_pending_.set(true);
        Ok(self.terminate_helper_.get())
    }

    #[inline(never)]
    pub fn anonymous_object<'u>(decl: Node<'u, Decl>) -> Option<GraphRef<'u, VariableEntity>> {
        if decl.kind == DeclKind::Class {
            let specifier = &decl
                .cast::<super::ast_declarations_h::ClassDecl>()
                .get()
                .specifier;
            if specifier.kind == DeclSpecKind::Class
                && let Some(cls) = specifier.class_specifier()
                && let Some(storage) = cls.get().storage.get()
            {
                return storage.entity.handle()?.downcast::<VariableEntity>();
            }
            return None;
        }
        if decl.kind != DeclKind::Simple {
            return None;
        }
        for specifier in decl.cast::<SimpleDecl>().get().specifiers.as_slice() {
            if specifier.kind == DeclSpecKind::Class
                && let Some(cls) = specifier.class_specifier()
                && let Some(storage) = cls.get().storage.get()
            {
                return storage.entity.handle()?.downcast::<VariableEntity>();
            }
        }
        None
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn default_argument(
        &self,
        function: &'u FunctionEntity,
        index: u32,
    ) -> Result<Option<Node<'u, super::ast_expressions_h::Expr>>, SymbolFailure> {
        Ok(crate::compat::cpp_try!(
            self.analyzer().default_argument(function, index)
        ))
    }

    #[inline(never)]
    pub fn destructor_does_nothing(
        &self,
        entity: &'u ClassEntity,
        contained: bool,
    ) -> Result<bool, BadAlloc> {
        let Some(destructor) = entity.destructor.get() else {
            return Ok(true);
        };
        if destructor.trivial.get() {
            return Ok(true);
        }
        if entity.polymorphic.get() && !contained {
            return Ok(false);
        }
        let key = ptr::from_ref(entity).cast();
        let known = if entity.polymorphic.get() {
            self.contained_destructors_.find(key)
        } else {
            self.inert_destructors_.find(key)
        };
        if known != PointerMap::kMissing {
            return Ok(known == 1);
        }
        if entity.polymorphic.get() {
            crate::compat::cpp_try!(self.contained_destructors_.set(key, 2));
        } else {
            crate::compat::cpp_try!(self.inert_destructors_.set(key, 2));
        }
        let union_class = entity.key.get() == super::token_kind_h::TokenKind::KW_UNION;
        if union_class && destructor.implicit.get() {
            if entity.polymorphic.get() {
                crate::compat::cpp_try!(self.contained_destructors_.set(key, 1));
            } else {
                crate::compat::cpp_try!(self.inert_destructors_.set(key, 1));
            }
            return Ok(true);
        }
        let mut inert = !destructor.deleted.get();
        if inert
            && !destructor.implicit.get()
            && !destructor.defaulted.get()
            && !destructor.synthesized.get()
        {
            inert = destructor.body.borrow().is_some_and(|body| {
                body.try_block.is_null() && body.body.get().must().items.empty()
            });
        }
        let mut base = entity.bases.get();
        while inert && let Some(current) = base {
            inert = crate::compat::cpp_try!(
                self.destructor_does_nothing(current.base.get().must(), true)
            );
            base = current.next.get();
        }
        let mut member = entity.members.get();
        while inert && let Some(current) = member {
            let mut ty = current.variable.get().must().r#type.get().must();
            while ty.kind == SemanticTypeKind::Array {
                ty = ty.element_type().must();
            }
            let cls = if ty.is_reference() {
                None
            } else {
                super::conversions_h::ClassOfRef(ty)
            };
            inert = cls.is_none()
                || crate::compat::cpp_try!(self.destructor_does_nothing(cls.must(), true));
            member = current.next.get();
        }
        let mark = if inert { 1 } else { 2 };
        if entity.polymorphic.get() {
            crate::compat::cpp_try!(self.contained_destructors_.set(key, mark));
        } else {
            crate::compat::cpp_try!(self.inert_destructors_.set(key, mark));
        }
        Ok(inert)
    }

    #[inline(never)]
    pub fn inline_copy(&self, mut function: &'u FunctionEntity) -> Result<SymbolId, SymbolFailure> {
        if let Some(denoted) = function.denotes.get() {
            function = denoted;
        }
        let copied = !function.constructor.get()
            && !function.destructor.get()
            && !function.is_virtual.get()
            && (function.is_inline.get() || function.instantiated.get())
            && !Analyzer::InstantiationSuppressed_function(function)
            && (!function.instantiated.get()
                || crate::compat::cpp_try!(self.analyzer().instantiate_definition_ref(function)))
            && !function.body.is_null();
        if !copied {
            crate::compat::cpp_try!(self.demand(function, EntryVariant::Complete));
            return self.function_symbol(function);
        }
        let key = ptr::from_ref(function).cast();
        let known = self.inline_copies_.find(key);
        if known != PointerMap::kMissing {
            return Ok(known);
        }
        // C++ rvalue string + literal appends into the returned owner.
        let mut object =
            crate::compat::cpp_try!(self.function_object(function, EntryVariant::Complete));
        crate::compat::cpp_try!(object.append(b".always_inline"));
        let symbol = {
            let mut spelling = crate::compat::cpp_try!(self.function_spelling(function));
            crate::compat::cpp_try!(spelling.append(b".always_inline"));
            crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()))
        };
        let object_name = crate::compat::cpp_try!(self.local_object(object.as_bytes(), false));
        self.symbol_objects_.set_at(symbol as usize, object_name);
        crate::compat::cpp_try!(self.inline_copies_.set(key, symbol));
        let mut metadata = crate::compat::cpp_try!(self.function_metadata(function, symbol));
        metadata.facts.binding = super::ir_symbol_model_h::SBM_INTERNAL;
        let pending = PendingDeclaration {
            symbol,
            function: true,
            variant: EntryVariant::Complete,
            signature: kNoId,
            typed: false,
            r#type: IrType::scalar(IrTypeKind::Void),
            metadata,
            defined_here: false,
        };
        crate::compat::cpp_try!(self.set_pending(symbol, &pending, Some(function)));
        crate::compat::cpp_try!(self.pending_copies_.push((function, symbol)));
        Ok(symbol)
    }

    pub fn base_offset(
        &self,
        derived: &'u ClassEntity,
        base: &'u ClassEntity,
        location: u32,
    ) -> Result<u64, BaseRouteFailure> {
        let mut offset = 0;
        if !crate::compat::cpp_try!(self.base_path_offset(derived, base, &mut offset, location)) {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a conversion to a class that is not a base",
            ))
            .into());
        }
        Ok(offset)
    }

    pub fn callee_nothrow(
        &self,
        callee: Option<Node<'u, super::ast_expressions_h::Expr>>,
    ) -> Result<bool, SymbolFailure> {
        Ok(self.has_analyzer()
            && callee.is_some()
            && crate::compat::cpp_try!(self.analyzer().callee_nothrow(callee.must())))
    }

    pub fn read_through_storage(
        &self,
        variable: Option<&'u VariableEntity>,
    ) -> Result<bool, SymbolFailure> {
        Ok(variable.is_some()
            && self.has_analyzer()
            && self
                .analyzer()
                .read_through_storage(ptr::from_ref(variable.must())))
    }

    pub fn call_naming_class(
        &self,
        call: Node<'u, super::ast_expressions_h::CallExpr>,
    ) -> Result<Option<&'u ClassEntity>, SymbolFailure> {
        Ok(if self.has_analyzer() {
            self.analyzer().member_naming_class_ref(call.upcast())
        } else {
            None
        })
    }

    pub fn member_naming_class(
        &self,
        access: Node<'u, super::ast_expressions_h::Expr>,
    ) -> Result<Option<&'u ClassEntity>, SymbolFailure> {
        Ok(if self.has_analyzer() {
            self.analyzer().member_naming_class_ref(access)
        } else {
            None
        })
    }

    #[inline(never)]
    pub fn aggregate_helper(
        &self,
        entity: &'u ClassEntity,
        count: u32,
        cv: u32,
    ) -> Result<u32, SymbolFailure> {
        let key = ptr::from_ref(entity).cast();
        let latest = self.helper_index_.find(key);
        let mut shapes = 0u32;
        let mut index = if latest == PointerMap::kMissing {
            0
        } else {
            latest
        };
        while index != 0 {
            let helper = self.aggregate_helpers_.at(index as usize - 1);
            if helper.count == count && helper.cv == cv {
                return Ok(helper.symbol);
            }
            shapes += 1;
            index = helper.previous;
        }
        let mut spelling = ByteString::new();
        crate::compat::cpp_try!(self.qualified_spelling(entity.base.owner.get(), &mut spelling));
        let label = if let Some(name) = entity.base.name.borrow() {
            Some(name.spelling_cstr().to_bytes())
        } else {
            entity.label.as_cstr().map(|s| s.to_bytes())
        };
        // The pinned std::string constructor throws when the class has
        // neither a name nor a generated label.
        let Some(label) = label else {
            let error = crate::compat::RuntimeError::new(
                b"basic_string: construction from null is not valid",
            )?;
            return Err(StringError::Length(error).into());
        };
        let mut suffix = crate::compat::cpp_try!(ByteString::from_bytes(label));
        crate::compat::cpp_try!(suffix.append(b"__"));
        crate::compat::cpp_try!(suffix.append(label));
        crate::compat::cpp_try!(suffix.append(b"__aggregate"));
        crate::compat::cpp_try!(spelling.append(suffix.as_bytes()));
        drop(suffix);
        if shapes != 0 {
            let mut suffix =
                crate::compat::cpp_try!(decimal::unsigned(u64::from(shapes.wrapping_add(1))));
            crate::compat::cpp_try!(suffix.insert_prefix(b"__sym"));
            crate::compat::cpp_try!(spelling.append(suffix.as_bytes()));
        }
        let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        crate::compat::cpp_try!(self.aggregate_helpers_.push(AggregateHelper {
            entity,
            count,
            cv,
            symbol,
            previous: if latest == PointerMap::kMissing {
                0
            } else {
                latest
            },
        }));
        crate::compat::cpp_try!(
            self.helper_index_
                .set(key, self.aggregate_helpers_.len() as u32)
        );
        let mut signature = super::lowir_program_h::Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 1,
            result: IrType::scalar(IrTypeKind::Void),
            boundary: Default::default(),
        };
        let mut self_parameter = super::lowir_program_h::Parameter {
            name: self.this_name_,
            r#type: self.program_.pointer_type(),
            metadata: Default::default(),
        };
        self_parameter.metadata.object_bytes =
            crate::compat::cpp_try!(self.size_of(entity.base.r#type.get().must(), 0));
        crate::compat::cpp_try!(self.program_.push_parameter(self_parameter));
        let mut taken = 0;
        let mut member = entity.members.get();
        while let Some(current) = member
            && taken < count
        {
            let variable = current.variable.get().must();
            let Some(ident) = variable.name.borrow() else {
                member = current.next.get();
                continue;
            };
            taken += 1;
            let text = ident.spelling_cstr().to_bytes();
            let name = crate::compat::cpp_try!(self.intern_bytes(text));
            let var_ty = variable.r#type.get().must();
            let mut parameter = super::lowir_program_h::Parameter {
                name,
                r#type: if var_ty.kind == SemanticTypeKind::Array || var_ty.is_reference() {
                    self.program_.pointer_type()
                } else {
                    crate::compat::cpp_try!(self.storage_type(var_ty))
                },
                metadata: Default::default(),
            };
            if needs_aggregate_shape(self.program_.target())
                && (parameter.r#type.is_object() || self.aarch64_member_pointer_pair(var_ty))
            {
                parameter.metadata.shape =
                    crate::compat::cpp_try!(self.aggregate_shape(Some(var_ty)));
            }
            if var_ty.is_reference() {
                let reference = crate::compat::cpp_try!(self.parameter_for(var_ty, name));
                parameter.metadata.pass = reference.metadata.pass;
                parameter.metadata.object_bytes = reference.metadata.object_bytes;
            }
            crate::compat::cpp_try!(self.program_.push_parameter(parameter));
            signature.parameter_count += 1;
            member = current.next.get();
        }
        signature.result = IrType::scalar(IrTypeKind::Void);
        signature.boundary.unwind = super::ir_symbol_model_h::CUM_NO;
        let signature = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        crate::compat::cpp_try!(self.program_.declare_function(
            symbol,
            SymbolKind::FunctionDefinition,
            signature,
        ));
        self.program_
            .set_symbol_binding(symbol as usize, super::ir_symbol_model_h::SBM_INTERNAL);
        Ok(symbol)
    }

    pub fn root_destructor(&self, destructor: &'u FunctionEntity) -> Result<(), SymbolFailure> {
        crate::compat::cpp_try!(self.demand(destructor, EntryVariant::Complete));
        if ProgramLowering::HiddenBaseParameters(destructor, EntryVariant::Base) {
            crate::compat::cpp_try!(self.demand_base_entry(destructor));
        }
        crate::compat::cpp_try!(
            self.rooted_destructors_
                .set(ptr::from_ref(destructor).cast(), 1)
        );
        let symbol = crate::compat::cpp_try!(self.function_symbol(destructor));
        if self.program_.symbol(symbol as usize).kind == SymbolKind::FunctionDefinition {
            self.program_
                .or_symbol_flags(symbol as usize, super::ir_symbol_model_h::SF_OBJECT_ROOT.0);
        }
        Ok(())
    }
}

// Result carries the zero-sized marker; the thrown object is the kind.
crate::compat::thrown_exception! {
    #[derive(Debug)]
    pub enum ProgramFailure as ProgramFailureKind {
        Symbol(SymbolFailure),
        Emission(EmissionFailure),
        Release(ReleaseFailure),
        Debug(DebugFailure),
        Asm(super::asm_data_lowering_cpp::AsmDataLoweringFailure),
        Stream(super::allocation_cpp::Error),
    }
}
impl From<SymbolFailure> for ProgramFailure {
    fn from(e: SymbolFailure) -> Self {
        Self::Symbol(e)
    }
}
impl From<EmissionFailure> for ProgramFailure {
    fn from(e: EmissionFailure) -> Self {
        Self::Emission(e)
    }
}
impl From<ReleaseFailure> for ProgramFailure {
    fn from(e: ReleaseFailure) -> Self {
        Self::Release(e)
    }
}
impl From<DebugFailure> for ProgramFailure {
    fn from(e: DebugFailure) -> Self {
        Self::Debug(e)
    }
}
impl From<super::asm_data_lowering_cpp::AsmDataLoweringFailure> for ProgramFailure {
    fn from(e: super::asm_data_lowering_cpp::AsmDataLoweringFailure) -> Self {
        Self::Asm(e)
    }
}
impl From<super::allocation_cpp::Error> for ProgramFailure {
    fn from(e: super::allocation_cpp::Error) -> Self {
        Self::Stream(e)
    }
}
impl From<BadAlloc> for ProgramFailure {
    fn from(e: BadAlloc) -> Self {
        Self::Symbol(e.into())
    }
}
impl From<StringError> for ProgramFailure {
    fn from(e: StringError) -> Self {
        Self::Symbol(e.into())
    }
}
impl From<GraphError> for ProgramFailure {
    fn from(e: GraphError) -> Self {
        Self::Symbol(e.into())
    }
}
impl From<AnalyzerFailure> for ProgramFailure {
    fn from(e: AnalyzerFailure) -> Self {
        Self::Symbol(e.into())
    }
}
impl From<LoweringError> for ProgramFailure {
    fn from(e: LoweringError) -> Self {
        Self::Symbol(e.into())
    }
}

fn EquivalentEntries(graph: &SemanticGraph<'_>, function: &FunctionEntity) -> bool {
    if !(function.constructor.get() || function.destructor.get())
        || function.trivial.get()
        || function.implicit.get()
        || function.synthesized.get()
        || function.noreturn().get()
        || function.body.is_null()
        || !function.defined.get()
    {
        return false;
    }
    let Some(owner_entity) = function.base.owner.get().and_then(|o| o.entity.get()) else {
        return false;
    };
    let Some(owner) = super::conversions_h::ClassOfRef(owner_entity.r#type.get().must()) else {
        return false;
    };
    if !owner.complete.get() || VirtualBaseCount(owner) != 0 {
        return false;
    }
    let attributes = graph.symbol_attributes_copy(ptr::from_ref(function).cast());
    attributes.is_none_or(|a| !a.weak)
}

fn HasExternSpecifier(specifiers: &[DeclSpecifier]) -> bool {
    for specifier in specifiers {
        if specifier.kind == DeclSpecKind::Keyword
            && specifier.keyword == super::token_kind_h::TokenKind::KW_EXTERN
        {
            return true;
        }
    }
    false
}

pub(super) struct LifetimeHook<'p, 'a, 'u> {
    owner: &'p UnitLowering<'p, 'a, 'u>,
    row: super::semantic_unit_h::LifetimeFunction<'u>,
}

impl LifetimeHook<'_, '_, '_> {
    pub(super) fn priority(&self) -> u32 {
        self.row.priority
    }

    pub(super) fn resolve(&self) -> Result<Option<SymbolId>, SymbolFailure> {
        if self.row.function.body.is_null() {
            return Ok(None);
        }
        crate::compat::cpp_try!(self.owner.demand(self.row.function, EntryVariant::Complete));
        Ok(Some(self.owner.function_symbol(self.row.function)?))
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub(super) fn pending_lifetime_hooks(
        &self,
        shutdown: bool,
    ) -> Result<Option<(bool, impl Iterator<Item = LifetimeHook<'_, 'a, 'u>>)>, BadAlloc> {
        let graph = self.unit_graph();
        let list = if shutdown {
            &graph.shutdown_functions
        } else {
            &graph.startup_functions
        };
        if list.entries.is_empty() {
            return Ok(None);
        }
        let target = self.program_.target();
        let register_callback =
            shutdown && (is_wasm(target) || super::target_model_h::is_darwin(target));
        let mut functions = Vec::new();
        functions
            .try_reserve_exact(list.entries.len())
            .map_err(|_| BadAlloc)?;
        list.entries.copy_tail_to(0, &mut functions)?;
        crate::compat::stable_sort::stable_sort(&mut functions, |a, b| a.priority < b.priority);
        Ok(Some((
            register_callback,
            functions
                .into_iter()
                .map(move |row| LifetimeHook { owner: self, row }),
        )))
    }

    pub(super) fn publish_shutdown_registration(
        &self,
        symbol: SymbolId,
        callback: SymbolId,
        dso: SymbolId,
        registrar: SymbolId,
        darwin: bool,
        result: IrType,
    ) -> Result<(), ProgramFailure> {
        crate::compat::cpp_try!(self.program_.with_temporary_builder(symbol, |builder| {
            super::lower_startup_functions_cpp::build_shutdown_body(
                builder,
                self.entry_name(),
                callback,
                dso,
                registrar,
                darwin,
                result,
            )
        }));
        self.release_definition(symbol)?;
        Ok(())
    }
}

type AliasEntity<'u> = GraphRef<'u, Entity>;
type AliasSymbols = (NameId, SymbolId, SymbolId);

/// One call of lower_unit, after clearing the previous unit's scratch rows
/// and before releasing the published syntax and semantic owners. There is
/// no constructor available to other modules.
pub(super) struct SourceAliasLowering<'p, 'a, 'u> {
    owner: &'p UnitLowering<'p, 'a, 'u>,
}

impl<'p, 'a, 'u> SourceAliasLowering<'p, 'a, 'u> {
    pub(super) fn owner(&self) -> &'p UnitLowering<'p, 'a, 'u> {
        self.owner
    }

    pub(super) fn graph(&self) -> &'p SemanticGraph<'u> {
        self.owner.unit_graph()
    }

    pub(super) fn remember(
        &self,
        entity: AliasEntity<'u>,
        target: AliasEntity<'u>,
    ) -> Result<(), BadAlloc> {
        self.owner
            .source_object_aliases_
            .push(SourceAliasRow { entity, target })
    }

    pub(super) fn prepared_len(&self) -> usize {
        self.owner.source_object_aliases_.len()
    }

    pub(super) fn alias_object_name(
        &self,
        entity: AliasEntity<'u>,
    ) -> Result<Option<ByteString>, SymbolFailure> {
        if entity.kind() == super::entity_records_h::EntityKind::Function {
            let f = entity.cast::<FunctionEntity>();
            if f.templ.is_null() {
                return Ok(Some(
                    self.owner
                        .function_object(f.get(), EntryVariant::Complete)?,
                ));
            }
        } else if entity.kind() == super::entity_records_h::EntityKind::Variable {
            let v = entity.cast::<VariableEntity>();
            return Ok(Some(self.owner.variable_object(v.get())?));
        }
        Ok(None)
    }

    pub(super) fn c_alias_types_match(
        &self,
        left: AliasEntity<'u>,
        right: AliasEntity<'u>,
    ) -> Result<bool, BadAlloc> {
        let rules =
            super::conversions_h::ConversionRules::<BadAlloc>::new(self.owner.analyzer().types_);
        rules.c_type_compatible(
            left.get().r#type.get().must(),
            right.get().r#type.get().must(),
            true,
        )
    }

    pub(super) fn alias_symbols_at(&self, i: usize) -> Result<AliasSymbols, ProgramFailure> {
        let row = self.owner.source_object_aliases_.at(i);
        let entity = row.entity;
        let target = row.target;
        if target.kind() == super::entity_records_h::EntityKind::Function {
            let own = entity.cast::<FunctionEntity>().get();
            let body = target.cast::<FunctionEntity>().get();
            let source = crate::compat::cpp_try!(self.owner.function_symbol(own));
            let destination = crate::compat::cpp_try!(self.owner.function_symbol(body));
            let object = crate::compat::cpp_try!(self.owner.function_metadata(own, source)).object;
            crate::compat::cpp_try!(self.owner.demand(body, EntryVariant::Complete));
            crate::compat::cpp_try!(self.owner.emit_demanded());
            Ok((object, source, destination))
        } else {
            let own = entity.cast::<VariableEntity>().get();
            let target = target.cast::<VariableEntity>().get();
            let source = crate::compat::cpp_try!(self.owner.variable_symbol(own));
            let destination = crate::compat::cpp_try!(self.owner.variable_symbol(target));
            let object = crate::compat::cpp_try!(self.owner.variable_metadata(own, source)).object;
            Ok((object, source, destination))
        }
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn compound_literal(
        &self,
        expr: Node<'u, super::ast_expressions_h::FunctionalCastExpr>,
    ) -> Result<SymbolId, SymbolFailure> {
        self.lower_static_compound(
            expr,
            |ty, element, data| {
                if let Some(element) = element
                    && crate::compat::cpp_try!(self.static_element(ty, element, data))
                {
                    Ok(Some(ty))
                } else {
                    Ok(None)
                }
            },
            |ty, location| Ok(self.alignment_of(ty, location)?),
            |ty, data| {
                let symbol = self.static_temporary(ty, Some(data))?;
                self.compound_globals_.set(expr.as_ptr().cast(), symbol)?;
                Ok(symbol)
            },
            |ty| Ok(self.readonly_object(ty)?),
            |symbol, mode| self.program_.set_symbol_storage(symbol as usize, mode),
        )
    }
}

#[path = "definitions/emission.rs"]
mod emission;
