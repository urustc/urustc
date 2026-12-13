use super::*;
impl<'a> ProgramLowering<'a> {
    #[inline(never)]
    pub fn lower_unit<'u>(
        &self,
        unit: super::super::ast_record_contracts::ParsedTree<'u>,
        graph: &SemanticGraph<'u>,
        analyzer: &mut crate::compat::initialized_fields::Stationary<'_, Analyzer<'u>>,
    ) -> Result<(), ProgramFailure> {
        let unit = unit.as_node();
        let analyzer = analyzer.shared_ref();
        crate::compat::cpp_try!(self.define_unit_thread_local_init());
        let marker = 0u8;
        self.stack_base_.set(ptr::addr_of!(marker) as usize);
        let mut lowering = self.enter_unit(graph, analyzer);
        lowering.program_.set_target(graph.types.target());
        lowering.program_.set_explicit_target(
            super::super::target_model_h::describe(lowering.program_.target()).architecture
                != super::super::target_model_h::Architecture::X86_64,
        );
        if lowering.program_.explicit_target() {
            lowering.program_.set_exception_abi(ExceptionAbi::Cxx);
        }
        lowering.may_alias_kinds_.set(0);
        for i in 0..graph.may_alias_types.len() {
            let ty = graph.may_alias_types.at(i);
            let operand = 1u64 << crate::compat::cpp_try!(lowering.storage_type(ty)).kind().0;
            lowering
                .may_alias_kinds_
                .set(lowering.may_alias_kinds_.get() | operand);
        }
        lowering.positions_.set(if lowering.debug_locations_.get() {
            analyzer.source_positions()
        } else {
            None
        });
        if lowering.positions_.get().is_some() && lowering.debug_types_.get() {
            crate::compat::cpp_try!(lowering.program_.ensure_debug());
            let debug = crate::compat::cpp_try!(Owned::try_new_with(|| Ok::<_, BadAlloc>(
                super::super::debug_info_h::DebugInfo::new()
            )));
            lowering
                .source_debug_
                .try_borrow_mut()
                .must()
                .reset(Some(debug));
        }
        crate::compat::cpp_try!(lowering.debug_file_.clear_string());
        lowering.debug_file_name_.set(0);
        lowering.symbols_.clear();
        ProgramLowering::delete_c_array_images(
            &mut lowering.c_array_images_.try_borrow_mut().must(),
        );
        lowering.c_constant_index_.clear();
        lowering.demanded_c_constants_.clear();
        // Assembly can name a constant that has no typed source reference.
        lowering.defer_c_constants_.set(
            lowering.c_constant_demand_.get()
                && analyzer.c_source()
                && unit.assembly_declarations == 0
                && !unit.has_inline_assembly,
        );
        lowering.inline_copies_.clear();
        lowering.predefined_symbols_.clear();
        lowering.compound_globals_.clear();

        crate::compat::cpp_try!(Self::clear_unit_caches(&lowering));

        if lowering.string_object_count_.get() != 0 {
            let size = lowering.string_objects_.len();
            crate::compat::cpp_try!(
                lowering
                    .string_objects_
                    .assign(size, StringObject { hash: 0, symbol: 0 })
            );
        }
        lowering.string_object_count_.set(0);
        crate::compat::cpp_try!(lowering.abi_graph_.reset());
        let encoder = crate::compat::cpp_try!(lowering.abi_graph_.new_encoder());
        lowering
            .encoder_
            .try_borrow_mut()
            .must()
            .reset(Some(encoder));
        lowering.abi_types_.clear();

        lowering.class_names_.clear();
        lowering.placeholder_nodes_.clear();
        lowering.parameter_declarations_.clear();
        lowering.head_declaration_index_.clear();
        lowering.head_declarations_.clear();
        lowering.localities_.clear();
        lowering.unnamed_ordinals_.clear();
        lowering.anonymous_ordinals_.clear();
        lowering.anonymous_counts_.clear();
        lowering.anonymous_total_.set(0);
        lowering.local_discriminators_.clear();
        crate::compat::cpp_try!(lowering.local_name_counts_.clear());
        lowering.local_class_heads_.clear();
        lowering.local_class_next_.clear();
        lowering.local_classes_linked_.set(false);
        lowering.shared_locals_.clear();
        lowering.label_identities_.clear();
        lowering.class_spelling_index_.clear();
        lowering.class_spellings_.try_borrow_mut().must().clear();
        lowering.constexpr_images_.try_borrow_mut().must().clear();
        lowering.local_static_index_.clear();
        lowering.local_statics_.clear();

        if let Some(init) = crate::compat::cpp_try!(lowering.restore_init_if_present()) {
            init.begin_unit();
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            lowering
                .counters_
                .units
                .set(lowering.counters_.units.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = lowering.counters_.units.get();
                counter.pre_increment();
                lowering.counters_.units.set(counter);
            }
        }
        let first_pending = lowering.first_pending_;
        lowering
            .assembly_environment_base_
            .set(lowering.program_.assembly_globals_len());
        if unit.assembly_declarations != 0 {
            crate::compat::cpp_try!(lowering.assembly_declarations(&unit.get().declarations));
        }
        let source_aliases = SourceAliasLowering { owner: &lowering };
        if graph.object_alias_count() != 0 {
            crate::compat::cpp_try!(source_aliases.prepare_source_object_aliases(unit.get()));
        }
        for &decl in unit.get().declarations.as_nodes() {
            let decl = decl.must();
            crate::compat::cpp_try!(lowering.declaration(decl));
            if graph.unnamed_member_definitions.get() {
                crate::compat::cpp_try!(lowering.name_deferred_members(decl));
            }
        }
        if !lowering.source_object_aliases_.is_empty() {
            crate::compat::cpp_try!(source_aliases.emit_source_object_aliases());
        }
        crate::compat::cpp_try!(lowering.startup_functions());
        let mut node = graph.root_demands.get();
        while let Some(current) = node {
            let function = current.function.get().must();
            if function.constructor.get() && !function.delegation.is_null() {
                crate::compat::cpp_try!(lowering.demand(function, EntryVariant::Complete));
            }
            node = current.next.get();
        }
        let mut i = analyzer.argument_demand_head(None);
        while i != 0 {
            let demand = analyzer.argument_demand(i);
            if !lowering.object_mode_.get() || demand.function.used().get() {
                crate::compat::cpp_try!(lowering.demand(demand.function, EntryVariant::Complete));
            }
            i = demand.previous;
        }
        crate::compat::cpp_try!(lowering.emit_demanded());
        let instances_len = analyzer.explicit_instantiations_len();
        for i in 0..instances_len {
            let function = analyzer.explicit_instantiation_at(i);
            if (function.constructor.get() || function.destructor.get())
                && ProgramLowering::HiddenBaseParameters(function, EntryVariant::Base)
            {
                crate::compat::cpp_try!(lowering.demand(function, EntryVariant::Base));
            }
            crate::compat::cpp_try!(lowering.demand(function, EntryVariant::Complete));
        }
        for i in 0..analyzer.explicit_class_instantiations_len() {
            crate::compat::cpp_try!(
                lowering.class_table(Some(analyzer.explicit_class_instantiation_at(i)))
            );
        }
        crate::compat::cpp_try!(lowering.emit_demanded());
        let mut i = 0;
        while i < analyzer.demanded_variables_len() {
            let variable = analyzer.demanded_variable_at(i);
            if lowering.host_objects_.get()
                && !variable.templ.get().must().explicit_definition.get()
                && variable.constant.get() == super::super::entity_records_h::ConstantState::Value
                && !variable.base.r#type.get().must().is_reference()
            {
                i += 1;
                continue;
            }
            crate::compat::cpp_try!(lowering.variable_symbol(variable));
            crate::compat::cpp_try!(lowering.emit_demanded());
            i += 1;
        }
        if !lowering.demanded_c_constants_.is_empty() {
            lowering.emit_demanded_c_constants()?;
        }
        for i in 0..lowering.held_definitions_.len() {
            crate::compat::cpp_try!(lowering.release_definition(lowering.held_definitions_.at(i)));
        }
        lowering.held_definitions_.clear();
        crate::compat::cpp_try!(lowering.state_pending_signatures(first_pending));
        ProgramLowering::delete_c_array_images(
            &mut lowering.c_array_images_.try_borrow_mut().must(),
        );
        crate::compat::cpp_try!(
            lowering.demand_source_debug(|debug, owner| debug.finish(owner, graph.global.get()))
        );
        lowering.source_debug_.try_borrow_mut().must().reset(None);
        lowering.save_init_state();
        Ok(())
    }

    fn clear_unit_caches(lowering: &UnitLowering<'_, '_, '_>) -> Result<(), ProgramFailure> {
        lowering.identities_.clear();
        lowering.queued_.clear();
        lowering.queued_base_.clear();
        lowering.queued_deleting_.clear();
        lowering.base_symbols_.clear();
        lowering.deleting_symbols_.clear();
        lowering.vtables_.clear();
        lowering.typeinfos_.clear();
        lowering.typeinfo_names_.clear();
        lowering.type_informations_.clear();
        lowering.exception_informations_.clear();
        lowering.thrown_types_.clear();
        lowering.defined_informations_.clear();
        lowering.virtual_signatures_.clear();
        crate::compat::cpp_try!(lowering.itanium_vbase_positions_.clear());
        lowering.itanium_row_lists_.clear();
        lowering.itanium_row_heads_.clear();
        crate::compat::cpp_try!(lowering.itanium_vcall_positions_.clear());
        crate::compat::cpp_try!(lowering.group_segments_.clear());
        lowering.caller_destroyed_types_.clear();
        lowering.element_temporaries_.clear();
        lowering.data_member_pointer_classes_.clear();
        lowering.changeable_classes_.clear();
        lowering.null_piece_spans_.clear();
        lowering.null_spans_.clear();
        lowering.base_misses_.clear();
        lowering.constant_temporaries_.clear();
        lowering.tls_wrappers_.clear();
        lowering.inert_destructors_.clear();
        lowering.contained_destructors_.clear();
        lowering.direct_classes_.clear();
        lowering.object_classes_.clear();
        lowering.aggregate_shapes_.clear();
        lowering.constructor_free_.clear();
        lowering.empty_list_constructs_.clear();
        lowering.rooted_destructors_.clear();
        lowering.helper_index_.clear();
        lowering.pending_helper_.set(0);
        lowering.pending_thunk_.set(0);
        crate::compat::cpp_try!(lowering.thunk_symbols_.clear());
        lowering.definition_thunk_classes_.clear();
        crate::compat::cpp_try!(lowering.definition_thunk_seen_.clear());
        lowering.construction_sensitive_.clear();
        lowering.definition_thunk_heads_.clear();
        lowering.view_tables_.clear();
        lowering.view_symbols_.clear();
        lowering.offset_tables_.clear();
        lowering.segment_offsets_.clear();
        lowering.external_groups_.clear();
        lowering.external_points_.clear();
        lowering.vbase_rows_.clear();
        crate::compat::cpp_try!(lowering.virtual_base_places_.clear());
        lowering.nonvirtual_lists_.clear();
        crate::compat::cpp_try!(lowering.virtual_holders_.clear());
        crate::compat::cpp_try!(lowering.cast_hints_.clear());
        lowering.virtual_orders_.clear();
        lowering.vtt_sizes_.clear();
        lowering.vtts_.clear();
        lowering.vtt_base_positions_.clear();
        lowering.vtt_segments_.clear();
        lowering.vtt_segment_store_.clear();
        lowering.vtt_orders_.clear();
        lowering.vtt_order_store_.clear();
        crate::compat::cpp_try!(lowering.construction_tables_.clear());
        lowering.construction_symbols_.clear();
        lowering.construction_points_.clear();
        crate::compat::cpp_try!(lowering.context_owners_.clear());
        lowering.context_owner_store_.clear();
        lowering.reference_index_.clear();
        lowering.overload_ordinals_.clear();
        lowering.call_signatures_.clear();
        lowering.nothrow_call_signatures_.clear();

        Ok(())
    }

    #[inline(never)]
    pub fn finish(&self) -> Result<(), ProgramFailure> {
        crate::compat::cpp_try!(self.define_unit_thread_local_init());
        crate::compat::cpp_try!(self.resolve_singleton_roles());
        for i in 0..self.pending_.len() {
            let pending = self.pending_.at(i);
            if self.program_.symbol(pending.symbol as usize).kind != SymbolKind::Unresolved {
                continue;
            }
            if pending.function {
                let latest = self.pending_index_.at(pending.symbol as usize) as usize - 1;
                let signature = self.pending_.at(latest).signature;
                crate::compat::cpp_try!(self.program_.declare_function(
                    pending.symbol,
                    SymbolKind::FunctionDeclaration,
                    signature,
                ));
            } else {
                let global = Global {
                    typed: pending.typed,
                    r#type: pending.r#type,
                    init: GlobalInit::None,
                    constant: Constant {
                        kind: ValueKind::None,
                        float_kind: IrTypeKind::Void,
                        bits: Literal { low: 0, high: 0 },
                    },
                    address: 0,
                    addend: 0,
                    first_item: 0,
                    item_count: 0,
                };
                crate::compat::cpp_try!(self.program_.declare_global(
                    pending.symbol,
                    SymbolKind::GlobalDeclaration,
                    &global,
                ));
            }
            self.program_
                .set_symbol_metadata(pending.symbol as usize, pending.metadata);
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
        }
        self.pending_.clear();
        if self.object_mode_.get() || is_wasm(self.program_.target()) {
            let program = &self.program_;
            for id in 0..program.symbols_len() {
                let symbol = program.symbol(id);
                if (symbol.kind == SymbolKind::FunctionDeclaration
                    || symbol.kind == SymbolKind::GlobalDeclaration)
                    && symbol.metadata.facts.binding == super::super::ir_symbol_model_h::SBM_WEAK
                    && symbol.metadata.facts.flags
                        & super::super::ir_symbol_model_h::SF_REPLACEABLE.0
                        == 0
                    && !program.has_assembly_function(id as u32)
                {
                    program.set_symbol_binding(id, super::super::ir_symbol_model_h::SBM_STRONG);
                }
            }
            for i in 0..self.weak_references_.len() {
                let symbol = self.weak_references_.at(i);
                if self.program_.symbol(symbol as usize).kind == SymbolKind::FunctionDeclaration {
                    self.program_.set_symbol_binding(
                        symbol as usize,
                        super::super::ir_symbol_model_h::SBM_WEAK,
                    );
                }
            }
        }
        self.weak_references_.clear();
        for i in 0..self.entry_aliases_.len() {
            let alias = self.entry_aliases_.at(i);
            let defined = if (alias.object as usize) < self.by_object_.len() {
                self.by_object_.at(alias.object as usize)
            } else {
                kNoId
            };
            if defined != kNoId
                && defined != kLocalObject
                && self.program_.symbol(defined as usize).kind == SymbolKind::FunctionDefinition
            {
                if alias.equivalent {
                    crate::compat::cpp_try!(self.program_.push_equivalent_entry(
                        super::super::lowir_program_h::EquivalentEntry {
                            symbol: alias.target,
                            target: defined,
                        },
                    ));
                }
                continue;
            }
            if defined == kLocalObject {
                continue;
            }
            if defined != kNoId
                && self
                    .program_
                    .symbol(alias.target as usize)
                    .metadata
                    .facts
                    .binding
                    == super::super::ir_symbol_model_h::SBM_INTERNAL
            {
                self.program_.or_symbol_flags(
                    alias.target as usize,
                    super::super::ir_symbol_model_h::SF_OBJECT_ROOT.0,
                );
            }
            crate::compat::cpp_try!(self.program_.push_alias(
                super::super::lowir_program_h::ObjectAlias {
                    object: alias.object,
                    target: alias.target,
                },
            ));
            if self.by_object_.len() <= alias.object as usize {
                let size = (alias.object.wrapping_add(1) as usize)
                    .max(self.by_object_.len().wrapping_mul(2));
                crate::compat::cpp_try!(self.by_object_.resize(size, kNoId));
            }
            self.by_object_.set_at(alias.object as usize, kLocalObject);
        }
        self.entry_aliases_.clear();
        if self.init_state_.try_borrow().must().is_some() {
            {
                let mut lowering = self.enter_synthetic_unit();
                let init = crate::compat::cpp_try!(lowering.restore_init_if_present()).must();
                crate::compat::cpp_try!(init.finish_initializer());
                lowering.take_and_reattach_init();
            }
            crate::compat::cpp_try!(self.release_definition(self.init_symbol_.get()));
        }
        crate::compat::cpp_try!(self.finalizer_function());
        if !self.source_inlining_.try_borrow().must().is_null() {
            crate::compat::cpp_try!(self.finish_source_inlining());
        }
        crate::compat::cpp_try!(self.order_completed_definitions());
        Ok(())
    }
}
impl ProgramLowering<'_> {
    pub fn order_completed_definitions(&self) -> Result<(), ProgramFailure> {
        if self.completed_.is_empty() {
            return Ok(());
        }
        if self.streaming() {
            let mut order = Vec::new();
            crate::compat::cpp_try!(self.completed_.assign_tail_to(0, &mut order));
            crate::compat::cpp_try!(self.order_special_member_families(&mut order));
            let mut changed = order.len() != self.completed_.len();
            if !changed {
                for (i, ordered_id) in order.iter().enumerate() {
                    if *ordered_id != self.completed_.at(i) {
                        changed = true;
                        break;
                    }
                }
            }
            if changed {
                let mut append_index = Vec::new();
                crate::compat::cpp_try!(vector::resize(
                    &mut append_index,
                    self.program_.symbols_len(),
                    0u32,
                ));
                let mut i = self.completed_.len() as u32;
                while i != 0 {
                    i -= 1;
                    append_index[self.completed_.at(i as usize) as usize] = i;
                }
                let mut appends = Vec::new();
                crate::compat::cpp_try!(vector::resize(&mut appends, order.len(), 0u32));
                for i in 0..order.len() {
                    appends[i] = append_index[order[i] as usize];
                }
                crate::compat::cpp_try!(self.stream_reorder(&appends));
            }
            self.completed_.clear();
            return Ok(());
        }
        let definitions = self.program_.with_program(|program| {
            let mut definitions = 0usize;
            for &symbol in &program.order {
                definitions += usize::from(
                    program.symbols[symbol as usize].kind == SymbolKind::FunctionDefinition,
                );
            }
            definitions
        });
        let mut seen = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut seen, self.program_.symbols_len(), 0u8));
        let mut completed = Vec::new();
        crate::compat::cpp_try!(vector::reserve(&mut completed, definitions));
        for i in 0..self.completed_.len() {
            let symbol = self.completed_.at(i);
            if self.program_.symbol(symbol as usize).kind != SymbolKind::FunctionDefinition
                || seen[symbol as usize] != 0
            {
                continue;
            }
            seen[symbol as usize] = 1;
            crate::compat::cpp_try!(vector::push(&mut completed, symbol));
        }
        if completed.len() != definitions {
            return Ok(());
        }
        crate::compat::cpp_try!(self.order_special_member_families(&mut completed));
        self.program_.with_program_mut(|program| {
            let mut next = 0;
            for symbol in &mut program.order {
                if program.symbols[*symbol as usize].kind == SymbolKind::FunctionDefinition {
                    *symbol = completed[next];
                    next += 1;
                }
            }
        });
        self.completed_.clear();
        Ok(())
    }
    pub fn resolve_singleton_roles(&self) -> Result<(), ProgramFailure> {
        use super::super::ir_symbol_model_h::*;
        for role in [SR_ALLOCATE_MEMORY, SR_FREE_MEMORY, SR_TERMINATE] {
            if self.object_mode_.get() && role != SR_TERMINATE {
                continue;
            }
            let mut owner = kNoId;
            let mut owner_rank = -1;
            let mut count = 0u32;
            let mut consider = |id: u32,
                                metadata: super::super::lowir_program_h::SymbolMetadata,
                                defined: bool| {
                if metadata.facts.role != role {
                    return;
                }
                count = count.wrapping_add(1);
                let secondary = (id as usize) < self.secondary_roles_.len()
                    && self.secondary_roles_.get_bit(id as usize);
                let rank = (if defined { 2 } else { 0 }) + (if secondary { 0 } else { 1 });
                if rank > owner_rank {
                    owner = id;
                    owner_rank = rank;
                }
            };
            for id in 0..self.program_.symbols_len() {
                let symbol = self.program_.symbol(id);
                if symbol.kind == SymbolKind::FunctionDefinition
                    || symbol.kind == SymbolKind::FunctionDeclaration
                {
                    consider(
                        id as u32,
                        symbol.metadata,
                        symbol.kind == SymbolKind::FunctionDefinition
                            || self.program_.has_assembly_function(id as u32),
                    );
                }
            }
            for i in 0..self.pending_.len() {
                let pending = self.pending_.at(i);
                if self.program_.symbol(pending.symbol as usize).kind == SymbolKind::Unresolved {
                    consider(pending.symbol, pending.metadata, false);
                }
            }
            if count < 2 {
                continue;
            }
            for i in 0..self.pending_.len() {
                let pending = self.pending_.at(i);
                if pending.symbol == owner
                    || pending.metadata.facts.role != role
                    || self.program_.symbol(pending.symbol as usize).kind != SymbolKind::Unresolved
                {
                    continue;
                }
                let mut updated = self.pending_.at(i);
                updated.metadata.facts.role = SR_NONE;
                updated.metadata.facts.binding = SBM_INTERNAL;
                updated.metadata.object = 0;
                self.pending_.set_at(i, updated);
                crate::compat::cpp_try!(self.program_.declare_function(
                    pending.symbol,
                    SymbolKind::FunctionDefinition,
                    pending.signature,
                ));
                self.program_
                    .set_symbol_metadata(pending.symbol as usize, updated.metadata);
                {
                    let unit = self.enter_synthetic_unit();
                    let scope = crate::compat::cpp_try!(FunctionLoweringScope::new(
                        &unit,
                        pending.symbol,
                        None,
                        EntryVariant::Complete,
                    ));
                    crate::compat::cpp_try!(
                        scope.lowering().lower_forwarder(pending.symbol, owner)
                    );
                }
                crate::compat::cpp_try!(self.release_definition(pending.symbol));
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
            }
            self.program_.with_program_mut(|program| {
                for id in 0..program.symbols.len() {
                    let symbol = &mut program.symbols[id];
                    if id as u32 != owner
                        && symbol.metadata.facts.role == role
                        && symbol.kind == SymbolKind::FunctionDefinition
                    {
                        symbol.metadata.facts.role = SR_NONE;
                    }
                }
            });
        }
        Ok(())
    }
}
impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn declarations(&self, list: &[Option<Node<'u, Decl>>]) -> Result<(), ProgramFailure> {
        for &decl in list {
            crate::compat::cpp_try!(self.declaration(decl.must()));
        }
        Ok(())
    }
    #[inline(never)]
    pub fn declaration(&self, decl: Node<'u, Decl>) -> Result<(), ProgramFailure> {
        use super::super::ast_declarations_h::*;
        match decl.kind {
            DeclKind::Asm => return Ok(()),
            DeclKind::Namespace => crate::compat::cpp_try!(
                self.declarations(decl.cast::<NamespaceDecl>().get().declarations.as_nodes())
            ),
            DeclKind::Linkage => {
                let linkage = decl.cast::<LinkageDecl>().get();
                let saved = self.linkage_extern_.get();
                self.linkage_extern_.set(!linkage.braced);
                crate::compat::cpp_try!(self.declarations(linkage.declarations.as_nodes()));
                self.linkage_extern_.set(saved);
            }
            DeclKind::Simple => {
                crate::compat::cpp_try!(self.simple_declaration(decl.cast::<SimpleDecl>(), false))
            }
            DeclKind::Class => {
                if let Some(object) = ProgramLowering::anonymous_object(decl) {
                    crate::compat::cpp_try!(self.define_variable(
                        object.get(),
                        None,
                        decl.location,
                    ));
                }
            }
            DeclKind::ConstrainedTemplate | DeclKind::Template => {
                let templ = decl.cast::<TemplateDecl>().get();
                if !templ.parameters.get().must().parameters.empty() {
                    return Ok(());
                }
                let inner = templ.declaration.get().must();
                if inner.kind == DeclKind::Simple {
                    crate::compat::cpp_try!(
                        self.simple_declaration(inner.cast::<SimpleDecl>(), true)
                    );
                } else {
                    crate::compat::cpp_try!(self.declaration(inner));
                }
            }
            DeclKind::Function => {
                let definition = decl.cast::<FunctionDecl>().get();
                let Some(declared) = definition.declared.get() else {
                    return Ok(());
                };
                let function = declared.entity.get_as::<FunctionEntity>().must();
                if self.emitted_at_definition(Some(function)) {
                    crate::compat::cpp_try!(self.define_function(function, decl.location));
                }
            }
            DeclKind::SpecialMember => {
                let special = decl.cast::<SpecialMemberDecl>().get();
                let defaulted = special
                    .initializer
                    .get()
                    .is_some_and(|init| init.kind == InitializerKind::Default);
                if !(special.definition || defaulted) {
                    return Ok(());
                }
                let Some(declared) = special.declared.get() else {
                    return Ok(());
                };
                let function = declared.entity.get_as::<FunctionEntity>().must();
                if self.emitted_at_definition(Some(function)) {
                    crate::compat::cpp_try!(self.define_function(function, decl.location));
                }
            }
            _ => {}
        }
        Ok(())
    }
    #[inline(never)]
    pub fn simple_declaration(
        &self,
        decl: Node<'u, SimpleDecl>,
        explicit_specialization: bool,
    ) -> Result<(), ProgramFailure> {
        let decl_ref = decl.get();
        let is_extern =
            self.linkage_extern_.get() || HasExternSpecifier(decl_ref.specifiers.as_slice());
        if let Some(object) = ProgramLowering::anonymous_object(decl.upcast()) {
            crate::compat::cpp_try!(self.define_variable(
                object.get(),
                None,
                decl_ref.base_.location,
            ));
        }
        for init in decl_ref.declarators.as_slice() {
            let Some(binding) = init.declared.get() else {
                continue;
            };
            if binding.kind == super::super::semantic_graph_h::BindingKind::Function
                && init
                    .initializer
                    .get()
                    .is_some_and(|i| i.kind == InitializerKind::Default)
            {
                let function = binding.entity.get_as::<FunctionEntity>().must();
                if self.emitted_at_definition(Some(function)) {
                    crate::compat::cpp_try!(
                        self.define_function(function, decl_ref.base_.location)
                    );
                }
                continue;
            }
            if binding.kind != super::super::semantic_graph_h::BindingKind::Variable {
                continue;
            }
            let variable_handle = binding
                .entity
                .handle()
                .must()
                .downcast::<VariableEntity>()
                .must();
            let variable = variable_handle.get();
            if variable.member.get() {
                continue;
            }
            let Some(owner) = variable.base.owner.get() else {
                continue;
            };
            if owner.kind != ScopeKind::Namespace && owner.kind != ScopeKind::Class {
                continue;
            }
            if variable.is_inline().get()
                && variable.is_constexpr.get()
                && owner.kind == ScopeKind::Class
                && init.initializer.is_null()
            {
                continue;
            }
            if (is_extern || (explicit_specialization && owner.kind == ScopeKind::Class))
                && init.initializer.is_null()
            {
                continue;
            }
            let location = if let Some(declarator) = init.declarator.get() {
                declarator.location
            } else {
                decl_ref.base_.location
            };
            if self.analyzer().c_source() && init.initializer.is_null() {
                if !variable.c_tentative().get() {
                    continue;
                }
                let earlier = self.symbols_.find(ptr::from_ref(variable).cast());
                if earlier != PointerMap::kMissing
                    && self.program_.symbol(earlier as usize).kind != SymbolKind::Unresolved
                {
                    continue;
                }
            }
            if variable.c_stack_pointer().get() {
                continue;
            }
            let initializer = super::super::binding_records_h::VariableInitializer(
                Some(variable_handle.upcast()),
                init.initializer.get().map(RefNode::get),
            )
            .map(RefNode::from_ref);
            if !self.defer_c_constants_.get()
                || !variable.is_constexpr.get()
                || !self.defer_c_constant(variable_handle, initializer, location)?
            {
                self.define_variable(variable, initializer, location)?;
            }
        }
        Ok(())
    }
    pub(super) fn defer_c_constant(
        &self,
        variable: GraphRef<'u, VariableEntity>,
        initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
    ) -> Result<bool, ProgramFailure> {
        use super::super::entity_records_h::ConstantState;
        let var_ref = variable.get();
        let var_entity = ptr::from_ref(&var_ref.base);
        let var_key = var_entity.cast();
        if !var_ref.internal_linkage.get()
            || var_ref.base.owner.get().must().kind != ScopeKind::Namespace
            || var_ref.is_thread_local().get()
            || initializer.is_none()
            || self.unit_graph().asm_label_cstr(var_entity).is_some()
            || self.symbols_.find(var_key) != PointerMap::kMissing
        {
            return Ok(false);
        }
        let attributes = self.unit_graph().symbol_attributes_copy(var_entity);
        if let Some(attributes) = attributes
            && (attributes.used || attributes.section.is_some())
        {
            return Ok(false);
        }
        let state = var_ref.constant.get();
        if !matches!(
            state,
            ConstantState::Value | ConstantState::Floating | ConstantState::Object
        ) {
            return Ok(false);
        }
        self.c_constant_index_
            .set(var_key, self.c_constant_definitions_.len() as u32)?;
        self.c_constant_definitions_.push(CConstantDefinition {
            variable,
            initializer,
            location,
        })?;
        Ok(true)
    }
    pub(super) fn emit_demanded_c_constants(&self) -> Result<(), ProgramFailure> {
        let mut i = 0;
        while i < self.demanded_c_constants_.len() {
            let (index, symbol) = self.demanded_c_constants_.at(i);
            let definition = self.c_constant_definitions_.at(index as usize);
            self.define_global(
                symbol,
                definition.variable.get(),
                definition.initializer,
                definition.location,
            )?;
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.counters_
                    .globals
                    .set(self.counters_.globals.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                let mut counter = self.counters_.globals.get();
                counter.pre_increment();
                self.counters_.globals.set(counter);
            }
            i += 1;
        }
        Ok(())
    }
    pub fn define_variable(
        &self,
        variable: &'u VariableEntity,
        initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
    ) -> Result<(), ProgramFailure> {
        let symbol = crate::compat::cpp_try!(self.variable_symbol(variable));
        let definition = self.program_.symbol(symbol as usize);
        if definition.kind != SymbolKind::Unresolved {
            if self.merge_inline_variables_.get()
                && variable.is_inline().get()
                && definition.metadata.facts.binding == super::super::ir_symbol_model_h::SBM_WEAK
            {
                return Ok(());
            }
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"redefinition of a variable across translation units",
            ))
            .into());
        }
        crate::compat::cpp_try!(self.define_global(symbol, variable, initializer, location));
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
        Ok(())
    }
    #[inline(never)]
    pub fn define_function(
        &self,
        function: &'u FunctionEntity,
        location: u32,
    ) -> Result<(), ProgramFailure> {
        let symbol = crate::compat::cpp_try!(self.function_symbol(function));
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            if function.is_inline.get() {
                return Ok(());
            }
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"redefinition of a function across translation units",
            ))
            .into());
        }
        let key = ptr::from_ref(function).cast();
        crate::compat::cpp_try!(self.queued_.set(key, 1));
        let deferred = crate::compat::cpp_try!(self.unit_local_function(function));
        if deferred {
            crate::compat::cpp_try!(self.name_local_classes(function));
        }
        if (function.constructor.get() || function.destructor.get())
            && self.queued_base_.find(key) == PointerMap::kMissing
        {
            crate::compat::cpp_try!(self.queued_base_.set(key, 1));
            let entry = crate::compat::cpp_try!(self.entry_symbol(function, EntryVariant::Base));
            crate::compat::cpp_try!(self.emit_definition(function, EntryVariant::Base, entry));
        }
        if function.destructor.get()
            && function.is_virtual.get()
            && self.queued_deleting_.find(key) == PointerMap::kMissing
        {
            crate::compat::cpp_try!(self.queued_deleting_.set(key, 1));
            let entry =
                crate::compat::cpp_try!(self.entry_symbol(function, EntryVariant::Deleting));
            crate::compat::cpp_try!(self.emit_definition(function, EntryVariant::Deleting, entry));
        }
        if function.constructor.get() && function.synthesized.get() && function.trivial.get() {
            return Ok(());
        }
        crate::compat::cpp_try!(self.emit_definition(function, EntryVariant::Complete, symbol));
        if !deferred {
            crate::compat::cpp_try!(self.name_local_classes(function));
        }
        let owner = if function.member.get() {
            super::super::conversions_h::ClassOfRef(
                function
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
            )
        } else {
            None
        };
        if let Some(owner) = owner
            && let Some(virtuals) = owner.virtuals.get()
            && virtuals
                .key_function
                .get()
                .is_some_and(|key_fn| ptr::eq(key_fn, function))
        {
            crate::compat::cpp_try!(self.vtable_symbol(owner));
        }
        Ok(())
    }
    pub fn emit_definition(
        &self,
        function: &'u FunctionEntity,
        variant: EntryVariant,
        symbol: u32,
    ) -> Result<(), ProgramFailure> {
        use super::super::ir_symbol_model_h::*;
        let signature = crate::compat::cpp_try!(self.function_signature(function, true, variant));
        crate::compat::cpp_try!(self.program_.declare_function(
            symbol,
            SymbolKind::FunctionDefinition,
            signature,
        ));
        let metadata = crate::compat::cpp_try!(self.function_metadata(function, symbol));
        self.program_.set_symbol_metadata(symbol as usize, metadata);
        let key = ptr::from_ref(function).cast();
        let copy = self.inline_copies_.find(key) == symbol;
        if copy {
            self.program_
                .set_symbol_binding(symbol as usize, SBM_INTERNAL);
        }
        let binding = self.program_.symbol(symbol as usize).metadata.facts.binding;
        let internal = binding == SBM_INTERNAL;
        if (variant == EntryVariant::Base
            && !function.is_constexpr.get()
            && !internal
            && binding != SBM_WEAK)
            || self.rooted_destructors_.find(key) != PointerMap::kMissing
            || (!copy
                && function.explicit_instantiation.get()
                && (function.instantiated.get() || !function.is_inline.get()))
        {
            self.program_
                .or_symbol_flags(symbol as usize, SF_OBJECT_ROOT.0);
        }
        if function.is_virtual.get()
            && !function.destructor.get()
            && self.program_.symbol(symbol as usize).metadata.facts.binding == SBM_INTERNAL
        {
            self.program_
                .or_symbol_flags(symbol as usize, SF_OBJECT_ROOT.0);
        }
        let mut base_object = 0;
        if variant == EntryVariant::Complete
            && (function.constructor.get() || function.destructor.get())
            && !ProgramLowering::HiddenBaseParameters(function, EntryVariant::Base)
        {
            let base = crate::compat::cpp_try!(self.function_object(function, EntryVariant::Base));
            base_object = crate::compat::cpp_try!(self.intern_bytes(base.as_bytes()));
            crate::compat::cpp_try!(self.entry_aliases_.push(EntryAlias {
                object: base_object,
                target: symbol,
                equivalent: EquivalentEntries(self.unit_graph(), function),
            }));
        }
        crate::compat::cpp_try!(self.note_family_members(
            function,
            variant,
            symbol,
            base_object,
            super::super::definition_order_cpp::FamilyNames {
                class_locality: |class: &'u ClassEntity| self.entity_locality(&class.base),
                class_object: |class: &'u ClassEntity| {
                    self.class_object(class, super::super::abi_mangle_h::ABI_TARGET_TYPE)
                },
                function_local: || self.unit_local_function(function),
                function_object: || self.function_object(function, EntryVariant::Base),
            },
        ));
        if function.unanalyzed_body().get() {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                function
                    .body
                    .borrow()
                    .must()
                    .body
                    .get()
                    .must()
                    .base_
                    .location,
                c"an emitted inline function that calls a reserved builtin this compiler lacks",
            ))
            .into());
        }
        {
            let scope = crate::compat::cpp_try!(FunctionLoweringScope::new(
                self,
                symbol,
                Some(function),
                variant,
            ));
            crate::compat::cpp_try!(scope.lowering().lower_definition());
        }
        if function.is_virtual.get() && variant == EntryVariant::Complete {
            crate::compat::cpp_try!(
                self.definition_thunks(
                    function,
                    self.program_
                        .symbol(symbol as usize)
                        .metadata
                        .facts
                        .binding
                        .0,
                )
            );
        }
        let mut i = self.analyzer().argument_demand_head(Some(function));
        while i != 0 {
            let demand = self.analyzer().argument_demand(i);
            if !self.object_mode_.get() || demand.function.used().get() {
                crate::compat::cpp_try!(self.demand(demand.function, EntryVariant::Complete));
            }
            i = demand.previous;
        }
        if function.naked().get() {
            self.program_.with_program_mut(|program| {
                super::super::lowir_assembly_functions_cpp::retain_assembly_function(
                    program,
                    symbol,
                    super::super::asm_model_h::FunctionUnwind::Initial,
                )
            })?;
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
        if function.destructor.get()
            && variant == EntryVariant::Complete
            && crate::compat::cpp_try!(
                self.destructor_does_nothing(
                    function
                        .base
                        .owner
                        .get()
                        .must()
                        .entity
                        .get_as::<ClassEntity>()
                        .must(),
                    false,
                )
            )
        {
            crate::compat::cpp_try!(self.held_definitions_.push(symbol));
        } else {
            crate::compat::cpp_try!(self.release_definition(symbol));
        }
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
    pub fn instantiate_definition(
        &self,
        function: &'u FunctionEntity,
    ) -> Result<bool, AnalyzerFailure> {
        self.analyzer().instantiate_definition_ref(function)
    }
    #[inline(never)]
    pub fn emit_demanded(&self) -> Result<(), ProgramFailure> {
        let mut i = 0;
        while i < self.demanded_.len()
            || self.pending_helper_.get() < self.aggregate_helpers_.len()
            || self.terminate_pending_.get()
            || self.pending_thunk_.get() < self.thunks_.len()
            || !self.pending_copies_.is_empty()
        {
            if !self.pending_copies_.is_empty() {
                let copy = self.pending_copies_.last().must();
                self.pending_copies_.pop();
                crate::compat::cpp_try!(self.emit_definition(
                    copy.0,
                    EntryVariant::Complete,
                    copy.1,
                ));
                continue;
            }
            if self.terminate_pending_.get() {
                self.terminate_pending_.set(false);
                {
                    let scope = crate::compat::cpp_try!(FunctionLoweringScope::new(
                        self,
                        self.terminate_helper_.get(),
                        None,
                        EntryVariant::Complete,
                    ));
                    let begin_catch =
                        crate::compat::cpp_try!(self.runtime_function(RuntimeFunction::BeginCatch));
                    crate::compat::cpp_try!(
                        scope
                            .lowering()
                            .lower_terminate_helper(begin_catch, self.std_terminate_.get())
                    );
                }
                crate::compat::cpp_try!(self.release_definition(self.terminate_helper_.get()));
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
                continue;
            }
            if self.pending_helper_.get() < self.aggregate_helpers_.len() {
                let helper = self.aggregate_helpers_.at(self.pending_helper_.get());
                self.pending_helper_.set(self.pending_helper_.get() + 1);
                crate::compat::cpp_try!(self.emit_aggregate_helper(helper));
                continue;
            }
            if i < self.demanded_.len() {
                let demanded = self.demanded_.at(i);
                i += 1;
                let symbol =
                    crate::compat::cpp_try!(self.entry_symbol(demanded.function, demanded.variant));
                if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
                    continue;
                }
                crate::compat::cpp_try!(self.emit_definition(
                    demanded.function,
                    demanded.variant,
                    symbol,
                ));
                continue;
            }
            let thunk = self.thunks_.at(self.pending_thunk_.get());
            self.pending_thunk_.set(self.pending_thunk_.get() + 1);
            crate::compat::cpp_try!(self.emit_thunk(&thunk));
        }
        self.demanded_.clear();
        Ok(())
    }
    pub fn emit_aggregate_helper(&self, helper: AggregateHelper<'u>) -> Result<(), ProgramFailure> {
        {
            let scope = crate::compat::cpp_try!(FunctionLoweringScope::new(
                self,
                helper.symbol,
                None,
                EntryVariant::Complete,
            ));
            crate::compat::cpp_try!(
                scope
                    .lowering()
                    .lower_aggregate_helper(helper.entity, helper.count)
            );
        }
        crate::compat::cpp_try!(self.release_definition(helper.symbol));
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
    pub fn trivially_copied_elements(
        &self,
        mut ty: &'u SemanticType,
    ) -> Result<bool, BaseRouteFailure> {
        while ty.kind == SemanticTypeKind::Array {
            ty = ty.element_type().must();
        }
        let cls = if ty.is_reference() {
            None
        } else {
            super::super::conversions_h::ClassOfRef(ty)
        };
        let Some(cls) = cls else {
            return Ok(true);
        };
        crate::compat::cpp_try!(self.analyzer().implicit_copy_members(cls));
        crate::compat::cpp_try!(self.size_of(cls.base.r#type.get().must(), 0));
        Ok(!cls.contains_volatile.get()
            && !cls.polymorphic.get()
            && cls
                .copy_constructor
                .get()
                .is_some_and(|ctor| ctor.trivial.get())
            && cls.destructor.get().is_none_or(|dtor| dtor.trivial.get()))
    }
}
