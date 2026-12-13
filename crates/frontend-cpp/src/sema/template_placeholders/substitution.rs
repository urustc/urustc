use super::*;

struct PlaceholderKeyState<'a> {
    base: usize,
    keyed: bool,
    named: u64,
    callee: bool,
    callee_lookup: bool,
    enclosing_sizeof: bool,
    sizeof_packs: bool,
    representative: Option<ArenaNode<'a, TemplateParameterEntity>>,
    alias: Option<DecltypeKey<'a>>,
}
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(in super::super) fn substitute_value(
        &self,
        r#type: &'a Type,
        given: &super::super::template_records_h::Substitution<'_, 'a>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::super::template_records_h::Substitution;
        let placeholder = r#type.entity.get_as::<TemplateParameterEntity>().must();
        if !placeholder.pending.is_null() {
            return self.substitute_pending(r#type, given);
        }
        let mut scratch = TypeList::new();
        let substitution = Substitution {
            depth: given.depth,
            arguments: crate::compat::cpp_try!(Self::effective_arguments(given, &mut scratch)),
            elements: &[],
            bound_element: None,
        };
        let sub_count = substitution.arguments.len();
        let mut canonical = crate::compat::cpp_try!(TypeList::try_with_len(sub_count, None));
        let mut dependent = false;
        for (&arg_opt, slot) in substitution
            .arguments
            .iter()
            .zip(canonical.as_mut_slice().iter_mut())
        {
            let Some(arg) = arg_opt else {
                return Ok(Some(r#type));
            };
            let canon = arg.canonical_type();
            *slot = Some(canon);
            dependent = dependent || self.dependent_type(canon);
        }
        let mut own = dependent;
        if own {
            for (i, &canon) in canonical.as_slice().iter().enumerate() {
                if given.elements.get(i).is_some_and(|&elem| elem >= 0)
                    || !Self::OwnParameter(canon, substitution.depth, i as u32)
                {
                    own = false;
                    break;
                }
            }
        }
        if own {
            return Ok(Some(r#type));
        }
        let mut elements = SmallList::<i32, 8>::new();
        let mut element_packs = false;
        if placeholder.sizeof_packs.get() && !given.elements.is_empty() {
            for (&arg_opt, &elem) in given.arguments.iter().zip(given.elements.iter()) {
                let arg = arg_opt.must();
                let element = elem >= 0 && arg.kind == TypeKind::Pack;
                crate::compat::cpp_try!(elements.push(if element { elem } else { -1 }));
                if element {
                    crate::compat::cpp_try!(canonical.push(Some(arg.canonical_type())));
                    dependent = dependent || self.dependent_type(arg);
                }
                element_packs = element_packs || element;
            }
        }
        self.substituted_value(
            placeholder,
            (placeholder, None),
            substitution.depth,
            canonical.as_slice(),
            dependent,
            if element_packs {
                Some(elements.as_slice())
            } else {
                None
            },
        )
    }
    pub(in super::super) fn substitute_decltype(
        &self,
        r#type: &'a Type,
        given: &super::super::template_records_h::Substitution<'_, 'a>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let result =
            crate::compat::cpp_try!(self.substitute_value(r#type.unqualified_type(), given));
        Ok(match result {
            Some(ty) => Some(crate::compat::cpp_try!(
                self.types_.qualified(ty, r#type.cv)
            )),
            None => None,
        })
    }
    pub(in super::super) fn failed_substitution(
        &self,
        placeholder: &'a TemplateParameterEntity,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        crate::compat::cpp_try!(Self::substitution_error(
            self,
            placeholder.expression.get().must().location,
            super::super::analyzer_h::Message::new(c"an invalid expression in a substitution"),
            false,
        ));
        Ok(None)
    }
    pub(in super::super) fn substitute_pending(
        &self,
        r#type: &'a Type,
        given: &super::super::template_records_h::Substitution<'_, 'a>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let pending = r#type
            .entity
            .get_as::<TemplateParameterEntity>()
            .must()
            .pending
            .get()
            .must();
        let mut levels = SmallList::<&'a PendingSubstitution, 4>::new();
        let mut level = Some(pending);
        while let Some(current) = level {
            crate::compat::cpp_try!(levels.push(current));
            level = current.earlier.get();
        }
        let mut arguments = TypeList::new();
        let mut starts = SmallList::<u32, 4>::new();
        let mut wholes = SmallList::<Option<&'a Type>, 4>::new();
        let mut changed = false;
        let mut covered = false;
        for &level in levels.as_slice() {
            crate::compat::cpp_try!(starts.push(arguments.len() as u32));
            let recorded = level.arguments.get().must();
            let captured = if level.whole_index == 0 {
                None
            } else {
                Some(
                    self.pending_whole_arguments_
                        .at(level.whole_index as usize - 1),
                )
            };
            let mut whole = SmallList::<&'a Type, 8>::new();
            let recorded_params = recorded.param_list();
            let captured_params = captured.map(Type::param_list);
            for (k, &rec) in recorded_params.iter().enumerate() {
                let Some(argument) = crate::compat::cpp_try!(self.substitute(Some(rec), given))
                else {
                    return Ok(None);
                };
                let canon = argument.canonical_type();
                crate::compat::cpp_try!(arguments.push(Some(canon)));
                changed = changed || !ptr::eq(canon, rec);
                if let Some(cap_params) = captured_params {
                    let original = cap_params[k];
                    let value = if ptr::eq(original, rec) {
                        argument
                    } else {
                        let Some(sub) =
                            crate::compat::cpp_try!(self.substitute(Some(original), given))
                        else {
                            return Ok(None);
                        };
                        sub
                    };
                    let value_canon = value.canonical_type();
                    crate::compat::cpp_try!(whole.push(value_canon));
                    changed = changed || !ptr::eq(value_canon, original);
                }
            }
            let whole_pack = if captured.is_none() {
                None
            } else {
                Some(crate::compat::cpp_try!(self.types_.pack(whole.as_slice())))
            };
            crate::compat::cpp_try!(wholes.push(whole_pack));
            covered = covered || level.depth == given.depth;
        }
        crate::compat::cpp_try!(starts.push(arguments.len() as u32));
        let placeholder = pending.placeholder.get().must();
        let mut added = TypeList::new();
        let mut added_whole = None;
        let mut declared = false;
        let mut scope = placeholder.expression_scope.get();
        while let Some(current) = scope
            && !declared
        {
            declared = Self::DeclaresDepth(Some(current), given.depth);
            scope = current.parent.get();
        }
        if !covered && declared {
            let mut scratch = TypeList::new();
            let effective = crate::compat::cpp_try!(Self::effective_arguments(given, &mut scratch));
            for &item in effective {
                let Some(item) = item else {
                    added.truncate(0);
                    break;
                };
                crate::compat::cpp_try!(added.push(Some(item.canonical_type())));
            }
            if !added.is_empty() && placeholder.sizeof_packs.get() && !given.elements.is_empty() {
                let mut whole = SmallList::<&'a Type, 8>::new();
                let mut selected = false;
                for ((&orig_opt, &elem), &added_item) in given
                    .arguments
                    .iter()
                    .zip(given.elements.iter())
                    .zip(added.as_slice().iter())
                {
                    let original = orig_opt.must();
                    let element = elem >= 0 && original.kind == TypeKind::Pack;
                    let value = if element {
                        original.canonical_type()
                    } else {
                        added_item.must()
                    };
                    crate::compat::cpp_try!(whole.push(value));
                    selected = selected || element;
                }
                if selected {
                    added_whole = Some(crate::compat::cpp_try!(self.types_.pack(whole.as_slice())));
                }
            }
        }
        if !changed && added.is_empty() {
            return Ok(Some(r#type));
        }
        let mut keyed = placeholder;
        let mut earlier = None;
        let mut result = r#type;
        let mut i = levels.len() + if added.is_empty() { 0 } else { 1 };
        while i != 0 {
            i -= 1;
            let last = i == levels.len();
            let base_slice = if last {
                added.as_slice()
            } else {
                &arguments.as_slice()[starts[i] as usize..starts[i + 1] as usize]
            };
            let mut dependent = false;
            for &item in base_slice {
                dependent = dependent || self.dependent_type(item.must());
            }
            let whole = if last { added_whole } else { wholes[i] };
            let mut complete = TypeList::new();
            let mut elements = SmallList::<i32, 8>::new();
            if let Some(whole_type) = whole {
                let whole_params = whole_type.param_list();
                for (&original, &item) in whole_params.iter().zip(base_slice.iter()) {
                    crate::compat::cpp_try!(complete.push(item));
                    let element = if !item.is_some_and(|t| ptr::eq(original, t))
                        && original.kind == TypeKind::Pack
                    {
                        original.param_count() as i32
                    } else {
                        -1
                    };
                    crate::compat::cpp_try!(elements.push(element));
                }
                for (&original, &elem) in whole_params.iter().zip(elements.as_slice().iter()) {
                    if elem >= 0 {
                        crate::compat::cpp_try!(complete.push(Some(original)));
                    }
                    dependent = dependent || self.dependent_type(original);
                }
            }
            let Some(next_result) = crate::compat::cpp_try!(self.substituted_value(
                keyed,
                (placeholder, earlier),
                if last { given.depth } else { levels[i].depth },
                if whole.is_some() {
                    complete.as_slice()
                } else {
                    base_slice
                },
                dependent,
                if whole.is_some() {
                    Some(elements.as_slice())
                } else {
                    None
                },
            )) else {
                return Ok(None);
            };
            result = next_result;
            if result.kind != TypeKind::TemplateParameter {
                break;
            }
            let Some(entity) = result.entity.get_as::<TemplateParameterEntity>() else {
                break;
            };
            let Some(next_pending) = entity.pending.get() else {
                break;
            };
            keyed = entity;
            earlier = Some(next_pending);
        }
        Ok(Some(result))
    }
    #[inline(always)]
    pub(in super::super) fn decltype_words_plain(
        &self,
        expr: Option<Node<'a, Expr>>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        self.decltype_words(expr, scope, None)
    }
    #[inline(never)]
    pub(in super::super) fn decltype_words(
        &self,
        expr: Option<Node<'a, Expr>>,
        scope: ArenaNode<'a, Scope>,
        trait_arg: Option<&mut Option<&'a Type>>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(node) = expr else {
            crate::compat::cpp_try!(self.decltype_words_.push_u64(kWordAbsent));
            return Ok(true);
        };
        if Self::stack_half_used(self) {
            return Ok(false);
        }
        let kind = node.kind.0 as u64;
        match node.kind {
            ExprKind::Requires => {
                return self.requires_words(node.cast::<RequiresExpr>().get(), scope);
            }
            ExprKind::Id | ExprKind::Concept => {
                let start = self.decltype_words_.len();
                crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordNode, kind)));
                let mut constant = Constant::zero();
                if !crate::compat::cpp_try!(self.name_words(
                    node.cast::<IdExpr>().get().name.get().must().get(),
                    scope,
                    true,
                    Some(&mut constant),
                    None,
                )) {
                    return Ok(false);
                }
                if constant.r#type.is_some() {
                    self.decltype_words_.truncate(start);
                    crate::compat::cpp_try!(ConstantWords(&self.decltype_words_, &constant));
                }
                return Ok(true);
            }
            ExprKind::Literal => {
                return self.literal_type_words(node);
            }
            ExprKind::KeywordLiteral => {
                return self.keyword_literal_type_words(scope, node, kind);
            }
            ExprKind::Paren => {
                crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordNode, kind)));
                return self
                    .decltype_words_plain(Some(node.cast::<ParenExpr>().get().inner.get()), scope);
            }
            ExprKind::Binary | ExprKind::Assign => {
                let b = node.cast::<BinaryExpr>().get();
                crate::compat::cpp_try!(
                    self.decltype_words_
                        .push_u64(Word(kWordNode, kind | (b.op.0 as u64) << 8))
                );
                return Ok(
                    crate::compat::cpp_try!(self.decltype_words_plain(b.left.get(), scope))
                        && crate::compat::cpp_try!(self.decltype_words_plain(b.right.get(), scope)),
                );
            }
            ExprKind::Conditional => {
                crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordNode, kind)));
                let c = node.cast::<ConditionalExpr>().get();
                return Ok(crate::compat::cpp_try!(
                    self.decltype_words_plain(c.condition.get(), scope)
                ) && crate::compat::cpp_try!(
                    self.decltype_words_plain(c.then_expr.get(), scope)
                ) && crate::compat::cpp_try!(
                    self.decltype_words_plain(c.else_expr.get(), scope)
                ));
            }
            ExprKind::Unary | ExprKind::Postfix => {
                let u = node.cast::<UnaryExpr>().get();
                crate::compat::cpp_try!(
                    self.decltype_words_
                        .push_u64(Word(kWordNode, kind | (u.op.0 as u64) << 8))
                );
                return self.decltype_words_plain(u.operand.get(), scope);
            }
            ExprKind::Call => {
                let call = node.cast::<CallExpr>();
                let c = call.get();
                crate::compat::cpp_try!(
                    self.decltype_words_
                        .push_u64(Word(kWordNode, kind | (c.arguments.len() as u64) << 8))
                );
                let callee_node = c.callee.node().must();
                // Kind Id exactly, as the C++ tests (a concept-id shares the record).
                let callee_name = if callee_node.kind == ExprKind::Id {
                    callee_node
                        .downcast::<IdExpr>()
                        .and_then(|id| id.get().name.get())
                } else {
                    None
                };
                if let Some(callee) = callee_name
                    && !callee.qualified()
                    && !callee.global
                {
                    crate::compat::cpp_try!(
                        self.decltype_words_
                            .push_u64(Word(kWordNode, ExprKind::Id.0 as u64))
                    );
                    if !crate::compat::cpp_try!(self.name_words(
                        callee.get(),
                        scope,
                        true,
                        None,
                        Some(c),
                    )) {
                        return Ok(false);
                    }
                } else if !crate::compat::cpp_try!(
                    self.decltype_words_plain(Some(callee_node), scope)
                ) {
                    return Ok(false);
                }
                for arg in c.arguments.as_slice() {
                    if !crate::compat::cpp_try!(self.decltype_words_plain(arg.get(), scope)) {
                        return Ok(false);
                    }
                }
                return Ok(true);
            }
            ExprKind::Subscript => {
                crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordNode, kind)));
                let s = node.cast::<SubscriptExpr>().get();
                return Ok(
                    crate::compat::cpp_try!(self.decltype_words_plain(s.base.get(), scope))
                        && crate::compat::cpp_try!(self.decltype_words_plain(s.index.get(), scope)),
                );
            }
            ExprKind::Member => {
                let m = node.cast::<MemberExpr>().get();
                crate::compat::cpp_try!(
                    self.decltype_words_
                        .push_u64(Word(kWordNode, kind | (m.op.0 as u64) << 8))
                );
                return Ok(crate::compat::cpp_try!(
                    self.decltype_words_plain(m.base.node(), scope)
                ) && crate::compat::cpp_try!(self.name_words(
                    m.member.get().must().get(),
                    scope,
                    false,
                    None,
                    None,
                )));
            }
            ExprKind::Cast => {
                let c = node.cast::<CastExpr>().get();
                let Some(ty) =
                    crate::compat::cpp_try!(self.type_id(c.r#type.get().must().get(), scope))
                else {
                    return Ok(false);
                };
                let ty = ty.canonical_type();
                crate::compat::cpp_try!(
                    self.decltype_words_
                        .push_u64(Word(kWordNode, kind | (c.cast.0 as u64) << 8))
                );
                crate::compat::cpp_try!(self.decltype_words_.push_p0(Some(ty)));
                self.keyed_dependent_
                    .set(self.keyed_dependent_.get() || self.dependent_type(ty));
                return self.decltype_words_plain(c.operand.get(), scope);
            }
            ExprKind::FunctionalCast => {
                let c = node.cast::<FunctionalCastExpr>().get();
                let mut spec = Specifiers::zeroed();
                crate::compat::cpp_try!(self.specifiers(
                    c.r#type.view(),
                    scope,
                    &mut spec,
                    false,
                    self.cxx17_.get(),
                ));
                let Some(ty) = spec.r#type else {
                    return Ok(false);
                };
                crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(
                    kWordNode,
                    kind | (c.arguments.len() as u64) << 8 | (u64::from(!c.braced.is_null()) << 24),
                )));
                crate::compat::cpp_try!(self.decltype_words_.push_p0(Some(ty.canonical_type())));
                self.keyed_dependent_
                    .set(self.keyed_dependent_.get() || self.dependent_type(ty));
                if let Some(braced) = c.braced.get() {
                    return self.decltype_words_plain(Some(braced.upcast()), scope);
                }
                for arg in c.arguments.as_slice() {
                    if !crate::compat::cpp_try!(self.decltype_words_plain(arg.get(), scope)) {
                        return Ok(false);
                    }
                }
                return Ok(true);
            }
            ExprKind::SizeofPack => {
                return self.pack_size_type_words(scope, node, kind);
            }
            ExprKind::PackExpansion => {
                crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordNode, kind)));
                return self.decltype_words_plain(
                    node.cast::<PackExpansionExpr>().get().pattern.get(),
                    scope,
                );
            }
            ExprKind::Fold => {
                let f = node.cast::<FoldExpr>().get();
                let flags = kind
                    | (f.op.0 as u32).wrapping_shl(8) as u64
                    | u64::from(f.right) << 16
                    | u64::from(!f.init.is_null()) << 17;
                crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordNode, flags)));
                return Ok(crate::compat::cpp_try!(
                    self.decltype_words_plain(f.pattern.get(), scope)
                ) && (f.init.is_null()
                    || crate::compat::cpp_try!(self.decltype_words_plain(f.init.get(), scope))));
            }
            ExprKind::Throw => {
                let operand = node.cast::<ThrowExpr>().get().operand.get();
                crate::compat::cpp_try!(
                    self.decltype_words_
                        .push_u64(Word(kWordNode, kind | u64::from(operand.is_none()) << 8))
                );
                return Ok(operand.is_none()
                    || crate::compat::cpp_try!(self.decltype_words_plain(operand, scope)));
            }
            ExprKind::New => {
                return self.new_expression_type_words(scope, node, kind);
            }
            ExprKind::Delete => {
                let freed = node.cast::<DeleteExpr>().get();
                crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(
                    kWordNode,
                    kind | u64::from(freed.global) << 8 | u64::from(freed.array) << 9,
                )));
                return self.decltype_words_plain(freed.operand.get(), scope);
            }
            ExprKind::Sizeof | ExprKind::TypeTrait => return self.size_words(node, scope),
            ExprKind::BuiltinTrait => {
                return self.trait_words(node.cast::<BuiltinTraitExpr>(), scope, trait_arg);
            }
            ExprKind::BracedInit => {
                let list = node.cast::<BracedInitList>().get();
                crate::compat::cpp_try!(
                    self.decltype_words_
                        .push_u64(Word(kWordNode, kind | (list.elements.len() as u64) << 8))
                );
                for elem in list.elements.as_slice() {
                    if !crate::compat::cpp_try!(self.decltype_words_plain(elem.get(), scope)) {
                        return Ok(false);
                    }
                }
                return Ok(true);
            }
            _ => (),
        }
        Ok(false)
    }

    fn new_expression_type_words(
        &self,
        scope: ArenaNode<'a, Scope>,
        node: Node<'a, Expr>,
        kind: u64,
    ) -> Result<bool, AnalyzerFailure> {
        use super::super::ast_types_h::{DeclaratorSuffixKind, InitializerKind};
        let made = node.cast::<NewExpr>().get();
        let raw_type = made.r#type.get().must();
        let mut bound = None;
        if let Some(decl) = raw_type.get().declarator.get()
            && let Some(first) = decl.get().suffixes.as_slice().first()
            && first.kind == DeclaratorSuffixKind::Array
        {
            bound = first.bound.get();
            if bound.is_none() {
                return Ok(false);
            }
        }
        let initializer = made.initializer.get();
        let mut list: Option<Node<'a, BracedInitList>> = None;
        let mut form = 0u64;
        let mut count = 0u64;
        if let Some(init) = initializer {
            let init = init.get();
            if init.kind == InitializerKind::Parenthesized {
                form = 1;
                count = init.arguments.len() as u64;
            } else if init.kind == InitializerKind::Braced
                && let Some(braced) = init
                    .expression
                    .get()
                    .and_then(|e| e.downcast::<BracedInitList>())
            {
                form = 2;
                count = braced.get().elements.len() as u64;
                list = Some(braced);
            } else {
                return Ok(false);
            }
        }
        if made.placement.len() > 0xffff || count > 0xffff {
            return Ok(false);
        }
        let Some(ty) =
            crate::compat::cpp_try!(self.type_id_without_outer_array(raw_type.get(), scope))
        else {
            return Ok(false);
        };
        crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(
            kWordNode,
            kind | (made.placement.len() as u64) << 8
                | u64::from(made.global) << 24
                | u64::from(bound.is_some()) << 25
                | form << 26
                | count << 28,
        )));
        crate::compat::cpp_try!(self.decltype_words_.push_p0(Some(ty.canonical_type())));
        self.keyed_dependent_
            .set(self.keyed_dependent_.get() || self.dependent_type(ty));
        if let Some(bound_expr) = bound
            && !crate::compat::cpp_try!(self.decltype_words_plain(Some(bound_expr), scope))
        {
            return Ok(false);
        }
        for place in made.placement.as_slice() {
            if !crate::compat::cpp_try!(self.decltype_words_plain(place.get(), scope)) {
                return Ok(false);
            }
        }
        if let Some(braced) = list {
            for elem in braced.get().elements.as_slice() {
                if !crate::compat::cpp_try!(self.decltype_words_plain(elem.get(), scope)) {
                    return Ok(false);
                }
            }
        } else if let Some(init) = initializer
            && form == 1
        {
            for arg in init.get().arguments.as_slice() {
                if !crate::compat::cpp_try!(self.decltype_words_plain(arg.get(), scope)) {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    fn pack_size_type_words(
        &self,
        scope: ArenaNode<'a, Scope>,
        node: Node<'a, Expr>,
        kind: u64,
    ) -> Result<bool, AnalyzerFailure> {
        let found = crate::compat::cpp_try!(self.names_.unqualified(
            scope.as_ref(),
            node.cast::<SizeofPackExpr>().get().pack.get().must(),
            LookupFilter::Ordinary,
        ));
        let Some(binding) = found.binding.filter(|_| !found.ambiguous) else {
            return Ok(false);
        };
        let binding_ref = binding.as_ref();
        self.keyed_sizeof_pack_.set(true);
        if let Some(bound) = binding_ref.r#type.get()
            && bound.kind == TypeKind::BoundPack
        {
            let captured = bound.element_type().must();
            if self.captured_pack_bindings_.find(binding.as_ptr().cast())
                == super::super::pointer_map_h::PointerMap::kMissing
            {
                crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordNode, kind)));
                crate::compat::cpp_try!(self.decltype_words_.push_p1(bound.entity.handle()));
                self.keyed_dependent_.set(true);
                return Ok(true);
            }
            if let [first] = captured.param_list()
                && first.kind == TypeKind::TemplateParameter
                && let Some(scalar) = first.entity.get_as::<TemplateParameterEntity>()
                && !scalar.pack.get()
                && !super::super::entity_records_h::IsPlaceholder(scalar)
                && scalar.qualifier.is_null()
            {
                crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordNode, kind)));
                crate::compat::cpp_try!(
                    self.decltype_words_
                        .push_p1(scalar.canonical.handle().map(GraphRef::upcast))
                );
                self.keyed_dependent_.set(true);
                return Ok(true);
            }
            crate::compat::cpp_try!(
                self.decltype_words_
                    .push_u64(Word(kWordNode, kind | 2 << 8))
            );
            crate::compat::cpp_try!(self.decltype_words_.push_p0(Some(captured)));
            self.keyed_dependent_.set(true);
            return Ok(true);
        }
        let Some(entity) = binding_ref.entity.get() else {
            return Ok(false);
        };
        if binding_ref.kind == BindingKind::Parameter
            && let Some(binding_ty) = binding_ref.r#type.get()
            && PrototypeScope(entity.owner.get())
        {
            crate::compat::cpp_try!(
                self.decltype_words_
                    .push_u64(Word(kWordNode, kind | 1 << 8))
            );
            let word =
                crate::compat::cpp_try!(self.parameter_word(binding_ref, Some(scope.as_ref())));
            crate::compat::cpp_try!(self.decltype_words_.push_u64(word));
            self.note_named_parameter(word);
            crate::compat::cpp_try!(
                self.decltype_words_
                    .push_p0(Some(binding_ty.canonical_type()))
            );
            self.keyed_dependent_.set(true);
            return Ok(true);
        }
        let Some(param) = binding_ref.entity.get_as::<TemplateParameterEntity>() else {
            return Ok(false);
        };
        crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordNode, kind)));
        crate::compat::cpp_try!(
            self.decltype_words_
                .push_p1(param.canonical.handle().map(GraphRef::upcast))
        );
        self.keyed_dependent_.set(true);
        Ok(true)
    }

    fn keyword_literal_type_words(
        &self,
        scope: ArenaNode<'a, Scope>,
        node: Node<'a, Expr>,
        kind: u64,
    ) -> Result<bool, AnalyzerFailure> {
        let keyword = node.cast::<KeywordLiteralExpr>().keyword;
        if keyword == TokenKind::KW_TRUE || keyword == TokenKind::KW_FALSE {
            let value = if keyword == TokenKind::KW_TRUE { 1 } else { 0 };
            let ty = self.types_.fundamental_ref(FundamentalType::Bool).must();
            crate::compat::cpp_try!(ConstantWords(
                &self.decltype_words_,
                &Constant {
                    bits: value,
                    r#type: Some(ty),
                },
            ));
            return Ok(true);
        }
        crate::compat::cpp_try!(
            self.decltype_words_
                .push_u64(Word(kWordNode, kind | (keyword.0 as u64) << 8))
        );
        if keyword == TokenKind::KW_THIS
            && let Some(ty) = self.body_this_type()
        {
            crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordThis, 1)));
            crate::compat::cpp_try!(self.decltype_words_.push_p0(Some(ty.canonical_type())));
            self.keyed_dependent_
                .set(self.keyed_dependent_.get() || self.dependent_type(ty));
        } else if keyword == TokenKind::KW_THIS {
            let mut cls = Some(scope.as_ref());
            while let Some(c) = cls
                && c.kind != ScopeKind::Class
            {
                cls = c.parent.get();
            }
            crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordThis, 0)));
            crate::compat::cpp_try!(
                self.decltype_words_
                    .push_p1(cls.and_then(|c| c.entity.handle()))
            );
            self.keyed_dependent_.set(
                self.keyed_dependent_.get() || Self::TemplatedClassScope(Some(scope.as_ref())),
            );
        }
        Ok(true)
    }

    fn literal_type_words(&self, node: Node<'a, Expr>) -> Result<bool, AnalyzerFailure> {
        let spelling = &node.cast::<LiteralExpr>().get().spelling;
        let mut ty = FundamentalType::Int;
        let mut bits = 0u64;
        let mut integral = false;
        let typed = crate::compat::cpp_try!(LiteralValue(
            spelling,
            &mut ty,
            &mut bits,
            &mut integral,
            self.cxx_edition_.get(),
        ));
        if typed && integral {
            let literal_type = self.types_.fundamental_ref(ty).must();
            if literal_type.layout_flags.plain_char_unsigned() {
                bits &= 0xff;
            }
            crate::compat::cpp_try!(ConstantWords(
                &self.decltype_words_,
                &Constant {
                    bits,
                    r#type: Some(literal_type),
                },
            ));
            return Ok(true);
        }
        let bytes = spelling.bytes();
        crate::compat::cpp_try!(
            self.decltype_words_
                .push_u64(Word(kWordLiteral, bytes.len() as u64))
        );
        for chunk in bytes.chunks(8) {
            let mut buf = [0u8; 8];
            buf[..chunk.len()].copy_from_slice(chunk);
            let packed = u64::from_ne_bytes(buf);
            crate::compat::cpp_try!(self.decltype_words_.push_u64(packed));
        }
        let literal_type = if typed {
            Some(self.types_.fundamental_ref(ty).must())
        } else {
            None
        };
        crate::compat::cpp_try!(self.decltype_words_.push_p0(literal_type));
        crate::compat::cpp_try!(self.decltype_words_.push_u64(if typed { bits } else { 0 }));
        Ok(true)
    }
    pub(in super::super) fn size_words(
        &self,
        expr: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        let size = expr.kind == ExprKind::Sizeof;
        let (ty, operand, keyword) = if size {
            let s = expr.cast::<SizeofExpr>().get();
            (s.r#type.get(), s.operand.get(), 0u64)
        } else {
            let t = expr.cast::<TypeTraitExpr>().get();
            (t.r#type.get(), t.operand.get(), t.keyword.0 as u64)
        };
        let mut value = Constant::zero();
        if ty.is_none()
            && operand.is_some()
            && !crate::compat::cpp_try!(self.instantiation_dependent(
                operand,
                scope.as_ref(),
                false
            ))
            && crate::compat::cpp_try!(self.constant_value(
                Some(expr),
                Some(scope),
                &mut value,
                false,
            ))
        {
            crate::compat::cpp_try!(ConstantWords(&self.decltype_words_, &value));
            return Ok(true);
        }
        crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(
            kWordNode,
            expr.kind.0 as u64 | keyword << 8 | u64::from(ty.is_some()) << 24,
        )));
        if let Some(written_ty) = ty {
            // An invalid type in a substitution (14.8.2p8), as in trait_words.
            let Some(operand_type) = crate::compat::cpp_try!(self.type_id(written_ty.get(), scope))
            else {
                return Ok(false);
            };
            let operand_type = operand_type.canonical_type();
            crate::compat::cpp_try!(self.decltype_words_.push_p0(Some(operand_type)));
            self.keyed_dependent_
                .set(self.keyed_dependent_.get() || self.dependent_type(operand_type));
            return Ok(true);
        }
        self.decltype_words_plain(operand, scope)
    }
    pub(in super::super) fn trait_words(
        &self,
        t: Node<'a, BuiltinTraitExpr>,
        scope: ArenaNode<'a, Scope>,
        mut trait_arg: Option<&mut Option<&'a Type>>,
    ) -> Result<bool, AnalyzerFailure> {
        let t = t.get();
        crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(
            kWordNode,
            ExprKind::BuiltinTrait.0 as u64
                | (t.r#trait.0 as u64) << 8
                | (t.types.len() as u64) << 16,
        )));
        for type_ref in t.types.iter() {
            let Some(ty) =
                crate::compat::cpp_try!(self.type_id(type_ref.get().must().get(), scope,))
            else {
                return Ok(false);
            };
            let canonical = ty.canonical_type();
            if let Some(slot) = trait_arg.as_deref_mut()
                && t.types.len() == 1
                && t.operand.is_null()
            {
                *slot = Some(canonical);
            }
            crate::compat::cpp_try!(self.decltype_words_.push_p0(Some(canonical)));
            self.keyed_dependent_
                .set(self.keyed_dependent_.get() || self.dependent_type(ty));
        }
        Ok(t.operand.is_null()
            || crate::compat::cpp_try!(self.decltype_words_plain(t.operand.get(), scope)))
    }
    pub(in super::super) fn dependent_arguments(
        &self,
        call: Node<'a, CallExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        self.dependent_arguments_ref(call.get(), scope)
    }
    pub(super) fn dependent_arguments_ref(
        &self,
        call: &'a CallExpr,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        for arg in call.arguments.as_slice() {
            if crate::compat::cpp_try!(self.type_dependent(arg.get(), scope)) {
                return Ok(true);
            }
        }
        Ok(false)
    }
    #[inline(never)]
    pub(in super::super) fn placeholder_words(
        &self,
        operand: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
        home: Option<&'a Scope>,
        value: bool,
        target: Option<&'a Type>,
        trait_arg: Option<&mut Option<&'a Type>>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut in_body = false;
        let mut s = Some(scope.as_ref());
        while let Some(s_ref) = s
            && s_ref.kind != ScopeKind::TemplateParameters
            && !in_body
        {
            in_body = s_ref.kind == ScopeKind::Block
                || (s_ref.kind == ScopeKind::Function && !s_ref.entity.is_null());
            s = s_ref.parent.get();
        }
        let mut space = home;
        while let Some(s_ref) = space
            && s_ref.kind != ScopeKind::Namespace
        {
            space = s_ref.parent.get();
        }
        let mut cls = home;
        while let Some(c_ref) = cls
            && c_ref.kind != ScopeKind::Class
        {
            cls = c_ref.parent.get();
        }
        if let Some(c_ref) = cls
            && self
                .namespace_friend_class_
                .get()
                .is_some_and(|friend| ptr::eq(c_ref, friend))
        {
            cls = None;
        }
        let base = self.decltype_words_.len();
        crate::compat::cpp_try!(
            self.decltype_words_
                .push_u64(space.map_or(0, |s| ptr::from_ref(s).addr() as u64))
        );
        crate::compat::cpp_try!(
            self.decltype_words_
                .push_u64(cls.map_or(0, |c| ptr::from_ref(c).addr() as u64) | u64::from(value))
        );
        crate::compat::cpp_try!(
            self.decltype_words_
                .push_u64(target.map_or(0, |t| ptr::from_ref(t.canonical_type()).addr() as u64))
        );
        if in_body {
            return Ok(false);
        }
        let enclosing = self.keyed_dependent_.get();
        self.keyed_dependent_.set(false);
        let keyed = crate::compat::cpp_try!(self.decltype_words(Some(operand), scope, trait_arg));
        self.decltype_words_
            .bitor_at(base, u64::from(self.keyed_dependent_.get()));
        self.keyed_dependent_.set(enclosing);
        Ok(keyed)
    }
    #[inline(never)]
    pub(in super::super) fn name_words(
        &self,
        name: &'a Name,
        scope: ArenaNode<'a, Scope>,
        resolve: bool,
        mut constant: Option<&mut Constant<'a>>,
        call: Option<&'a CallExpr>,
    ) -> Result<bool, AnalyzerFailure> {
        use super::super::entity_records_h::EnumeratorEntity;
        let scope_ref = scope.as_ref();
        let name_start = self.decltype_words_.len();
        let components = name.components.as_slice();
        let last_component = name.last_component();
        let mut concept_entity: Option<GraphRef<'a, Entity>> = None;
        if self.constraint_keying_.get()
            && resolve
            && last_component.kind == NameComponentKind::Identifier
        {
            let found =
                crate::compat::cpp_try!(self.lookup_name(name, scope, LookupFilter::Ordinary));
            if let Some(binding) = found.binding
                && !found.ambiguous
                && binding.kind == BindingKind::Concept
            {
                concept_entity = binding.as_ref().entity.handle();
            }
        }
        crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(
            kWordName,
            if concept_entity.is_none() {
                ((components.len() as u32).wrapping_shl(1) | u32::from(name.global)) as u64
            } else {
                2
            }
        )));
        let mut pending: Option<ArenaNode<'a, FunctionEntity>> = None;
        let mut pending_at = 0usize;
        let mut last_arg_types = TypeList::new();
        let mut qualifier_arguments = 0usize;
        let mut dependent_arguments = false;
        let first = if concept_entity.is_none() {
            0
        } else {
            components.len() - 1
        };
        for (offset, c) in components[first..].iter().enumerate() {
            let i = first + offset;
            if let Some(concept) = concept_entity {
                crate::compat::cpp_try!(self.decltype_words_.push_u64(kWordEntity));
                crate::compat::cpp_try!(self.decltype_words_.push_p1(Some(concept)));
            } else if c.kind == NameComponentKind::Operator {
                crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(
                    kWordName,
                    (c.op.0 as u64) << 1 | u64::from(c.array_form),
                )));
            } else if c.kind != NameComponentKind::Identifier {
                return Ok(false);
            } else if !resolve || i != 0 || name.global {
                crate::compat::cpp_try!(self.decltype_words_.push_p2(c.identifier()));
            } else {
                let ident = c.identifier().must();
                let found = if let Some(call) = call
                    && call.base_.adl_only.get()
                {
                    LookupResult::default()
                } else {
                    crate::compat::cpp_try!(self.names_.unqualified(
                        scope_ref,
                        ident,
                        if name.qualified() {
                            LookupFilter::Prefix
                        } else {
                            LookupFilter::Ordinary
                        },
                    ))
                };
                if let Some(call) = call
                    && !call.base_.adl_only.get()
                    && !found.found()
                    && self.template_depth_.get() != 0
                    && crate::compat::cpp_try!(self.dependent_arguments_ref(call, scope))
                {
                    call.base_.adl_only.set(true);
                }
                if found.ambiguous
                    || found.binding.is_some_and(|binding| {
                        binding.kind == BindingKind::Parameter && binding.r#type.is_null()
                    })
                {
                    return Ok(false);
                }
                let binding = found.binding;
                if let Some(out) = constant.as_deref_mut()
                    && let Some(binding) = binding
                    && binding.kind == BindingKind::Enumerator
                    && components.len() == 1
                    && !c.has_arguments
                    && let Some(enumerator) = binding.as_ref().entity.get_as::<EnumeratorEntity>()
                    && enumerator.enumeration.is_null()
                    && enumerator.argument.is_null()
                {
                    *out = enumerator.value.get();
                    return Ok(true);
                }
                crate::compat::cpp_try!(self.resolved_name_words(
                    c,
                    ident,
                    found,
                    scope,
                    call,
                    (&mut pending, &mut pending_at)
                ));
            }
            if !c.has_arguments {
                continue;
            }
            if i.wrapping_add(2) == components.len() && call.is_none() {
                qualifier_arguments = self.decltype_words_.len();
            }
            crate::compat::cpp_try!(
                self.decltype_words_
                    .push_u64(Word(kWordArguments, c.arguments.len() as u64))
            );
            last_arg_types.truncate(0);
            dependent_arguments = false;
            let resolving = (i == 0 && pending.is_some())
                || (i.wrapping_add(1) == components.len()
                    && resolve
                    && name.qualified()
                    && self.semantic());
            for argument in c.arguments.as_slice() {
                let mut expansion = false;
                let plain = Self::PlainTemplateName(argument, &mut expansion);
                let templ = if let Some(plain) = plain {
                    crate::compat::cpp_try!(self.template_name_argument(plain.get(), scope, false))
                } else {
                    None
                };
                let mut ty = if let Some(templ) = templ {
                    Some(
                        (if expansion {
                            crate::compat::cpp_try!(self.types_.expansion(templ))
                        } else {
                            templ
                        })
                        .canonical_type(),
                    )
                } else {
                    None
                };
                if ty.is_none() && argument.pack && !self.constraint_keying_.get() {
                    return Ok(false);
                }
                if ty.is_none() && argument.r#type.is_null() {
                    let Some(value) = crate::compat::cpp_try!(
                        self.template_argument(argument, scope, c.location, None, false)
                    ) else {
                        return Ok(false);
                    };
                    if self.failed() {
                        return Ok(false);
                    }
                    ty = Some(value.canonical_type());
                }
                let ty = match ty {
                    Some(ty) => ty,
                    None => {
                        let Some(ty) = crate::compat::cpp_try!(
                            self.type_id(argument.r#type.get().must().get(), scope,)
                        ) else {
                            return Ok(false);
                        };
                        ty.canonical_type()
                    }
                };
                crate::compat::cpp_try!(self.decltype_words_.push_p0(Some(ty)));
                if resolving || !self.keyed_dependent_.get() {
                    let dependent = self.dependent_type(ty);
                    self.keyed_dependent_
                        .set(self.keyed_dependent_.get() || dependent);
                    dependent_arguments = dependent_arguments || dependent;
                }
                if resolving && !dependent_arguments {
                    crate::compat::cpp_try!(last_arg_types.push(Some(ty)));
                }
            }
            if i == 0
                && let Some(pending_fn) = pending
                && !dependent_arguments
            {
                let resolved = crate::compat::cpp_try!(self.resolved_specialization(
                    pending_fn,
                    last_arg_types.as_slice(),
                    c.location,
                ));
                if let Some(resolved) = resolved {
                    self.decltype_words_
                        .set_at(pending_at, TypedKeyWord::Word(Word(kWordFunction, 1)));
                    self.decltype_words_.set_at(
                        pending_at + 1,
                        TypedKeyWord::P1(Some(resolved.as_graph_ref().upcast())),
                    );
                }
            }
        }
        Ok(concept_entity.is_some()
            || !resolve
            || !name.qualified()
            || crate::compat::cpp_try!(self.resolution_words(
                name,
                scope,
                if last_component.has_arguments {
                    Some(last_arg_types.as_slice())
                } else {
                    None
                },
                dependent_arguments,
                name_start,
                qualifier_arguments,
            )))
    }

    fn resolved_name_words(
        &self,
        c: &'a super::super::ast_names_h::NameComponent,
        ident: &'a Identifier,
        found: LookupResult<'a>,
        scope: ArenaNode<'a, Scope>,
        call: Option<&'a CallExpr>,
        (pending, pending_at): (&mut Option<ArenaNode<'a, FunctionEntity>>, &mut usize),
    ) -> Result<(), AnalyzerFailure> {
        let binding = found.binding;
        if found.found()
            && let Some(this_type) = self.body_this_type()
            && NonStaticMember(&found)
        {
            crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordThis, 1)));
            crate::compat::cpp_try!(
                self.decltype_words_
                    .push_p0(Some(this_type.canonical_type()))
            );
            self.keyed_dependent_
                .set(self.keyed_dependent_.get() || self.dependent_type(this_type));
        }
        let function_call =
            binding.is_some_and(|binding| call.is_some() && binding.kind == BindingKind::Function);
        let dependent_callee = if let Some(call) = call
            && function_call
        {
            crate::compat::cpp_try!(self.dependent_arguments_ref(call, scope))
        } else {
            false
        };
        let mut resolved: Option<ArenaNode<'a, FunctionEntity>> = None;
        let only = if function_call
            && self.semantic()
            && !(self.body_this_type().is_some() && NonStaticMember(&found))
        {
            Self::SoleFunctionNode(&found)
        } else {
            None
        };
        if let Some(only) = only {
            if !c.has_arguments
                && !only.templated.get()
                && (!dependent_callee
                    || only
                        .base
                        .owner
                        .get()
                        .is_some_and(|owner| owner.kind == ScopeKind::Class))
            {
                resolved = Some(only);
            } else if c.has_arguments && !dependent_callee && only.templated.get() {
                *pending = Some(only);
                *pending_at = self.decltype_words_.len();
            }
        }
        if dependent_callee {
            self.keyed_dependent_.set(true);
            self.keyed_callee_lookup_.set(
                self.keyed_callee_lookup_.get()
                    || (!self.equivalence_keying_.get() && resolved.is_none()),
            );
        }
        self.keyed_callee_.set(
            self.keyed_callee_.get() || dependent_callee || (!found.found() && call.is_some()),
        );
        if let Some(resolved_fn) = resolved {
            crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordFunction, 1)));
            crate::compat::cpp_try!(
                self.decltype_words_
                    .push_p1(Some(resolved_fn.as_graph_ref().upcast()))
            );
        } else if binding.is_none() || (dependent_callee && self.equivalence_keying_.get()) {
            crate::compat::cpp_try!(self.decltype_words_.push_u64(kWordFreeName));
            crate::compat::cpp_try!(self.decltype_words_.push_p2(Some(ident)));
            self.keyed_dependent_.set(true);
        } else if let Some(binding) = binding
            && binding.kind == BindingKind::Parameter
            && PrototypeScope(binding.entity.get().and_then(|e| e.owner.get()))
        {
            let word = crate::compat::cpp_try!(
                self.parameter_word(binding.as_ref(), Some(scope.as_ref()))
            );
            crate::compat::cpp_try!(self.decltype_words_.push_u64(word));
            self.note_named_parameter(word);
            let binding_ty = binding.as_ref().r#type.get().must();
            crate::compat::cpp_try!(
                self.decltype_words_
                    .push_p0(Some(binding_ty.canonical_type()))
            );
            self.keyed_dependent_
                .set(self.keyed_dependent_.get() || self.dependent_type(binding_ty));
        } else if let Some(binding) = binding
            && let Some(entity) = binding.as_ref().entity.get()
            && (binding.kind != BindingKind::TypeAlias
                || entity.kind() != EntityKind::TemplateParameter)
        {
            let binding_ref = binding.as_ref();
            let entity_ref: Option<GraphRef<'a, Entity>> =
                if let Some(param) = binding_ref.entity.get_as::<TemplateParameterEntity>() {
                    self.keyed_dependent_.set(true);
                    param.canonical.handle().map(GraphRef::upcast)
                } else {
                    binding_ref.entity.handle()
                };
            crate::compat::cpp_try!(self.decltype_words_.push_u64(kWordEntity));
            crate::compat::cpp_try!(self.decltype_words_.push_p1(entity_ref));
        } else {
            let binding = binding.must();
            let ty = crate::compat::cpp_try!(self.binding_type(binding.as_ref(), c.location))
                .must()
                .canonical_type();
            crate::compat::cpp_try!(self.decltype_words_.push_u64(kWordType));
            crate::compat::cpp_try!(self.decltype_words_.push_p0(Some(ty)));
            self.keyed_dependent_
                .set(self.keyed_dependent_.get() || self.dependent_type(ty));
        }

        Ok(())
    }

    pub(in super::super) fn resolution_words(
        &self,
        name: &'a Name,
        scope: ArenaNode<'a, Scope>,
        last_arguments: Option<&[Option<&'a Type>]>,
        dependent_arguments: bool,
        name_start: usize,
        qualifier_arguments: usize,
    ) -> Result<bool, AnalyzerFailure> {
        use super::super::template_records_h::IsDependentMember;
        let last_component = name.last_component();
        if last_component.kind != NameComponentKind::Identifier {
            crate::compat::cpp_try!(self.decltype_words_.push_u64(kWordAbsent));
            return Ok(true);
        }
        let saved = self.last_prefix_.get();
        let found = crate::compat::cpp_try!(self.lookup_name(name, scope, LookupFilter::Ordinary));
        let prefix = self.last_prefix_.get();
        self.last_prefix_.set(saved);
        if self.failed() {
            return Ok(false);
        }
        if let Some(dependent) = prefix.dependent {
            let canonical = dependent.canonical_type();
            crate::compat::cpp_try!(self.qualified_name_words(
                name,
                canonical,
                name_start,
                qualifier_arguments,
            ));
            crate::compat::cpp_try!(self.decltype_words_.push_u64(kWordType));
            crate::compat::cpp_try!(self.decltype_words_.push_p0(Some(canonical)));
            self.keyed_dependent_.set(true);
        } else if found
            .binding
            .is_none_or(|binding| binding.entity.is_null() || IsDependentMember(binding.as_ref()))
        {
            crate::compat::cpp_try!(self.decltype_words_.push_u64(kWordAbsent));
            self.keyed_dependent_.set(
                self.keyed_dependent_.get()
                    || found
                        .binding
                        .is_some_and(|binding| IsDependentMember(binding.as_ref())),
            );
        } else if let Some(binding) = found.binding
            && binding.kind == BindingKind::Function
        {
            let set = found.functions;
            let function_entity = if let Some(set) = set {
                set.as_ref().binding.get().must().entity.handle().must()
            } else {
                binding.as_ref().entity.handle().must()
            };
            let function = function_entity.downcast::<FunctionEntity>().must().get();
            if set.is_none_or(|set| set.next.is_null())
                && !last_component.has_arguments
                && !function.templated.get()
            {
                crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordFunction, 1)));
                crate::compat::cpp_try!(self.decltype_words_.push_p1(Some(function_entity)));
            } else {
                let resolved = if self.semantic()
                    && let Some(args) = last_arguments
                    && !dependent_arguments
                    && let Some(sole) = Self::SoleFunctionNode(&found)
                    && sole.templated.get()
                {
                    crate::compat::cpp_try!(self.resolved_specialization(
                        sole,
                        args,
                        last_component.location,
                    ))
                } else {
                    None
                };
                if let Some(resolved) = resolved {
                    crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordFunction, 1)));
                    crate::compat::cpp_try!(
                        self.decltype_words_
                            .push_p1(Some(resolved.as_graph_ref().upcast()))
                    );
                } else {
                    crate::compat::cpp_try!(self.decltype_words_.push_u64(Word(kWordFunction, 0)));
                }
            }
        } else {
            let binding = found.binding.must();
            crate::compat::cpp_try!(self.decltype_words_.push_u64(kWordEntity));
            crate::compat::cpp_try!(
                self.decltype_words_
                    .push_p1(binding.as_ref().entity.handle())
            );
        }
        Ok(true)
    }
    pub(in super::super) fn resolved_specialization(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        arguments: &[Option<&'a Type>],
        location: u32,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let Some(head) = function.as_ref().templ.get().and_then(|t| t.head.get()) else {
            return Ok(None);
        };
        let mut converted = TypeList::new();
        if !crate::compat::cpp_try!(self.match_template_arguments(
            head,
            arguments,
            &mut converted,
            false,
            location,
            true,
        )) || converted.len() != head.parameter_count() as usize
        {
            return Ok(None);
        }
        if converted.as_slice().iter().any(Option::is_none) {
            return Ok(None);
        }
        self.deduced_specialization(function, &mut converted, None)
    }
    #[inline(never)]
    pub(in super::super) fn dependent_expression(
        &self,
        operand: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
        value: bool,
        (target, fixed): (Option<&'a Type>, bool),
        evaluation_target: Option<&'a Type>,
        unknown: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let scope_ref = scope.as_ref();
        let qualified = QualifiedNameFrame::new(&self.qualified_names_);
        let uses = self.names_.dependent_uses();
        let values = self.names_.value_parameter_uses();
        if self.template_depth_.get() != 0 {
            crate::compat::cpp_try!(self.expression_walk(Some(operand), scope, !value));
        }
        let named_dependent =
            self.names_.dependent_uses() != uses || self.names_.value_parameter_uses() != values;
        let base = self.decltype_words_.len();
        let enclosing_sizeof = self.keyed_sizeof_pack_.get();
        self.keyed_sizeof_pack_.set(false);
        let mut trait_arg = None;
        let (keyed, named) = self.named_parameters_.with_frame_out(0u64, || {
            self.placeholder_words(
                operand,
                scope,
                Some(
                    self.placeholder_home_
                        .get()
                        .map_or(scope_ref, ArenaNode::as_ref),
                ),
                value,
                target,
                Some(&mut trait_arg),
            )
        });
        let keyed = crate::compat::cpp_try!(keyed);
        let sizeof_packs = self.keyed_sizeof_pack_.get() || !keyed;
        self.keyed_sizeof_pack_
            .set(enclosing_sizeof || sizeof_packs);
        let callee_lookup = self.keyed_callee_lookup_.get();
        let callee = self.keyed_callee_.get();
        self.keyed_callee_lookup_.set(false);
        self.keyed_callee_.set(false);
        let mut bare = operand;
        while let Some(paren) = bare.downcast::<ParenExpr>() {
            bare = paren.get().inner.get();
        }
        let mut independent = false;
        if fixed && value && !keyed {
            independent = !named_dependent
                && !crate::compat::cpp_try!(self.type_dependent(Some(operand), scope));
        } else if fixed && !value && (!keyed || (self.decltype_words_.at_u64(base) & 1) == 0) {
            let precise = self.precise_dependence_.get();
            self.precise_dependence_.set(precise || !keyed);
            independent = (keyed
                || !crate::compat::cpp_try!(self.instantiation_dependent(
                    Some(operand),
                    scope_ref,
                    false
                )))
                && !crate::compat::cpp_try!(self.type_dependent(Some(operand), scope));
            self.precise_dependence_.set(precise);
        }
        if independent && (!value || target.is_none_or(|t| !self.dependent_type(t))) {
            let depth = self.template_depth_.get();
            let armed = !value && depth != 0;
            let saved_probe = self.fixed_access_probe_.get();
            let saved_probe_depth = self.fixed_access_depth_.get();
            if armed {
                self.fixed_access_probe_.set(Some(false));
                self.fixed_access_depth_
                    .set(self.instantiation_depth_.get());
            }
            self.template_depth_.set(0);
            let ty = if value {
                self.template_value(operand, scope, evaluation_target.or(target), unknown)
            } else {
                self.decltype_type(Some(operand), Some(scope))
            };
            // On a propagated error retire the probe before returning.
            if ty.is_ok() {
                self.template_depth_.set(depth);
            }
            let access_dependent = if armed {
                let hit = self.fixed_access_probe_.get().unwrap_or(false);
                self.fixed_access_probe_.set(saved_probe);
                self.fixed_access_depth_.set(saved_probe_depth);
                hit
            } else {
                false
            };
            let ty = crate::compat::cpp_try!(ty);
            if !access_dependent {
                self.decltype_words_.truncate(base);
                self.named_parameters_.bitor_top(named);
                return Ok(ty);
            }
            if saved_probe.is_some() {
                self.fixed_access_probe_.set(Some(true));
            }
        }
        if keyed
            && !value
            && (self.decltype_words_.at_u64(base) & 1) == 0
            && let Some(builtin_trait) = bare.downcast::<BuiltinTraitExpr>()
            && IsGnuTypeTransform(builtin_trait.r#trait)
            && self.decltype_words_.len() - base == (kPlaceholderKeyPrefix + 2) as usize
        {
            let ty = trait_arg.must();
            self.decltype_words_.truncate(base);
            self.named_parameters_.bitor_top(named);
            return self.trait_type(builtin_trait.r#trait, ty, bare.location);
        }
        if fixed && !value && !self.class_instantiations_.is_empty() {
            let saved_probe = self.fixed_access_probe_.get();
            let saved_probe_depth = self.fixed_access_depth_.get();
            self.fixed_access_probe_.set(Some(false));
            self.fixed_access_depth_
                .set(self.instantiation_depth_.get());
            let checked = self.check_fixed_operands(Some(operand), scope, 0);
            let access_dependent = self.fixed_access_probe_.get().unwrap_or(false);
            self.fixed_access_probe_.set(saved_probe);
            self.fixed_access_depth_.set(saved_probe_depth);
            crate::compat::cpp_try!(checked);
            if saved_probe.is_some() && access_dependent {
                self.fixed_access_probe_.set(Some(true));
            }
        }
        let mut alias: Option<DecltypeKey<'a>> = None;
        let mut representative: Option<ArenaNode<'a, TemplateParameterEntity>> = None;
        if keyed {
            let mut found = self
                .decltype_placeholders_
                .find_typed_key_tail(&self.decltype_words_, base);
            if found.is_none() && self.qualified_names_.len() != qualified.first {
                found = crate::compat::cpp_try!(self.qualified_placeholder(
                    base,
                    self.decltype_words_.len(),
                    qualified.first,
                    &mut alias,
                ));
                if let Some(found) = found {
                    let kept = crate::compat::cpp_try!(
                        self.decltype_words_
                            .alloc_tail_typed_prefixed(base, self.arena_)
                    );
                    crate::compat::cpp_try!(self.decltype_placeholders_.insert(&kept, &found));
                }
            }
            let mut framed = false;
            let mut parents = Some(scope_ref);
            while let Some(found_node) = found
                && !found_node.as_ref().pending.is_null()
            {
                let Some(parent) = parents else {
                    break;
                };
                framed = framed
                    || (parent.kind == ScopeKind::TemplateParameters
                        && !Scope::dumped(parent)
                        && parent.lists.get() == 0);
                parents = parent.parent.get();
            }
            if let Some(found_node) = found
                && !found_node.as_ref().pending.is_null()
                && !framed
            {
                representative = Some(found_node);
                found = None;
            }
            if let Some(found) = found {
                let found_ref = found.as_ref();
                self.decltype_words_.truncate(base);
                self.keyed_sizeof_pack_
                    .set(enclosing_sizeof || found_ref.sizeof_packs.get());
                self.named_parameters_.bitor_top(
                    if found_ref.named_parameters.get() & kNamedParametersKnown != 0 {
                        found_ref.named_parameters.get() & !kNamedParametersKnown
                    } else {
                        kNamedParametersKnown
                    },
                );
                return Ok(found_ref.base.r#type.get());
            }
        }
        self.define_expression_placeholder(
            operand,
            scope,
            value,
            target,
            fixed,
            PlaceholderKeyState {
                base,
                keyed,
                named,
                callee,
                callee_lookup,
                enclosing_sizeof,
                sizeof_packs,
                representative,
                alias,
            },
        )
    }

    fn define_expression_placeholder(
        &self,
        operand: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
        value: bool,
        target: Option<&'a Type>,
        fixed: bool,
        key: PlaceholderKeyState<'a>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let scope_ref = scope.as_ref();
        let PlaceholderKeyState {
            base,
            keyed,
            named,
            callee,
            callee_lookup,
            enclosing_sizeof,
            sizeof_packs,
            representative,
            alias,
        } = key;
        self.named_parameters_
            .bitor_top(if keyed { named } else { kNamedParametersKnown });
        let entity = match representative {
            Some(rep) => rep,
            None => {
                let created =
                    crate::compat::cpp_try!(self.new_entity_node::<TemplateParameterEntity>(
                        EntityKind::TemplateParameter,
                        if value {
                            self.value_key_.get()
                        } else {
                            self.decltype_key_.get()
                        },
                        None,
                        None,
                    ));
                self.placeholders_made_
                    .set(self.placeholders_made_.get().wrapping_add(1));
                created
            }
        };
        let placeholder = entity.as_ref();
        placeholder.pending.clear();
        placeholder.non_type.set(value);
        entity.set_same_link(|e| &e.canonical, Some(entity));
        entity.set_link_ref(|e| &e.value_type, target);
        placeholder.ordinal.set(self.definition_point());
        entity.set_link_ref(|e| &e.this_type, self.body_this_type());
        entity.set_link_node(|e| &e.expression, Some(operand));
        entity.set_same_link(|e| &e.expression_scope, Some(scope));
        placeholder.head_depth.set(Self::HeadDepth(Some(scope_ref)));
        let mut nested_packs = None;
        let mut function_pack = false;
        let packs = crate::compat::cpp_try!(self.expression_packs(
            Some(operand),
            scope_ref,
            Some(&mut nested_packs),
            Some(&mut function_pack),
        ));
        entity.set_link_ref(|e| &e.packs, packs);
        entity.set_link_ref(|e| &e.nested_packs, nested_packs);
        placeholder
            .sizeof_packs
            .set(sizeof_packs || nested_packs.is_some() || function_pack);
        self.keyed_sizeof_pack_
            .set(enclosing_sizeof || placeholder.sizeof_packs.get());
        placeholder
            .friend_keyed
            .set(self.namespace_friend_class_.get().is_some());
        placeholder.fixed.set(
            value
                && fixed
                && keyed
                && (self.decltype_words_.at_u64(base) & 1) == 0
                && !crate::compat::cpp_try!(self.type_dependent(Some(operand), scope))
                && target.is_none_or(|t| !self.dependent_type(t)),
        );
        let mut inner = operand;
        while let Some(paren) = inner.downcast::<ParenExpr>() {
            inner = paren.get().inner.get();
        }
        // Kind Id exactly, as the C++ tests (a concept-id shares the record).
        let name = if inner.kind == ExprKind::Id {
            inner
                .downcast::<IdExpr>()
                .and_then(|id| id.get().name.get())
        } else {
            None
        };
        if let Some(name) = name
            && !name.qualified()
            && !name.last_component().has_arguments
            && name.last_component().kind == NameComponentKind::Identifier
        {
            let found = crate::compat::cpp_try!(self.names_.unqualified(
                scope_ref,
                name.last_component().identifier().must(),
                LookupFilter::Ordinary,
            ));
            if let Some(binding) = found.binding
                && binding.kind == BindingKind::TemplateValue
            {
                let parameter = binding
                    .as_ref()
                    .entity
                    .get_as::<TemplateParameterEntity>()
                    .must();
                entity.set_link_ref(|e| &e.named, parameter.canonical.get());
            }
        }
        let ty = crate::compat::cpp_try!(
            self.types_
                .named(TypeKind::TemplateParameter, entity.upcast())
        );
        entity.set_link_ref(|e| &e.base.r#type, Some(ty));
        if keyed {
            placeholder
                .named_parameters
                .set(if named & kNamedParametersKnown != 0 {
                    0
                } else {
                    named | kNamedParametersKnown
                });
            let kept = crate::compat::cpp_try!(
                self.decltype_words_
                    .alloc_tail_typed_prefixed(base, self.arena_)
            );
            entity.set_typed_key_prefixed(|e| &e.key, Some(kept));
            crate::compat::cpp_try!(self.decltype_placeholders_.insert(&kept, &entity));
            if let Some(alias) = alias {
                crate::compat::cpp_try!(self.decltype_placeholders_.insert(&alias, &entity));
            }
            if callee {
                crate::compat::cpp_try!(self.equivalent_representative(
                    entity,
                    operand,
                    scope,
                    value,
                    target,
                    callee_lookup,
                ));
            }
        }
        self.decltype_words_.truncate(base);
        Ok(placeholder.base.r#type.get())
    }
}
