//! Translation of dev/src/sema/template_placeholders.cpp.
//! Original structural key, equivalence, creation and substitution owners.
#![forbid(unsafe_code)]
use super::analysis_records_h::QualifiedNameWords;
use super::analyzer_h::{AccessPoint, Analyzer, AnalyzerFailure, SubstitutionContext};
use super::analyzer_keys_h::{DecltypeKey, SubstitutionKey};
use super::ast_names_h::Name;
use super::entity_records_h::VariableEntity;
use super::entity_records_h::{ClassEntity, Entity, IsPlaceholder, TemplateParameterEntity};
use super::entity_records_h::{EntityKind, kHeadsNone, kHeadsSeveral, kNamedParametersKnown};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::{FundamentalType, FundamentalTypeSize};
use super::identifier_table_h::Identifier;
use super::integral_arithmetic_h::{ConvertIntegral, IntegralKind};
use super::lookup_h::LookupResult;
use super::number_literal_h::{
    ClassifyNumber, NumberDialect, NumberLiteralKind, ScanFloatingValue,
};
use super::placeholder_words_h::{ParameterIndex, ParameterWord};
use super::placeholder_words_h::{Word, kWordEntity, kWordName};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{Binding, BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{Constant, Type, TypeKind};
use super::small_list_h::SmallList;
use super::template_packs_h::kAnyDepth;
use super::template_records_h::{PackList, PendingSubstitution, TemplateRole, TypeList};
use super::text_literal_cpp::EvaluateCharacterLiteralForEdition;
use super::text_literal_h::{CharacterDialect, EncodingPrefix, SplitTextLiteral, TextLiteralParts};
use crate::compat::arena_h::{ArenaNode, KeySlice};
use crate::compat::arena_slice::{all_some_refs, refs_as_opt_refs};
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node, SpellingLink};
use crate::compat::reentrant::Slot;
use crate::compat::typed_key::TypedKeyWord;
use crate::compat::{BadAlloc, byte_string::ByteString, vector};

pub(super) fn ConstantWords<'a>(
    words: &Slot<Vec<TypedKeyWord<'a, Type, Entity, Identifier>>>,
    constant: &Constant<'a>,
) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(words.push_u64(super::placeholder_words_h::kWordConstant));
    crate::compat::cpp_try!(words.push_p0(Some(constant.r#type.must().canonical_type())));
    crate::compat::cpp_try!(words.push_u64(constant.bits));
    Ok(())
}

pub(super) fn NonStaticMember(found: &LookupResult<'_>) -> bool {
    let binding = found.binding.must();
    if binding.kind == BindingKind::Variable {
        return binding
            .entity
            .get_as::<VariableEntity>()
            .is_some_and(|var| var.member.get());
    }
    if binding.kind != BindingKind::Function {
        return false;
    }
    let mut node = found
        .functions
        .map(crate::compat::arena_h::ArenaNode::as_ref);
    while let Some(node_ref) = node {
        let candidate = node_ref
            .binding
            .get()
            .must()
            .entity
            .get_as::<FunctionEntity>()
            .must();
        if candidate.member.get() && !candidate.is_static.get() {
            return true;
        }
        node = node_ref.next.get();
    }
    if found.functions.is_some() {
        return false;
    }
    let function = binding.entity.get_as::<FunctionEntity>().must();
    function.member.get() && !function.is_static.get()
}

pub(super) fn LiteralValue(
    spelling: &SpellingLink,
    r#type: &mut FundamentalType,
    bits: &mut u64,
    integral: &mut bool,
    cxx_edition: u8,
) -> Result<bool, AnalyzerFailure> {
    let text = spelling.bytes();
    let length = spelling.length();
    let mut parts = TextLiteralParts {
        prefix: EncodingPrefix::None,
        raw: false,
        quote: 0,
        body_begin: 0,
        body_end: 0,
        suffix_begin: 0,
    };
    *integral = true;
    if SplitTextLiteral(text, length, &mut parts) {
        if parts.quote != b'\'' as i8 {
            return Ok(false);
        }
        let character = EvaluateCharacterLiteralForEdition(
            text,
            length,
            CharacterDialect::Gnu,
            true,
            cxx_edition,
            false,
        );
        if !character.valid || character.multicharacter || character.suffix_begin != length {
            return Ok(false);
        }
        *r#type = character.r#type;
        *bits = if *r#type == FundamentalType::Char {
            ConvertIntegral(
                character.code_point as u64,
                IntegralKind::new(
                    FundamentalTypeSize(*r#type).wrapping_mul(8),
                    true,
                    false,
                    false,
                ),
            )
        } else {
            character.code_point as u64
        };
        return Ok(true);
    }
    if text.is_empty() || ((text[0] < b'0' || text[0] > b'9') && text[0] != b'.') {
        return Ok(false);
    }
    let number = crate::compat::cpp_try!(ClassifyNumber(text, length, NumberDialect::Gnu));
    *r#type = number.r#type;
    if number.kind == NumberLiteralKind::Integer {
        *bits = number.integer;
        return Ok(true);
    }
    *integral = false;
    if number.kind != NumberLiteralKind::Floating
        || (number.r#type != FundamentalType::Float && number.r#type != FundamentalType::Double)
    {
        return Ok(false);
    }
    let mut scratch = ByteString::new();
    let mut bytes = [0u8; 16];
    if !crate::compat::cpp_try!(ScanFloatingValue(
        text,
        number.suffix_begin,
        number.r#type,
        &mut scratch,
        &mut bytes,
    )) {
        return Ok(false);
    }
    let mut word_bytes = [0u8; 8];
    let n = if number.r#type == FundamentalType::Float {
        4
    } else {
        8
    };
    word_bytes[..n].copy_from_slice(&bytes[..n]);
    *bits = u64::from_ne_bytes(word_bytes);
    Ok(true)
}

impl<'a> Analyzer<'a> {
    pub(super) fn pending_value(
        &self,
        placeholder: &'a TemplateParameterEntity,
        depth: u32,
        canonical: &[Option<&'a Type>],
        earlier: Option<&'a PendingSubstitution>,
        whole: Option<&'a Type>,
    ) -> Result<&'a Type, BadAlloc> {
        let entity = crate::compat::cpp_try!(self.pending_value_entity(
            placeholder,
            depth,
            canonical,
            earlier,
            whole,
        ));
        Ok(entity.as_ref().base.r#type.get().must())
    }

    fn pending_value_entity(
        &self,
        placeholder: &'a TemplateParameterEntity,
        depth: u32,
        canonical: &[Option<&'a Type>],
        earlier: Option<&'a PendingSubstitution>,
        whole: Option<&'a Type>,
    ) -> Result<ArenaNode<'a, TemplateParameterEntity>, BadAlloc> {
        let entity = crate::compat::cpp_try!(self.new_entity_node::<TemplateParameterEntity>(
            EntityKind::TemplateParameter,
            placeholder.base.name.borrow(),
            None,
            None,
        ));
        let entity_ref = entity.as_ref();
        entity_ref.non_type.set(placeholder.non_type.get());
        entity.set_same_link(|e| &e.canonical, Some(entity));
        entity.set_link_node(|e| &e.expression, placeholder.expression.node());
        let placeholder_node = self
            .types_
            .template_param_node(placeholder.base.r#type.get().must())
            .must();
        placeholder_node.copy_same_link(|e| &e.expression_scope, entity, |e| &e.expression_scope);
        entity_ref.head_depth.set(placeholder.head_depth.get());
        entity_ref
            .named_parameters
            .set(placeholder.named_parameters.get());
        entity_ref.sizeof_packs.set(placeholder.sizeof_packs.get());
        entity_ref.friend_keyed.set(placeholder.friend_keyed.get());
        entity.set_link_ref(|e| &e.nested_packs, placeholder.nested_packs.get());
        let arguments = crate::compat::cpp_try!(self.types_.pack(all_some_refs(canonical).must()));
        let mut named = SmallList::<&'a Type, 4>::new();
        for &argument in canonical {
            let mut inner = PackList::new();
            crate::compat::cpp_try!(Self::unexpanded_packs(
                argument, kAnyDepth, &mut inner, None, true,
            ));
            if !inner.is_empty() {
                let argument_view = argument.must();
                let mut named_argument = argument_view;
                if argument_view.kind == TypeKind::Pack
                    && let [first] = argument_view.param_list()
                    && first.kind == TypeKind::Expansion
                {
                    named_argument = first.element_type().must();
                }
                crate::compat::cpp_try!(named.push(named_argument));
            }
        }
        if let Some(packs) = placeholder.packs.get() {
            for &pack_type in packs.param_list() {
                let pack = pack_type.entity.get_as::<TemplateParameterEntity>().must();
                let mut bound = pack.depth.get() as u32 == depth;
                let mut level = earlier;
                while let Some(current) = level
                    && !bound
                {
                    bound = current.depth == pack.depth.get() as u32;
                    level = current.earlier.get();
                }
                if !bound {
                    crate::compat::cpp_try!(named.push(pack_type));
                }
            }
        }
        if named.is_empty() {
            entity_ref.packs.clear();
        } else {
            let pack = crate::compat::cpp_try!(self.types_.pack(named.as_slice()));
            entity.set_link_ref(|e| &e.packs, Some(pack));
        }
        let mut whole_index = 0u32;
        if let Some(whole) = whole {
            crate::compat::cpp_try!(self.pending_whole_arguments_.push(whole));
            whole_index = self.pending_whole_arguments_.len() as u32;
        }
        let mut pending_draft = DraftVal::<PendingSubstitution>::zeroed();
        pending_draft.set_link_ref(|p| &p.placeholder, Some(placeholder));
        pending_draft.set_link_ref(|p| &p.arguments, Some(arguments));
        pending_draft.set(|p| &p.depth, depth);
        pending_draft.set(|p| &p.whole_index, whole_index);
        pending_draft.set_link_ref(|p| &p.earlier, earlier);
        let pending = crate::compat::cpp_try!(self.arena_.alloc_draft(pending_draft));
        entity.set_link(|e| &e.pending, Some(pending));
        let ty = crate::compat::cpp_try!(
            self.types_
                .named(TypeKind::TemplateParameter, entity.upcast())
        );
        entity.set_link_ref(|e| &e.base.r#type, Some(ty));
        Ok(entity)
    }

    #[inline(never)]
    pub(super) fn kept_key(&self, key: &DecltypeKey<'a>) -> Result<DecltypeKey<'a>, BadAlloc> {
        self.arena_.copy_typed_key_prefixed(*key)
    }

    pub(super) fn qualified_placeholder(
        &self,
        begin: usize,
        end: usize,
        first: usize,
        alias: &mut Option<DecltypeKey<'a>>,
    ) -> Result<Option<ArenaNode<'a, TemplateParameterEntity>>, BadAlloc> {
        let base = self.decltype_words_.len();
        let needed = base
            .wrapping_add(end.wrapping_sub(begin))
            .wrapping_add(self.qualified_names_.len())
            .wrapping_sub(first);
        if needed > self.decltype_words_.capacity() {
            let capacity = needed.max(self.decltype_words_.capacity().wrapping_mul(2));
            crate::compat::cpp_try!(self.decltype_words_.reserve(capacity));
        }
        let mut cursor = begin;
        for i in first..self.qualified_names_.len() {
            let name = self.qualified_names_.at(i);
            while cursor < name.first as usize {
                let word = self.decltype_words_.at(cursor);
                crate::compat::cpp_try!(self.decltype_words_.push(word));
                cursor = cursor.wrapping_add(1);
            }
            crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordName, 4)));
            crate::compat::cpp_try!(self.decltype_words_.push_u64(kWordEntity));
            let pattern_entity = name.pattern.map(|p| {
                let entity = p.base.r#type.get().must().entity.handle().must();
                debug_assert_eq!(
                    entity.as_ptr().cast::<ClassEntity>(),
                    ptr::from_ref(p).cast_mut()
                );
                entity
            });
            crate::compat::cpp_try!(self.decltype_words_.push_p1(pattern_entity));
            for j in 0..name.count {
                let word = self
                    .decltype_words_
                    .at(name.arguments.wrapping_add(j) as usize);
                crate::compat::cpp_try!(self.decltype_words_.push(word));
            }
            let word = self.decltype_words_.at(name.end.wrapping_sub(1) as usize);
            crate::compat::cpp_try!(self.decltype_words_.push(word));
            cursor = name.end as usize;
        }
        while cursor < end {
            let word = self.decltype_words_.at(cursor);
            crate::compat::cpp_try!(self.decltype_words_.push(word));
            cursor = cursor.wrapping_add(1);
        }
        let found = self
            .decltype_placeholders_
            .find_typed_key_tail(&self.decltype_words_, base);
        if found.is_none() {
            let kept = crate::compat::cpp_try!(
                self.decltype_words_
                    .alloc_tail_typed_prefixed(base, self.arena_)
            );
            *alias = Some(kept);
        }
        self.decltype_words_.truncate(base);
        Ok(found)
    }

    pub(super) fn SoleFunctionNode<'f>(
        found: &LookupResult<'f>,
    ) -> Option<ArenaNode<'f, FunctionEntity>> {
        let binding = found.binding?;
        if found
            .functions
            .is_some_and(|functions| !functions.next.is_null())
        {
            return None;
        }
        let function = if let Some(functions) = found.functions {
            functions
                .get_same_link(|n| &n.binding)
                .must()
                .get_same_link(|b| &b.entity)
        } else {
            binding.get_same_link(|b| &b.entity)
        };
        function.and_then(ArenaNode::downcast::<FunctionEntity>)
    }

    pub(super) fn SoleFunction<'f>(found: &LookupResult<'f>) -> Option<&'f FunctionEntity> {
        Self::SoleFunctionNode(found).map(ArenaNode::as_ref)
    }

    #[inline(never)]
    pub(super) fn qualified_name_words(
        &self,
        name: &'a Name,
        qualifier: &'a Type,
        start: usize,
        arguments: usize,
    ) -> Result<(), BadAlloc> {
        let components = name.components.as_slice();
        if arguments == 0
            || self.equivalence_keying_.get()
            || (components.len() <= 2 && !name.global)
            || name.last_component().has_arguments
            || qualifier.kind != TypeKind::Class
        {
            return Ok(());
        }
        let Some(facts) = qualifier.entity.get_as::<ClassEntity>().must().templ.get() else {
            return Ok(());
        };
        let Some(pattern) = facts.pattern.get() else {
            return Ok(());
        };
        if facts.role.get() != TemplateRole::Specialization {
            return Ok(());
        }
        let entry = QualifiedNameWords {
            first: start as u32,
            end: self.decltype_words_.len() as u32,
            arguments: arguments as u32,
            count: components[components.len() - 2]
                .arguments
                .len()
                .wrapping_add(1),
            pattern: Some(pattern),
        };
        crate::compat::cpp_try!(self.qualified_names_.push(entry));
        Ok(())
    }

    #[inline(never)]
    pub(super) fn element_renames(
        &self,
        mut scope: Option<&'a Scope>,
        depth: u32,
        elements: &[i32],
        nested: Option<&'a Type>,
        out: &mut Vec<(&'a Identifier, &'a Identifier)>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut whole = false;
        let expression_scope = scope;
        while let Some(s) = scope
            && !Self::DeclaresDepth(Some(s), depth)
        {
            if PrototypeScope(Some(s)) && s.has_parameter_packs() {
                let mut binding = s.bindings.get();
                while let Some(binding_ref) = binding {
                    if binding_ref.kind == BindingKind::Parameter
                        && let Some(name) = binding_ref.name.borrow()
                        && let Some(ty) = binding_ref.r#type.get()
                        && ty.kind == TypeKind::Expansion
                    {
                        let mut indexes = PackList::new();
                        crate::compat::cpp_try!(Self::unexpanded_packs(
                            ty.element_type(),
                            depth,
                            &mut indexes,
                            None,
                            true,
                        ));
                        for &index in indexes.as_slice() {
                            let Some(&elem) = elements.get(index as usize) else {
                                continue;
                            };
                            if elem < 0 {
                                continue;
                            }
                            let found = crate::compat::cpp_try!(self.names_.unqualified(
                                expression_scope.must(),
                                name,
                                LookupFilter::Ordinary,
                            ));
                            if found
                                .binding
                                .is_some_and(|b| ptr::eq(b.as_ref(), binding_ref))
                            {
                                let selected = crate::compat::cpp_try!(
                                    self.pack_element_name(name, elem as u32)
                                );
                                crate::compat::cpp_try!(vector::push(out, (name, selected)));
                            }
                            break;
                        }
                    }
                    binding = binding_ref.next.get();
                }
            }
            scope = s.parent.get();
        }
        let mut binding = scope.and_then(|s| s.bindings.get());
        while let Some(binding_ref) = binding {
            if Self::DeclaresParameter(binding_ref) {
                let parameter = binding_ref
                    .entity
                    .get_as::<TemplateParameterEntity>()
                    .must();
                if parameter.depth.get() as u32 == depth
                    && let Some(&elem) = elements.get(parameter.index.get() as usize)
                    && elem >= 0
                    && let Some(name) = parameter.base.name.borrow()
                {
                    let pair = (
                        name,
                        crate::compat::cpp_try!(self.pack_element_name(name, elem as u32)),
                    );
                    crate::compat::cpp_try!(
                        vector::push(out, pair).map_err(AnalyzerFailure::Allocation)
                    );
                    if let Some(nested) = nested {
                        for &named in nested.param_list() {
                            if whole {
                                break;
                            }
                            whole = parameter
                                .canonical
                                .get()
                                .must()
                                .base
                                .r#type
                                .get()
                                .is_some_and(|t| ptr::eq(named, t));
                            if !whole && named.kind != TypeKind::TemplateParameter {
                                let mut indexes = PackList::new();
                                crate::compat::cpp_try!(
                                    Self::unexpanded_packs(
                                        Some(named),
                                        depth,
                                        &mut indexes,
                                        None,
                                        true,
                                    )
                                    .map_err(AnalyzerFailure::Allocation)
                                );
                                for &idx in indexes.as_slice() {
                                    if idx == parameter.index.get() as u32 {
                                        whole = true;
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            binding = binding_ref.next.get();
        }
        Ok(whole)
    }
}

pub(super) fn PrototypeScope(scope: Option<&Scope>) -> bool {
    scope.is_some_and(|scope| scope.kind == ScopeKind::Function && scope.entity.is_null())
}

pub(super) fn ClauseParent(scope: Option<&Scope>) -> Option<&Scope> {
    let mut outer = scope?.parent.get();
    if let Some(o) = outer
        && o.kind == ScopeKind::TemplateParameters
        && !Scope::dumped(o)
        && o.lists.get() == 0
        && o.entity.is_null()
        && PrototypeScope(o.parent.get())
    {
        outer = o.parent.get();
    }
    outer
}

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn parameter_word(
        &self,
        binding: &'a Binding,
        scope: Option<&'a Scope>,
    ) -> Result<u64, BadAlloc> {
        let entity = binding.entity.get().must();
        let owner = entity.owner.get().must();
        let mut index = self.parameter_positions_.find(ptr::from_ref(entity).cast());
        if index == PointerMap::kMissing {
            let mut position = 0u32;
            let mut clause = Some(owner);
            while let Some(c) = clause
                && super::semantic_graph_h::Scope::guarded(c)
            {
                clause = ClauseParent(Some(c));
                let Some(next_clause) = clause else {
                    break;
                };
                if !PrototypeScope(Some(next_clause))
                    || !super::semantic_graph_h::Scope::guarded(next_clause)
                {
                    break;
                }
                let mut earlier = next_clause.bindings.get();
                while let Some(earlier_ref) = earlier {
                    position = position
                        .wrapping_add(u32::from(earlier_ref.kind == BindingKind::Parameter));
                    earlier = earlier_ref.next.get();
                }
            }
            let mut each = owner.bindings.get();
            while let Some(each_ref) = each {
                if each_ref.kind == BindingKind::Parameter {
                    let value = position;
                    position = position.wrapping_add(1);
                    crate::compat::cpp_try!(
                        self.parameter_positions_
                            .set(each_ref.entity.ptr().cast(), value)
                    );
                }
                each = each_ref.next.get();
            }
            index = self.parameter_positions_.find(ptr::from_ref(entity).cast());
        }
        let mut level = 0u64;
        let mut within = false;
        let mut s = scope;
        while let Some(s_ref) = s {
            if PrototypeScope(Some(s_ref)) {
                let guarded = super::semantic_graph_h::Scope::guarded(s_ref);
                level = level.wrapping_add(u64::from(guarded && !within));
                within = guarded;
            }
            if ptr::eq(s_ref, owner) {
                break;
            }
            s = s_ref.parent.get();
        }
        Ok(ParameterWord(index as u64, level))
    }

    pub(super) fn note_named_parameter(&self, word: u64) {
        let index = ParameterIndex(word);
        self.named_parameters_
            .bitor_top(if index < 63 { 1u64 << index } else { 0 });
    }

    pub(super) fn unnamed_parameter(
        &self,
        operand: &'a TemplateParameterEntity,
        binding: &'a Binding,
    ) -> Result<bool, BadAlloc> {
        if (operand.named_parameters.get() & kNamedParametersKnown) == 0
            || !self.dependent_type(binding.r#type.get().must())
        {
            return Ok(false);
        }
        let index = ParameterIndex(crate::compat::cpp_try!(
            self.parameter_word(binding, binding.entity.get().must().owner.get(),)
        ));
        Ok(index < 63 && (operand.named_parameters.get() & (1u64 << index)) == 0)
    }

    pub(super) fn HeadDepth(mut scope: Option<&Scope>) -> u8 {
        let mut found = kHeadsNone as u32;
        while let Some(scope_ref) = scope {
            if scope_ref.kind == ScopeKind::TemplateParameters {
                let mut binding = scope_ref.bindings.get();
                while let Some(binding_ref) = binding {
                    if (binding_ref.kind == BindingKind::Type
                        || binding_ref.kind == BindingKind::TemplateValue)
                        && let Some(param) = binding_ref.entity.get_as::<TemplateParameterEntity>()
                    {
                        let declared = param.depth.get() as u32;
                        if declared >= kHeadsNone as u32
                            || (found != kHeadsNone as u32 && found != declared)
                        {
                            return kHeadsSeveral;
                        }
                        found = declared;
                    }
                    binding = binding_ref.next.get();
                }
            }
            scope = scope_ref.parent.get();
        }
        found as u8
    }

    pub(super) fn unsubstituted_depth(
        placeholder: &TemplateParameterEntity,
        earlier: Option<&PendingSubstitution>,
        depth: u32,
    ) -> bool {
        if placeholder.head_depth.get() == kHeadsNone {
            return false;
        }
        if placeholder.head_depth.get() != kHeadsSeveral {
            let head = placeholder.head_depth.get() as u32;
            let mut substituted = head == depth;
            let mut level = earlier;
            while let Some(current) = level
                && !substituted
            {
                substituted = current.depth == head;
                level = current.earlier.get();
            }
            return !substituted;
        }
        let mut scope = placeholder.expression_scope.get();
        while let Some(scope_ref) = scope {
            if scope_ref.kind == ScopeKind::TemplateParameters {
                let mut binding = scope_ref.bindings.get();
                while let Some(binding_ref) = binding {
                    if (binding_ref.kind == BindingKind::Type
                        || binding_ref.kind == BindingKind::TemplateValue)
                        && let Some(param) = binding_ref.entity.get_as::<TemplateParameterEntity>()
                    {
                        let declared = param.depth.get() as u32;
                        let mut substituted = declared == depth;
                        let mut level = earlier;
                        while let Some(current) = level
                            && !substituted
                        {
                            substituted = current.depth == declared;
                            level = current.earlier.get();
                        }
                        if !substituted {
                            return true;
                        }
                    }
                    binding = binding_ref.next.get();
                }
            }
            scope = scope_ref.parent.get();
        }
        false
    }

    pub(super) fn DeclaresParameter(binding: &Binding) -> bool {
        binding
            .entity
            .get()
            .is_some_and(|entity| entity.kind() == EntityKind::TemplateParameter)
            && (binding.kind == BindingKind::Type || binding.kind == BindingKind::TemplateValue)
    }

    pub(super) fn OwnParameter(argument: Option<&Type>, depth: u32, index: u32) -> bool {
        let Some(mut argument) = argument else {
            return false;
        };
        let mut expansion = false;
        if argument.kind == TypeKind::Pack
            && let [first] = argument.param_list()
            && first.kind == TypeKind::Expansion
        {
            expansion = true;
            let Some(element) = first.element_type() else {
                return false;
            };
            argument = element;
        }
        if argument.kind != TypeKind::TemplateParameter
            && argument.kind != TypeKind::TemplateTemplateParameter
        {
            return false;
        }
        let Some(parameter) = argument.entity.get_as::<TemplateParameterEntity>() else {
            return false;
        };
        argument.cv == 0
            && !IsPlaceholder(parameter)
            && parameter.depth.get() as u32 == depth
            && parameter.index.get() as u32 == index
            && parameter.pack.get() == expansion
    }

    pub(super) fn DeclaresDepth(scope: Option<&Scope>, depth: u32) -> bool {
        let Some(scope) = scope else {
            return false;
        };
        if scope.kind != ScopeKind::TemplateParameters {
            return false;
        }
        let mut binding = scope.bindings.get();
        while let Some(binding_ref) = binding {
            if (binding_ref.kind == BindingKind::Type
                || binding_ref.kind == BindingKind::TemplateValue)
                && let Some(param) = binding_ref.entity.get_as::<TemplateParameterEntity>()
                && param.depth.get() as u32 == depth
            {
                return true;
            }
            binding = binding_ref.next.get();
        }
        false
    }

    pub(super) fn names_placeholder(r#type: Option<&Type>, level: u32) -> bool {
        if level > 16 {
            return true;
        }
        let Some(r#type) = r#type else {
            return false;
        };
        let next = level.wrapping_add(1);
        match r#type.kind {
            TypeKind::TemplateParameter => r#type
                .entity
                .get_as::<TemplateParameterEntity>()
                .is_some_and(IsPlaceholder),
            TypeKind::Pointer
            | TypeKind::LValueReference
            | TypeKind::RValueReference
            | TypeKind::Expansion => Self::names_placeholder(r#type.element_type(), next),
            TypeKind::Array => {
                !r#type.owner.is_null() || Self::names_placeholder(r#type.element_type(), next)
            }
            TypeKind::MemberPointer => {
                Self::names_placeholder(r#type.owner_type(), next)
                    || Self::names_placeholder(r#type.element_type(), next)
            }
            TypeKind::Function | TypeKind::Pack => {
                for &param in r#type.param_list() {
                    if Self::names_placeholder(Some(param), next) {
                        return true;
                    }
                }
                r#type.kind == TypeKind::Function
                    && (Self::names_placeholder(r#type.element_type(), next)
                        || (r#type.owner_type().is_some()
                            && Self::names_placeholder(r#type.owner_type(), next)))
            }
            TypeKind::Class => {
                let Some(facts) = r#type
                    .entity
                    .get_as::<ClassEntity>()
                    .and_then(|cls| cls.templ.get())
                else {
                    return false;
                };
                if !facts.dependent.get() {
                    return false;
                }
                for &arg in facts.argument_types().unwrap_or(&[]) {
                    if Self::names_placeholder(arg, next) {
                        return true;
                    }
                }
                false
            }
            _ => false,
        }
    }

    pub(super) fn names_ordering_argument(
        &self,
        r#type: Option<&'a Type>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(r#type) = r#type else {
            return Ok(false);
        };
        if !self.dependent_type(r#type) {
            return Ok(false);
        }
        if r#type.kind == TypeKind::TemplateParameter
            || r#type.kind == TypeKind::TemplateTemplateParameter
        {
            let parameter = r#type.entity.get_as::<TemplateParameterEntity>().must();
            if !IsPlaceholder(parameter) {
                return Ok(parameter.depth.get() == 0x7fff);
            }
        }
        let known = self
            .ordering_argument_memo_
            .find(ptr::from_ref(r#type).cast());
        if known != PointerMap::kMissing {
            return Ok(known != 0);
        }
        let result = crate::compat::cpp_try!(self.ordering_argument_components(r#type));
        crate::compat::cpp_try!(
            self.ordering_argument_memo_
                .set(ptr::from_ref(r#type).cast(), if result { 1 } else { 0 })
                .map_err(AnalyzerFailure::Allocation)
        );
        Ok(result)
    }

    pub(super) fn ordering_argument_components(
        &self,
        r#type: &'a Type,
    ) -> Result<bool, AnalyzerFailure> {
        crate::compat::cpp_try!(Self::check_stack(self, 0));
        if r#type.kind == TypeKind::TemplateParameter
            || r#type.kind == TypeKind::TemplateTemplateParameter
        {
            let parameter = r#type.entity.get_as::<TemplateParameterEntity>().must();
            if !IsPlaceholder(parameter) {
                return Ok(parameter.depth.get() == 0x7fff);
            }
            if crate::compat::cpp_try!(self.names_ordering_argument(parameter.qualifier.get())) {
                return Ok(true);
            }
            let mut pending = parameter.pending.get();
            while let Some(p) = pending {
                if crate::compat::cpp_try!(self.names_ordering_argument(p.arguments.get())) {
                    return Ok(true);
                }
                if p.whole_index != 0
                    && crate::compat::cpp_try!(self.names_ordering_argument(Some(
                        self.pending_whole_arguments_.at(p.whole_index as usize - 1),
                    )))
                {
                    return Ok(true);
                }
                pending = p.earlier.get();
            }
            return Ok(false);
        }
        if r#type.kind == TypeKind::Class {
            let class = r#type.class_entity().must();
            let Some(facts) = class.templ.get() else {
                return Ok(false);
            };
            let pattern = facts
                .pattern
                .get()
                .map_or(facts, |pattern| pattern.templ.get().must());
            if let Some(name) = pattern.template_name.get()
                && crate::compat::cpp_try!(self.names_ordering_argument(name.base.r#type.get()))
            {
                return Ok(true);
            }
            if let Some(enclosing) = facts.enclosing.get()
                && crate::compat::cpp_try!(
                    self.names_ordering_argument(enclosing.base.r#type.get())
                )
            {
                return Ok(true);
            }
            for &arg in facts.argument_types().unwrap_or(&[]) {
                if crate::compat::cpp_try!(self.names_ordering_argument(arg)) {
                    return Ok(true);
                }
            }
            return Ok(false);
        }
        if crate::compat::cpp_try!(self.names_ordering_argument(r#type.element_type()))
            || crate::compat::cpp_try!(self.names_ordering_argument(r#type.owner_type()))
        {
            return Ok(true);
        }
        for &param in r#type.param_list() {
            if crate::compat::cpp_try!(self.names_ordering_argument(Some(param))) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn dependent_decltype(
        &self,
        operand: Node<'a, super::ast_expressions_h::Expr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        self.dependent_expression(operand, scope, false, (None, false), None, false)
    }
}

use super::ast_expressions_h::*;
use super::ast_names_h::NameComponentKind;
use super::declaration_records_h::Specifiers;
use super::lookup_h::LookupFilter;
use super::placeholder_words_h::*;
use super::token_kind_h::TokenKind;
use std::ptr;

use super::analysis_records_h::{BodyContext, QualifiedNameFrame};
use super::analyzer_h::SubstitutionFailure;
use super::ast_clone_h::{CloneFailureKind, SyntaxCloner};
use super::gnu_builtins_h::IsGnuTypeTransform;
use super::instantiation_context_h::InstantiationContext;
use super::integral_arithmetic_h::IntegralKindOf;
use super::template_packs_h::FrameExpander;
use super::template_records_h::Substitution;

impl<'a> Analyzer<'a> {
    pub(super) fn equivalent_representative(
        &self,
        entity: ArenaNode<'a, TemplateParameterEntity>,
        operand: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
        value: bool,
        target: Option<&'a Type>,
        lookup: bool,
    ) -> Result<(), AnalyzerFailure> {
        let base = self.decltype_words_.len();
        let mut keyed = true;
        if lookup {
            self.equivalence_keying_.set(true);
            let res = self.named_parameters_.with_cleared(|| {
                self.placeholder_words(
                    operand,
                    scope,
                    Some(
                        self.placeholder_home_
                            .get()
                            .map_or(scope.as_ref(), ArenaNode::as_ref),
                    ),
                    value,
                    target,
                    None,
                )
            });
            self.equivalence_keying_.set(false);
            keyed = crate::compat::cpp_try!(res);
            self.keyed_callee_lookup_.set(false);
            self.keyed_callee_.set(false);
        }
        if keyed {
            let found = if lookup {
                self.decltype_equivalents_
                    .find_typed_key_tail(&self.decltype_words_, base)
            } else {
                let existing_key = entity.as_ref().key.get().must();
                self.decltype_equivalents_.find(&existing_key)
            };
            if let Some(found) = found {
                crate::compat::cpp_try!(
                    self.placeholder_representatives_
                        .set(entity.as_ptr().cast(), self.representatives_.len() as u32)
                );
                crate::compat::cpp_try!(self.representatives_.push(found.as_ref()));
                entity.copy_typed_key_prefixed(|e| &e.key, found.as_ref(), |f| &f.key);
            } else {
                let key = if lookup {
                    let kept = crate::compat::cpp_try!(
                        self.decltype_words_
                            .alloc_tail_typed_prefixed(base, self.arena_)
                    );
                    entity.set_typed_key_prefixed(|e| &e.key, Some(kept));
                    kept
                } else {
                    entity.as_ref().key.get().must()
                };
                crate::compat::cpp_try!(self.decltype_equivalents_.insert(&key, &entity));
            }
        }
        self.decltype_words_.truncate(base);
        Ok(())
    }

    pub(super) fn equivalent_placeholder(
        &self,
        (placeholder, depth): (&'a TemplateParameterEntity, u32),
        canonical: &[Option<&'a Type>],
        key: &mut Option<DecltypeKey<'a>>,
        shared: &mut bool,
        independent: &mut bool,
        whole: Option<&'a Type>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        self.equivalent_placeholder_prefixed(
            (placeholder, depth),
            canonical,
            key,
            shared,
            independent,
            whole,
        )
    }

    fn equivalent_placeholder_prefixed(
        &self,
        (placeholder, depth): (&'a TemplateParameterEntity, u32),
        canonical: &[Option<&'a Type>],
        key: &mut Option<DecltypeKey<'a>>,
        shared: &mut bool,
        independent: &mut bool,
        whole: Option<&'a Type>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let _qualified = QualifiedNameFrame::new(&self.qualified_names_);
        if placeholder.head_depth.get() == kHeadsSeveral || !placeholder.this_type.is_null() {
            return Ok(None);
        }
        let failure = self.failure_.get();
        let limit = self.names_.limit();
        self.soft_substitution_
            .set(self.soft_substitution_.get().wrapping_add(1));
        self.failure_.set(SubstitutionFailure::empty());
        self.names_.set_limit(if placeholder.ordinal.get() != 0 {
            placeholder.ordinal.get()
        } else {
            limit
        });
        let substitution = Substitution {
            depth,
            arguments: canonical,
            elements: &[],
            bound_element: None,
        };
        let mut base = 0usize;
        let keyed_res = self
            .named_parameters_
            .with_cleared(|| -> Result<bool, AnalyzerFailure> {
                let mut renames = Vec::new();
                let expr_scope = self
                    .types_
                    .template_param_node(placeholder.base.r#type.get().must())
                    .must()
                    .get_same_link(|e| &e.expression_scope)
                    .must();
                let scope = if whole.is_some() {
                    crate::compat::cpp_try!(self.selected_scope(
                        expr_scope,
                        Some(placeholder),
                        depth,
                        canonical,
                        whole,
                        &mut renames,
                    ))
                } else {
                    crate::compat::cpp_try!(self.substituted_scope(
                        expr_scope,
                        &substitution,
                        Some(placeholder),
                        None,
                    ))
                };
                let mut copy = None;
                if !self.failed() {
                    let mut expander =
                        crate::compat::cpp_try!(FrameExpander::new(self, Some(scope.as_ref())));
                    let mut cloner =
                        SyntaxCloner::new(self.arena_.as_discard_arena(), true, expander.get());
                    copy = crate::compat::cpp_try!(
                        (if whole.is_none() {
                            cloner.expr(placeholder.expression.node())
                        } else {
                            cloner.element_expr(placeholder.expression.node(), &renames)
                        })
                        .map_err(|e| match e.into_kind() {
                            CloneFailureKind::Allocation(e) => AnalyzerFailure::Allocation(e),
                            CloneFailureKind::Expansion(e) => e,
                        })
                    );
                }
                base = self.decltype_words_.len();
                self.body_
                    .with_cleared(|| -> Result<bool, AnalyzerFailure> {
                        Ok(match copy {
                            Some(copy) if !self.failed() => {
                                crate::compat::cpp_try!(self.placeholder_words(
                                    copy,
                                    scope,
                                    placeholder.expression_scope.get(),
                                    placeholder.non_type.get(),
                                    placeholder.value_type.get(),
                                    None,
                                )) && !self.failed()
                            }
                            _ => false,
                        })
                    })
            });
        let keyed = crate::compat::cpp_try!(keyed_res);
        self.names_.set_limit(limit);
        self.soft_substitution_
            .set(self.soft_substitution_.get().wrapping_sub(1));
        self.failure_.set(failure);
        let mut found = None;
        if keyed {
            if placeholder.non_type.get() && (self.decltype_words_.at_u64(base) & 1) == 0 {
                for &arg in canonical {
                    if *independent {
                        break;
                    }
                    *independent = crate::compat::cpp_try!(self.names_ordering_argument(arg));
                }
                *independent = *independent
                    || (whole.is_some()
                        && crate::compat::cpp_try!(self.names_ordering_argument(whole)));
            }
            if let Some(entry_node) = self
                .decltype_placeholders_
                .find_typed_key_tail(&self.decltype_words_, base)
            {
                let entry = entry_node.as_ref();
                let mut framed = !entry.pending.is_null();
                let mut scope = entry.expression_scope.get();
                while let Some(current) = scope {
                    if framed {
                        break;
                    }
                    framed = current.kind == ScopeKind::TemplateParameters
                        && !Scope::dumped(current)
                        && current.lists.get() == 0;
                    scope = current.parent.get();
                }
                found = if framed {
                    None
                } else {
                    entry.base.r#type.get()
                };
                if framed {
                    *key = entry.key.get();
                }
            } else {
                *key = Some(crate::compat::cpp_try!(
                    self.decltype_words_
                        .alloc_tail_typed_prefixed(base, self.arena_)
                ));
                let slice = all_some_refs(canonical).must();
                let pack = crate::compat::cpp_try!(self.types_.pack(slice));
                *shared = !Self::names_placeholder(Some(pack), 0)
                    && (whole.is_none() || !Self::names_placeholder(whole, 0));
            }
        }
        self.decltype_words_.truncate(base);
        Ok(found)
    }

    #[inline(never)]
    pub(super) fn substituted_value(
        &self,
        keyed: &'a TemplateParameterEntity,
        (placeholder, earlier): (&'a TemplateParameterEntity, Option<&'a PendingSubstitution>),
        depth: u32,
        canonical: &[Option<&'a Type>],
        mut dependent: bool,
        elements: Option<&[i32]>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let count = elements.map_or(canonical.len(), |e| e.len());
        let canonical_args = &canonical[..count];
        let probe_args = canonical;
        let mut whole = TypeList::new();
        let mut synthetic = false;
        if let Some(elems) = elements {
            let mut extra = canonical[count..].iter();
            for (&elem, &canon_arg) in elems.iter().zip(canonical_args.iter()) {
                let ty = if elem >= 0 {
                    extra.next().must().must()
                } else {
                    canon_arg.must()
                };
                crate::compat::cpp_try!(whole.push(Some(ty)));
                synthetic = synthetic
                    || (elem >= 0 && ty.kind == TypeKind::Pack && elem as u32 >= ty.param_count());
            }
            debug_assert!(extra.next().is_none());
        }
        let mut level = earlier;
        while let Some(current) = level {
            if current.whole_index != 0 {
                dependent = dependent
                    || self.dependent_type(
                        self.pending_whole_arguments_
                            .at(current.whole_index as usize - 1),
                    );
            }
            level = current.earlier.get();
        }
        let mut whole_type = if elements.is_some() && (dependent || synthetic) {
            let slice = all_some_refs(whole.as_slice()).must();
            Some(crate::compat::cpp_try!(self.types_.pack(slice)))
        } else {
            None
        };
        let access = if self.soft_substitution_.get() != 0 {
            self.substitution_context_.get()
        } else {
            None
        };
        let probe = SubstitutionKey {
            placeholder: ptr::from_ref(keyed).cast(),
            arguments: KeySlice::from_slice(probe_args),
            depth,
            context: access.map_or(ptr::null(), SubstitutionContext::entity_ptr),
        };
        if let Some(found) = self.decltype_substitutions_.find_by(&probe) {
            return match found {
                Some(ty) => Ok(Some(ty)),
                None => self.failed_substitution(placeholder),
            };
        }
        let mut result = None;
        let mut invalid = false;
        let incomplete = self.incomplete_classes_seen_.get();
        if !dependent {
            let substitution = Substitution {
                depth,
                arguments: canonical_args,
                elements: &[],
                bound_element: None,
            };
            let mut renames = Vec::new();
            let scope = crate::compat::cpp_try!(self.substituted_expression_scope(
                (placeholder, earlier),
                &substitution,
                elements,
                (&whole, whole_type),
                synthetic,
                &mut renames
            ));
            let open = Self::unsubstituted_depth(placeholder, earlier, depth);
            let mut expander =
                crate::compat::cpp_try!(FrameExpander::new(self, Some(scope.as_ref())));
            let mut cloner =
                SyntaxCloner::new(self.arena_.as_discard_arena(), true, expander.get());
            let copy = crate::compat::cpp_try!(
                if !renames.is_empty() {
                    cloner.element_expr(placeholder.expression.node(), &renames)
                } else {
                    cloner.expr(placeholder.expression.node())
                }
                .map_err(|e| match e.into_kind() {
                    CloneFailureKind::Allocation(e) => AnalyzerFailure::Allocation(e),
                    CloneFailureKind::Expansion(e) => e,
                })
            );
            if self.failed() {
                return Ok(None);
            }
            let copy = copy.must();
            let checked = crate::compat::cpp_try!(Self::enter_instantiation(
                self,
                self.instantiation_depth_.get().wrapping_add(1),
                copy.location,
            ));
            let outcome = crate::compat::cpp_try!(InstantiationContext::with(
                self,
                checked,
                true,
                placeholder.ordinal.get(),
                || -> Result<Option<(Option<&'a Type>, bool)>, AnalyzerFailure> {
                    self.evaluate_substituted_expression(
                        (placeholder, earlier),
                        &substitution,
                        access,
                        scope,
                        copy,
                        open,
                    )
                },
            ));
            let Some((eval_result, eval_invalid)) = outcome else {
                return Ok(None);
            };
            result = eval_result;
            invalid = eval_invalid;
        }
        let memoized = self.incomplete_classes_seen_.get() == incomplete;
        if invalid {
            if memoized && !self.failure_.get().transient {
                crate::compat::cpp_try!(self.memoize_substituted_value(&probe, probe_args, None));
            }
            return Ok(None);
        }
        if result.is_none() {
            let mut key: Option<DecltypeKey<'a>> = None;
            let mut shared = false;
            let mut independent = false;
            if dependent && earlier.is_none() {
                result = crate::compat::cpp_try!(self.equivalent_placeholder_prefixed(
                    (placeholder, depth),
                    canonical_args,
                    &mut key,
                    &mut shared,
                    &mut independent,
                    whole_type,
                ));
            }
            if independent {
                return self.substituted_value(
                    keyed,
                    (placeholder, earlier),
                    depth,
                    canonical,
                    false,
                    elements,
                );
            }
            if result.is_none() {
                if whole_type.is_none() && elements.is_some() {
                    let slice = all_some_refs(whole.as_slice()).must();
                    whole_type = Some(crate::compat::cpp_try!(self.types_.pack(slice)));
                }
                let made = crate::compat::cpp_try!(self.pending_value_entity(
                    placeholder,
                    depth,
                    canonical_args,
                    earlier,
                    whole_type,
                ));
                result = made.as_ref().base.r#type.get();
                if let Some(kept) = key {
                    made.set_typed_key_prefixed(|e| &e.key, Some(kept));
                    if shared {
                        crate::compat::cpp_try!(self.decltype_placeholders_.insert(&kept, &made));
                    }
                }
            }
        }
        if memoized {
            crate::compat::cpp_try!(self.memoize_substituted_value(&probe, probe_args, result));
        }
        Ok(result)
    }

    fn memoize_substituted_value(
        &self,
        probe: &SubstitutionKey<'_>,
        probe_args: &[Option<&'a Type>],
        result: Option<&'a Type>,
    ) -> Result<(), AnalyzerFailure> {
        let copied = crate::compat::cpp_try!(self.arena_.copy_slice(probe_args));
        let key = SubstitutionKey {
            placeholder: probe.placeholder,
            arguments: KeySlice::from_slice(copied),
            depth: probe.depth,
            context: probe.context,
        };
        crate::compat::cpp_try!(self.decltype_substitutions_.insert(&key, &result));

        Ok(())
    }

    fn evaluate_substituted_expression(
        &self,
        (placeholder, earlier): (&'a TemplateParameterEntity, Option<&'a PendingSubstitution>),
        substitution: &Substitution<'_, 'a>,
        access: Option<SubstitutionContext<'a>>,
        scope: ArenaNode<'a, Scope>,
        copy: Node<'a, Expr>,
        open: bool,
    ) -> Result<Option<(Option<&'a Type>, bool)>, AnalyzerFailure> {
        let access_point = if let Some(access_ctx) = access {
            Some(match access_ctx {
                SubstitutionContext::Class(class) => AccessPoint::Class {
                    parent: class.base.owner.get(),
                    class,
                },
                SubstitutionContext::Function(function) => {
                    let parent = if !function.body.is_null()
                        && function.inline_member.get()
                        && let Some(tp) = function.template_parameters.get()
                    {
                        Some(tp)
                    } else {
                        function.base.owner.get()
                    };
                    AccessPoint::Function { parent, function }
                }
            })
        } else if placeholder.friend_keyed.get() {
            Some(AccessPoint::Scope(Self::enclosing_namespace(
                placeholder.expression_scope.get().must(),
            )))
        } else {
            None
        };
        self.access_point_.set(access_point);
        self.access_scope_.set(Some(scope.as_ref()));
        let evaluate = || -> Result<Option<(Option<&'a Type>, bool)>, AnalyzerFailure> {
            let mut eval_result = None;
            if !placeholder.non_type.get() {
                if !open {
                    eval_result =
                        crate::compat::cpp_try!(self.decltype_type(Some(copy), Some(scope)));
                }
            } else if !open {
                let mut target = placeholder.value_type.get();
                let has_target = target.is_some();
                let mut level = earlier;
                while let Some(t) = target
                    && let Some(current) = level
                {
                    let level_pack = current.arguments.get().must();
                    let sub = Substitution {
                        depth: current.depth,
                        arguments: refs_as_opt_refs(level_pack.param_list()),
                        elements: &[],
                        bound_element: None,
                    };
                    target = crate::compat::cpp_try!(self.substitute(Some(t), &sub));
                    level = current.earlier.get();
                }
                if let Some(t) = target {
                    target = crate::compat::cpp_try!(self.substitute(Some(t), substitution));
                }
                if self.failed() || (has_target && target.is_none()) {
                    return Ok(None);
                }
                if target.is_none_or(|t| !self.dependent_type(t)) {
                    eval_result =
                        crate::compat::cpp_try!(self.template_value(copy, scope, target, false,));
                }
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.graph_
                        .value_substitutions
                        .set(self.graph_.value_substitutions.get().wrapping_add(1));
                }
                #[cfg(feature = "telemetry-off")]
                {
                    self.graph_
                        .value_substitutions
                        .update(|mut counter| *counter.pre_increment());
                }
            } else {
                self.template_depth_
                    .set(self.template_depth_.get().wrapping_add(1));
                let mut value = Constant::zero();
                let mut kind = IntegralKind::new(0, false, false, false);
                if crate::compat::cpp_try!(self.constant_value(
                    Some(copy),
                    Some(scope),
                    &mut value,
                    false,
                )) && let Some(value_type) = value.r#type
                    && IntegralKindOf(value_type, &mut kind)
                {
                    eval_result = Some(crate::compat::cpp_try!(
                        self.types_.value(value_type.unqualified_type(), value.bits)
                    ));
                }
                self.template_depth_
                    .set(self.template_depth_.get().wrapping_sub(1));
            }
            Ok(Some((eval_result, self.failed())))
        };
        if let Some(placeholder_this) = placeholder.this_type.get() {
            let Some(this_type) =
                crate::compat::cpp_try!(self.substitute(Some(placeholder_this), substitution))
            else {
                return Ok(None);
            };
            let mut body = BodyContext::zeroed();
            body.this_type = Some(this_type);
            self.with_body_context(body, evaluate)
        } else {
            evaluate()
        }
    }

    fn substituted_expression_scope(
        &self,
        (placeholder, earlier): (&'a TemplateParameterEntity, Option<&'a PendingSubstitution>),
        substitution: &Substitution<'_, 'a>,
        elements: Option<&[i32]>,
        (whole, whole_type): (&TypeList<'a>, Option<&'a Type>),
        synthetic: bool,
        renames: &mut Vec<(&'a Identifier, &'a Identifier)>,
    ) -> Result<ArenaNode<'a, Scope>, AnalyzerFailure> {
        let depth = substitution.depth;
        let canonical_args = substitution.arguments;
        let whole_names = if let Some(elems) = elements
            && !synthetic
        {
            crate::compat::cpp_try!(self.element_renames(
                placeholder.expression_scope.get(),
                depth,
                elems,
                placeholder.nested_packs.get(),
                renames,
            ))
        } else {
            false
        };
        let mut scope_node = self
            .types_
            .template_param_node(placeholder.base.r#type.get().must())
            .must()
            .get_same_link(|e| &e.expression_scope)
            .must();
        let mut operand = Some(placeholder);
        let mut level = earlier;
        while let Some(current) = level {
            let level_pack = current.arguments.get().must();
            let level_args = refs_as_opt_refs(level_pack.param_list());
            let sub = Substitution {
                depth: current.depth,
                arguments: level_args,
                elements: &[],
                bound_element: None,
            };
            let captured = if current.whole_index == 0 {
                None
            } else {
                Some(
                    self.pending_whole_arguments_
                        .at(current.whole_index as usize - 1),
                )
            };
            let next_scope = if let Some(captured) = captured {
                crate::compat::cpp_try!(self.selected_scope(
                    scope_node,
                    Some(placeholder),
                    sub.depth,
                    level_args,
                    Some(captured),
                    renames,
                ))
            } else {
                crate::compat::cpp_try!(self.substituted_scope(scope_node, &sub, operand, None,))
            };
            scope_node = next_scope;
            level = current.earlier.get();
            operand = None;
        }
        let element_slice = match elements {
            Some(elems) if !whole_names => elems,
            _ => &[],
        };
        let element_sub = Substitution {
            depth,
            arguments: whole.as_slice(),
            elements: element_slice,
            bound_element: None,
        };
        let scope = if synthetic {
            crate::compat::cpp_try!(self.selected_scope(
                scope_node,
                Some(placeholder),
                depth,
                canonical_args,
                whole_type,
                renames,
            ))
        } else {
            crate::compat::cpp_try!(self.substituted_scope(
                scope_node,
                if elements.is_none() {
                    substitution
                } else {
                    &element_sub
                },
                operand,
                None,
            ))
        };

        Ok(scope)
    }
}

#[path = "template_placeholders/substitution.rs"]
mod substitution;
