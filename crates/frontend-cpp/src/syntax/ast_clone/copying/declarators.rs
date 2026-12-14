use super::*;
impl<'out, 'exp, 'ident: 'out, E: CloneThrown> Cloner<'_, 'out, 'exp, 'ident, E> {
    #[inline(never)]
    pub(super) fn specifiers<'src: 'ident>(
        &mut self,
        list: ArenaSlice<'src, DeclSpecifier>,
        start: usize,
    ) -> Result<ArenaSlice<'out, DeclSpecifier>, CloneFailure<E>> {
        #[cold]
        #[inline(never)]
        fn alloc_out<'o, 'src: 'out, 'out>(
            out: &'o mut Option<DraftSlice<'out, DeclSpecifier>>,
            arena: &mut DiscardArena<'out>,
            slice: &'src [DeclSpecifier],
        ) -> Result<&'o mut DraftSlice<'out, DeclSpecifier>, BadAlloc> {
            Ok(out.insert(arena.alloc_copied_slice(slice)?))
        }
        #[inline(always)]
        fn ensure_out<'o, 'src: 'out, 'out>(
            out: &'o mut Option<DraftSlice<'out, DeclSpecifier>>,
            arena: &mut DiscardArena<'out>,
            slice: &'src [DeclSpecifier],
            i: usize,
        ) -> Result<Option<&'o mut DraftVal<'out, DeclSpecifier>>, BadAlloc> {
            let draft = match out {
                Some(s) => s,
                None => alloc_out(out, arena, slice)?,
            };
            Ok(draft.as_mut_slice().get_mut(i))
        }
        let mut out: Option<DraftSlice<'out, DeclSpecifier>> = None;
        let slice = list.as_slice();
        for (i, input) in slice.iter().enumerate().skip(start) {
            match input.kind {
                DeclSpecKind::Keyword => {
                    let Some(expr) = input.operand() else {
                        continue;
                    };
                    let operand = crate::compat::cpp_try!(self.expr(Some(expr)));
                    if operand.map_or(ptr::null_mut(), Node::as_ptr) != expr.as_ptr()
                        && let Some(slot) =
                            crate::compat::cpp_try!(ensure_out(&mut out, self.arena, slice, i))
                    {
                        slot.set_tagged_n2(|s| &s.head, operand);
                    }
                }
                DeclSpecKind::Name | DeclSpecKind::ConstrainedAuto | DeclSpecKind::Elaborated => {
                    let Some(src_name) = input.name() else {
                        continue;
                    };
                    let name = crate::compat::cpp_try!(self.opt_name(Some(src_name), true));
                    if name.map_or(ptr::null_mut(), RefNode::as_ptr) != src_name.as_ptr()
                        && let Some(slot) =
                            crate::compat::cpp_try!(ensure_out(&mut out, self.arena, slice, i))
                    {
                        slot.set_tagged_r1(|s| &s.head, name);
                    }
                }
                DeclSpecKind::Decltype | DeclSpecKind::Vector => {
                    let operand = crate::compat::cpp_try!(self.opt_expr(input.operand()));
                    if let Some(slot) =
                        crate::compat::cpp_try!(ensure_out(&mut out, self.arena, slice, i))
                    {
                        slot.set_tagged_n2(|s| &s.head, operand);
                    }
                }
                DeclSpecKind::Class => {
                    let class_spec =
                        crate::compat::cpp_try!(self.class_specifier(input.class_specifier()));
                    if let Some(slot) =
                        crate::compat::cpp_try!(ensure_out(&mut out, self.arena, slice, i))
                    {
                        slot.set_tagged_r3(|s| &s.head, class_spec);
                    }
                }
                DeclSpecKind::Enum => {
                    let Some(src_enum) = input.enum_specifier() else {
                        continue;
                    };
                    let enum_spec = crate::compat::cpp_try!(self.enum_specifier(Some(src_enum)));
                    if enum_spec.map_or(ptr::null_mut(), RefNode::as_ptr) != src_enum.as_ptr()
                        && let Some(slot) =
                            crate::compat::cpp_try!(ensure_out(&mut out, self.arena, slice, i))
                    {
                        slot.set_tagged_r4(|s| &s.head, enum_spec);
                    }
                }
                _ => {}
            }
        }
        Ok(match out {
            None => list,
            Some(slice) => slice.publish(),
        })
    }
    pub(super) fn expand_attribute_chain<'src: 'ident>(
        &mut self,
        list_node: RefNode<'src, Attribute>,
        packs: &[&'ident Identifier],
        index: u32,
        count: u32,
        next: Option<RefNode<'out, Attribute>>,
    ) -> Result<Option<RefNode<'out, Attribute>>, CloneFailure<E>> {
        if index == count {
            return Ok(next);
        }
        let list = list_node.get();
        crate::compat::cpp_try!(self.rename_to(packs, index));
        let mut item = crate::compat::cpp_try!(self.arena.copy_ref(list_node));
        let ty = crate::compat::cpp_try!(self.opt_type_id(list.r#type()));
        let expr = crate::compat::cpp_try!(self.expr(list.expression.get()));
        item.update_tagged_head(|a| &a.head, |h| h.pack = false);
        item.set_child(|a| &a.expression, expr);
        item.set_tagged_r1(|a| &a.head, ty);
        let tail = crate::compat::cpp_try!(self.expand_attribute_chain(
            list_node,
            packs,
            index + 1,
            count,
            next
        ));
        item.set_ref_cell(|a| &a.next, tail);
        Ok(Some(item.publish_ref()))
    }
    #[inline(never)]
    pub(in super::super) fn attribute_list<'src: 'ident>(
        &mut self,
        list_node: RefNode<'src, Attribute>,
    ) -> Result<Option<RefNode<'out, Attribute>>, CloneFailure<E>> {
        let list = list_node.get();
        let next = crate::compat::cpp_try!(self.attributes(list.next.get()));
        if list.pack && self.state.expander_.is_some() {
            let mut packs = Vec::new();
            let count = crate::compat::cpp_try!(self.pattern_packs(
                PatternWalk::Attribute(list),
                &mut packs,
                list.location,
            ));
            if count >= 0 {
                let mut saved = Vec::new();
                std::mem::swap(&mut saved, &mut self.state.renames_);
                let first = crate::compat::cpp_try!(self.expand_attribute_chain(
                    list_node,
                    &packs,
                    0,
                    count as u32,
                    next
                ));
                std::mem::swap(&mut self.state.renames_, &mut saved);
                return Ok(first);
            }
        }
        let ty = if list.kind == AttributeKind::Mode {
            None
        } else {
            crate::compat::cpp_try!(self.opt_type_id(list.r#type()))
        };
        if next.map_or(ptr::null_mut(), RefNode::as_ptr) == list.next.ptr()
            && (list.kind == AttributeKind::Mode
                || ty.map_or(ptr::null_mut(), RefNode::as_ptr) == list.type_ptr())
            && list.expression.is_null()
        {
            return Ok(Some(list_node));
        }
        let mut result = crate::compat::cpp_try!(self.arena.copy_ref(list_node));
        result.set_ref_cell(|a| &a.next, next);
        if list.kind != AttributeKind::Mode {
            result.set_tagged_r1(|a| &a.head, ty);
        }
        let expr = crate::compat::cpp_try!(self.expr(list.expression.get()));
        result.set_child(|a| &a.expression, expr);
        Ok(Some(result.publish_ref()))
    }
    #[inline(never)]
    pub(super) fn finish_type_id_draft<'src: 'ident>(
        &mut self,
        ty_node: RefNode<'src, TypeId>,
        specifiers: ArenaSlice<'out, DeclSpecifier>,
        declarator: Option<RefNode<'out, Declarator>>,
    ) -> Result<DraftNode<'out, TypeId>, CloneFailure<E>> {
        let mut result = crate::compat::cpp_try!(self.arena.copy_ref(ty_node));
        result.set_list_cell(|t| &t.specifiers, specifiers);
        result.set_ref(|t| &t.declarator, declarator);
        Ok(result)
    }
    pub(super) fn type_id_draft<'src: 'ident>(
        &mut self,
        ty: Option<RefNode<'src, TypeId>>,
    ) -> Result<Option<ClonedTypeId<'src, 'out>>, CloneFailure<E>> {
        let Some(ty_node) = ty else {
            return Ok(None);
        };
        let ty = ty_node.get();
        let specifiers = crate::compat::cpp_try!(self.opt_specifiers(ty.specifiers.view()));
        let declarator = match ty.declarator.get() {
            None => None,
            Some(d_node) if is_plain_abstract_declarator(d_node.get()) => Some(d_node),
            Some(d_node) => crate::compat::cpp_try!(self.declarator(Some(d_node))),
        };
        if specifiers.as_ptr() == ty.specifiers.as_ptr()
            && declarator.map_or(ptr::null_mut(), RefNode::as_ptr) == ty.declarator.ptr()
        {
            return Ok(Some(ClonedTypeId {
                node: EitherRef::Shared(ty_node),
                declarator,
            }));
        }
        let result =
            crate::compat::cpp_try!(self.finish_type_id_draft(ty_node, specifiers, declarator));
        Ok(Some(ClonedTypeId {
            node: EitherRef::Owned(result),
            declarator,
        }))
    }
    #[inline(always)]
    pub(in super::super) fn opt_type_id<'src: 'ident>(
        &mut self,
        ty: Option<RefNode<'src, TypeId>>,
    ) -> Result<Option<RefNode<'out, TypeId>>, CloneFailure<E>> {
        match ty {
            Some(ty_node) => self.type_id(Some(ty_node)),
            None => Ok(None),
        }
    }
    #[inline(never)]
    pub(in super::super) fn type_id<'src: 'ident>(
        &mut self,
        ty: Option<RefNode<'src, TypeId>>,
    ) -> Result<Option<RefNode<'out, TypeId>>, CloneFailure<E>> {
        let Some(ty_node) = ty else {
            return Ok(None);
        };
        let ty = ty_node.get();
        let specifiers = crate::compat::cpp_try!(self.opt_specifiers(ty.specifiers.view()));
        let declarator = match ty.declarator.get() {
            None => None,
            Some(d_node) if is_plain_abstract_declarator(d_node.get()) => Some(d_node),
            Some(d_node) => crate::compat::cpp_try!(self.declarator(Some(d_node))),
        };
        if specifiers.as_ptr() == ty.specifiers.as_ptr()
            && declarator.map_or(ptr::null_mut(), RefNode::as_ptr) == ty.declarator.ptr()
        {
            return Ok(Some(ty_node));
        }
        let result =
            crate::compat::cpp_try!(self.finish_type_id_draft(ty_node, specifiers, declarator));
        Ok(Some(result.publish_ref()))
    }
    #[inline(never)]
    pub(super) fn finish_parameter<'src: 'ident>(
        &mut self,
        parameter_node: RefNode<'src, ParameterDeclaration>,
        specifiers: ArenaSlice<'out, DeclSpecifier>,
        declarator: Option<RefNode<'out, Declarator>>,
        default_argument: Option<RefNode<'out, Initializer>>,
    ) -> Result<Option<RefNode<'out, ParameterDeclaration>>, CloneFailure<E>> {
        let mut result = crate::compat::cpp_try!(self.arena.copy_ref(parameter_node));
        result.set_list_cell(|p| &p.specifiers, specifiers);
        result.set_ref_cell(|p| &p.declarator, declarator);
        result.set_ref(|p| &p.default_argument, default_argument);
        Ok(Some(result.publish_ref()))
    }
    #[inline(always)]
    pub(super) fn parameter_nonnull<'src: 'ident>(
        &mut self,
        parameter_node: RefNode<'src, ParameterDeclaration>,
    ) -> Result<Option<RefNode<'out, ParameterDeclaration>>, CloneFailure<E>> {
        // Packs in a callback's prototype belong to that prototype. Keep
        // them available while cloning the parameter, then leave only the
        // enclosing clause's own packs for its binding and arity consumers.
        let enclosing_packs = self.state.parameter_packs_.len();
        let parameter = parameter_node.get();
        let specifiers = crate::compat::cpp_try!(self.opt_specifiers(parameter.specifiers.view()));
        let declarator = match parameter.declarator.get() {
            None => None,
            Some(d_node) if self.is_plain_declarator(d_node.get()) => Some(d_node),
            Some(d_node) => crate::compat::cpp_try!(self.declarator(Some(d_node))),
        };
        let default_argument =
            crate::compat::cpp_try!(self.opt_initializer(parameter.default_argument.get()));
        self.state.parameter_packs_.truncate(enclosing_packs);
        if specifiers.as_ptr() == parameter.specifiers.as_ptr()
            && declarator.map_or(ptr::null_mut(), RefNode::as_ptr) == parameter.declarator.ptr()
            && default_argument.map_or(ptr::null_mut(), RefNode::as_ptr)
                == parameter.default_argument.ptr()
        {
            return Ok(Some(parameter_node));
        }
        self.finish_parameter(parameter_node, specifiers, declarator, default_argument)
    }
    #[inline(never)]
    pub(super) fn parameter<'src: 'ident>(
        &mut self,
        parameter: Option<RefNode<'src, ParameterDeclaration>>,
    ) -> Result<Option<RefNode<'out, ParameterDeclaration>>, CloneFailure<E>> {
        let Some(parameter_node) = parameter else {
            return Ok(None);
        };
        self.parameter_nonnull(parameter_node)
    }
    #[inline(always)]
    pub(in super::super) fn opt_parameter_clause<'src: 'ident>(
        &mut self,
        clause: Option<RefNode<'src, ParameterClause>>,
    ) -> Result<Option<RefNode<'out, ParameterClause>>, CloneFailure<E>> {
        match clause {
            Some(clause_node) => {
                if clause_node.get().parameters.empty() {
                    Ok(Some(clause_node))
                } else {
                    self.parameter_clause(Some(clause_node), None)
                }
            }
            None => Ok(None),
        }
    }
    #[cold]
    #[inline(never)]
    pub(super) fn collect_parameter_clause_packs<'src: 'ident>(
        &mut self,
        clause_node: RefNode<'src, ParameterClause>,
    ) -> Result<Option<RefNode<'out, ParameterClause>>, CloneFailure<E>> {
        let clause = clause_node.get();
        for entry in clause.parameters.iter() {
            let parameter = entry.get().must();
            let declarator = parameter.get().declarator.get();
            if declarator.is_some_and(|d| d.pack.get() != PackPosition::None) {
                crate::compat::cpp_try!(self.nested_expansion(|s| {
                    crate::compat::cpp_try!(s.parameter(Some(parameter)));
                    Ok(())
                }));
            } else {
                crate::compat::cpp_try!(self.parameter(Some(parameter)));
            }
        }
        Ok(Some(clause_node))
    }
    #[cold]
    #[inline(never)]
    pub(super) fn collect_parameter_shadow_idents<'src: 'ident>(
        &self,
        cloned_list: &[OptRef<ParameterDeclaration>],
        source_list: &'src [OptRef<ParameterDeclaration>],
        idents: &mut SmallList<OptIdentSlot<'ident>, 16>,
    ) -> Result<(), CloneFailure<E>> {
        for (cloned_entry, src_entry) in cloned_list.iter().zip(source_list.iter()) {
            if let (Some(cloned_p), Some(src_p)) = (cloned_entry.get(), src_entry.get())
                && cloned_p
                    .get()
                    .declarator
                    .get()
                    .is_none_or(|d| d.pack.get() == PackPosition::None)
                && let Some(cid) = declarator_unqualified_ident(cloned_p.get().declarator.get())
            {
                let src_id = declarator_unqualified_ident(src_p.get().declarator.get());
                let recovered = self.recover_ident(ptr::from_ref(cid), src_id);
                crate::compat::cpp_try!(idents.push(OptIdentSlot(recovered)));
            }
        }
        Ok(())
    }
    #[inline(never)]
    pub(super) fn finish_parameter_clause<'src: 'ident>(
        &mut self,
        clause_node: RefNode<'src, ParameterClause>,
        parameters: ArenaSlice<'out, OptRef<ParameterDeclaration>>,
    ) -> Result<Option<RefNode<'out, ParameterClause>>, CloneFailure<E>> {
        if ptr::eq(
            parameters.as_ptr().cast::<u8>(),
            clause_node.get().parameters.as_ptr().cast::<u8>(),
        ) {
            return Ok(Some(clause_node));
        }
        let mut result = crate::compat::cpp_try!(self.arena.copy_ref(clause_node));
        result.set_opt_ref_list(|c| &c.parameters, parameters);
        Ok(Some(result.publish_ref()))
    }
    #[inline(never)]
    pub(super) fn parameter_clause<'src: 'ident>(
        &mut self,
        clause: Option<RefNode<'src, ParameterClause>>,
        shadow_idents: Option<&mut SmallList<OptIdentSlot<'ident>, 16>>,
    ) -> Result<Option<RefNode<'out, ParameterClause>>, CloneFailure<E>> {
        let Some(clause_node) = clause else {
            return Ok(None);
        };
        let clause = clause_node.get();
        if clause.parameters.empty() {
            return Ok(Some(clause_node));
        }
        if self.state.collecting_.is_some() {
            return self.collect_parameter_clause_packs(clause_node);
        }
        if self.state.expander_.is_some() {
            for entry in clause.parameters.iter() {
                let parameter = entry.get().must();
                if parameter
                    .get()
                    .declarator
                    .get()
                    .is_some_and(|d| d.pack.get() != PackPosition::None)
                {
                    let parameters = crate::compat::cpp_try!(
                        self.expanded_parameters(&clause.parameters, shadow_idents)
                    );
                    return self.finish_parameter_clause(clause_node, parameters);
                }
            }
        }
        let slice = clause.parameters.as_slice();
        let mut iter = slice.iter();
        let mut i = 0usize;
        let mut changed_out: Option<DraftSlice<'out, OptRef<ParameterDeclaration>>> = None;
        while let Some(original) = iter.next() {
            let item = match original.get() {
                Some(param_node) => crate::compat::cpp_try!(self.parameter_nonnull(param_node)),
                None => None,
            };
            if item.map_or(ptr::null_mut(), RefNode::as_ptr) != original.ptr() {
                let mut draft = crate::compat::cpp_try!(self.arena.alloc_copied_links(slice));
                let mut dst_iter = draft.iter_mut().skip(i);
                if let Some(first) = dst_iter.next() {
                    first.set_ref(|x| x, item);
                }
                for (slot, orig) in dst_iter.zip(iter) {
                    let next_item = match orig.get() {
                        Some(param_node) => {
                            crate::compat::cpp_try!(self.parameter(Some(param_node)))
                        }
                        None => None,
                    };
                    slot.set_ref(|x| x, next_item);
                }
                changed_out = Some(draft);
                break;
            }
            i += 1;
        }
        match changed_out {
            None => {
                if let Some(idents) = shadow_idents {
                    crate::compat::cpp_try!(
                        self.collect_parameter_shadow_idents(slice, slice, idents)
                    );
                }
                Ok(Some(clause_node))
            }
            Some(draft) => {
                let parameters = draft.publish();
                if let Some(idents) = shadow_idents {
                    crate::compat::cpp_try!(self.collect_parameter_shadow_idents(
                        parameters.as_slice(),
                        slice,
                        idents
                    ));
                }
                self.finish_parameter_clause(clause_node, parameters)
            }
        }
    }
    #[cold]
    #[inline(never)]
    pub(super) fn clone_ptr_operators<'src: 'ident>(
        &mut self,
        list: &'src [PtrOperator],
        start: usize,
    ) -> Result<Option<DraftSlice<'out, PtrOperator>>, CloneFailure<E>> {
        let mut pointers: Option<DraftSlice<'out, PtrOperator>> = None;
        for (i, ptr_op) in list.iter().enumerate().skip(start) {
            let Some(class_name) = ptr_op.class_name.get() else {
                continue;
            };
            let owner = crate::compat::cpp_try!(self.opt_name(Some(class_name), true));
            if owner.map_or(ptr::null_mut(), RefNode::as_ptr) != class_name.as_ptr() {
                let slice = match pointers {
                    Some(ref mut slice) => slice,
                    None => pointers.insert(crate::compat::cpp_try!(self.arena.copy_slice(list))),
                };
                if let Some(slot) = slice.as_mut_slice().get_mut(i) {
                    slot.set_ref(|p| &p.class_name, owner);
                }
            }
        }
        Ok(pointers)
    }
    #[cold]
    #[inline(never)]
    pub(super) fn clone_function_qualifiers<'src: 'ident>(
        &mut self,
        list: &'src [FunctionQualifier],
        start: usize,
    ) -> Result<Option<DraftSlice<'out, FunctionQualifier>>, CloneFailure<E>> {
        let mut qualifiers: Option<DraftSlice<'out, FunctionQualifier>> = None;
        for (j, q_in) in list.iter().enumerate().skip(start) {
            if q_in.noexcept_operand.is_null()
                && q_in.throw_types.empty()
                && q_in.trailing.is_null()
            {
                continue;
            }
            let operand = if q_in.noexcept_operand.is_null() {
                None
            } else if q_in.kind == FunctionQualifierKind::Requires {
                crate::compat::cpp_try!(
                    self.deferred_constraint_policy(q_in.noexcept_operand.get())
                )
            } else {
                crate::compat::cpp_try!(self.expr(q_in.noexcept_operand.get()))
            };
            let throw_types = if q_in.throw_types.empty() {
                None
            } else {
                Some(crate::compat::cpp_try!(
                    self.clone_ref_list(&q_in.throw_types, Self::type_id)
                ))
            };
            let trailing = if q_in.trailing.is_null() {
                None
            } else {
                crate::compat::cpp_try!(self.opt_type_id(q_in.trailing.get()))
            };
            let q_changed = operand.is_some()
                || throw_types.is_some_and(|t| {
                    t.as_ptr().cast_const() != q_in.throw_types.as_slice().as_ptr()
                })
                || trailing.map_or(ptr::null_mut(), RefNode::as_ptr) != q_in.trailing.ptr();
            if q_changed {
                let q_slice = match qualifiers {
                    Some(ref mut slice) => slice,
                    None => qualifiers
                        .insert(crate::compat::cpp_try!(self.arena.alloc_copied_slice(list))),
                };
                if let Some(q_item) = q_slice.as_mut_slice().get_mut(j) {
                    q_item.set_child(|q| &q.noexcept_operand, operand);
                    if let Some(throw_types) = throw_types {
                        q_item.set_opt_ref_list(|q| &q.throw_types, throw_types);
                    }
                    q_item.set_ref(|q| &q.trailing, trailing);
                }
            }
        }
        Ok(qualifiers)
    }
    #[inline(never)]
    pub(super) fn finish_declarator_draft<'src: 'ident>(
        &mut self,
        declarator_node: RefNode<'src, Declarator>,
        pointers: Option<DraftSlice<'out, PtrOperator>>,
        id: Option<RefNode<'out, Name>>,
        nested: Option<RefNode<'out, Declarator>>,
        suffixes: Option<DraftSlice<'out, DeclaratorSuffix>>,
        attributes: Option<RefNode<'out, Attribute>>,
    ) -> Result<DraftNode<'out, Declarator>, CloneFailure<E>> {
        let mut result = crate::compat::cpp_try!(self.arena.copy_ref(declarator_node));
        if let Some(pointers) = pointers {
            result.set_list(|d| &d.pointers, pointers.publish());
        }
        result.set_ref(|d| &d.name, id);
        result.set_ref(|d| &d.nested, nested);
        if let Some(suffixes) = suffixes {
            result.set_list(|d| &d.suffixes, suffixes.publish());
        }
        result.set_ref_cell(|d| &d.attributes, attributes);
        Ok(result)
    }
    #[inline(always)]
    pub(super) fn declarator_draft<'src: 'ident>(
        &mut self,
        declarator: Option<RefNode<'src, Declarator>>,
    ) -> Result<Option<EitherRef<'src, 'out, Declarator>>, CloneFailure<E>> {
        let Some(declarator_node) = declarator else {
            return Ok(None);
        };
        let declarator = declarator_node.get();
        let mut pointers: Option<DraftSlice<'out, PtrOperator>> = None;
        if !declarator.pointers.empty() {
            let ptr_slice = declarator.pointers.as_slice();
            for (i, ptr_op) in ptr_slice.iter().enumerate() {
                if !ptr_op.class_name.is_null() {
                    pointers = crate::compat::cpp_try!(self.clone_ptr_operators(ptr_slice, i));
                    break;
                }
            }
        }
        let id = crate::compat::cpp_try!(self.opt_name(declarator.name.get(), true));
        let nested = crate::compat::cpp_try!(self.opt_declarator(declarator.nested.get()));
        let mut suffixes: Option<DraftSlice<'out, DeclaratorSuffix>> = None;
        if !declarator.suffixes.empty() {
            let suffix_slice = declarator.suffixes.as_slice();
            for (i, suffix_in) in suffix_slice.iter().enumerate() {
                let parameters =
                    crate::compat::cpp_try!(self.opt_parameter_clause(suffix_in.parameters.get()));
                let bound = crate::compat::cpp_try!(self.opt_expr(suffix_in.bound.get()));
                let mut qualifiers: Option<DraftSlice<'out, FunctionQualifier>> = None;
                if !suffix_in.qualifiers.empty() {
                    let q_slice = suffix_in.qualifiers.as_slice();
                    for (j, q_in) in q_slice.iter().enumerate() {
                        if !q_in.noexcept_operand.is_null()
                            || !q_in.throw_types.empty()
                            || !q_in.trailing.is_null()
                        {
                            qualifiers =
                                crate::compat::cpp_try!(self.clone_function_qualifiers(q_slice, j));
                            break;
                        }
                    }
                }
                let item_changed = parameters.map_or(ptr::null_mut(), RefNode::as_ptr)
                    != suffix_in.parameters.ptr()
                    || bound.is_some()
                    || qualifiers.is_some();
                if item_changed {
                    let s_slice = match suffixes {
                        Some(ref mut slice) => slice,
                        None => suffixes.insert(crate::compat::cpp_try!(
                            self.arena.alloc_copied_slice(suffix_slice)
                        )),
                    };
                    if let Some(s_item) = s_slice.as_mut_slice().get_mut(i) {
                        s_item.set_ref(|s| &s.parameters, parameters);
                        s_item.set_child(|s| &s.bound, bound);
                        if let Some(qualifiers) = qualifiers {
                            s_item.set_list(|s| &s.qualifiers, qualifiers.publish());
                        }
                    }
                }
            }
        }
        let attributes = crate::compat::cpp_try!(self.attributes(declarator.attributes.get()));
        let changed = pointers.is_some()
            || id.map_or(ptr::null_mut(), RefNode::as_ptr) != declarator.name.ptr()
            || nested.map_or(ptr::null_mut(), RefNode::as_ptr) != declarator.nested.ptr()
            || suffixes.is_some()
            || attributes.map_or(ptr::null_mut(), RefNode::as_ptr) != declarator.attributes.ptr();
        if !changed {
            return Ok(Some(EitherRef::Shared(declarator_node)));
        }
        let result = crate::compat::cpp_try!(self.finish_declarator_draft(
            declarator_node,
            pointers,
            id,
            nested,
            suffixes,
            attributes
        ));
        Ok(Some(EitherRef::Owned(result)))
    }
    #[inline(always)]
    pub(in super::super) fn opt_declarator<'src: 'ident>(
        &mut self,
        declarator: Option<RefNode<'src, Declarator>>,
    ) -> Result<Option<RefNode<'out, Declarator>>, CloneFailure<E>> {
        match declarator {
            Some(decl_node) => self.declarator(Some(decl_node)),
            None => Ok(None),
        }
    }
    #[inline(never)]
    pub(in super::super) fn declarator<'src: 'ident>(
        &mut self,
        declarator: Option<RefNode<'src, Declarator>>,
    ) -> Result<Option<RefNode<'out, Declarator>>, CloneFailure<E>> {
        Ok(crate::compat::cpp_try!(self.declarator_draft(declarator)).map(EitherRef::publish))
    }
    #[inline(always)]
    pub(in super::super) fn opt_initializer<'src: 'ident>(
        &mut self,
        initializer: Option<RefNode<'src, Initializer>>,
    ) -> Result<Option<RefNode<'out, Initializer>>, CloneFailure<E>> {
        match initializer {
            Some(init_node) => self.initializer(Some(init_node)),
            None => Ok(None),
        }
    }
    #[inline(never)]
    pub(in super::super) fn initializer<'src: 'ident>(
        &mut self,
        initializer: Option<RefNode<'src, Initializer>>,
    ) -> Result<Option<RefNode<'out, Initializer>>, CloneFailure<E>> {
        let Some(initializer_node) = initializer else {
            return Ok(None);
        };
        let initializer = initializer_node.get();
        if initializer.expression.is_null() && initializer.arguments.empty() {
            return Ok(Some(initializer_node));
        }
        let mut result = crate::compat::cpp_try!(self.arena.copy_ref(initializer_node));
        let expression = crate::compat::cpp_try!(self.opt_expr(initializer.expression.get()));
        result.set_child(|i| &i.expression, expression);
        let arguments = crate::compat::cpp_try!(self.opt_exprs(initializer.arguments.as_slice()));
        result.set_opt_child_list(|i| &i.arguments, arguments);
        Ok(Some(result.publish_ref()))
    }
    #[cold]
    #[inline(never)]
    pub(super) fn clone_non_plain_literal<'src: 'ident>(
        &mut self,
        literal: Node<'src, LiteralExpr>,
    ) -> Result<Node<'out, Expr>, CloneFailure<E>> {
        if literal.imaginary {
            let src = literal.cast::<ImaginaryLiteralExpr>();
            Ok(crate::compat::cpp_try!(self.arena.copy_node(src))
                .publish_derived()
                .upcast()
                .upcast())
        } else if literal.floating {
            let src = literal.cast::<FloatingLiteralExpr>();
            Ok(crate::compat::cpp_try!(self.arena.copy_node(src))
                .publish_derived()
                .upcast()
                .upcast())
        } else if literal.has_string_value {
            let src = literal.cast::<StringLiteralExpr>();
            Ok(crate::compat::cpp_try!(self.arena.copy_node(src))
                .publish_derived()
                .upcast()
                .upcast())
        } else {
            let integer = literal.cast::<BitIntLiteralExpr>();
            if integer.width > 64 {
                let wide = integer.cast::<WideBitIntLiteralExpr>();
                Ok(crate::compat::cpp_try!(self.arena.copy_node(wide))
                    .publish_derived()
                    .upcast()
                    .upcast()
                    .upcast())
            } else {
                Ok(crate::compat::cpp_try!(self.arena.copy_node(integer))
                    .publish_derived()
                    .upcast()
                    .upcast())
            }
        }
    }
    #[cold]
    #[inline(never)]
    pub(super) fn selection_expr<'src: 'ident>(
        &mut self,
        selection: Node<'src, SelectionExpr>,
    ) -> Result<Node<'out, Expr>, CloneFailure<E>> {
        if selection.selection == SelectionKind::Choose {
            let src = selection.cast::<ChooseExpr>();
            let mut choice = crate::compat::cpp_try!(self.arena.copy_node(src));
            let control = crate::compat::cpp_try!(self.opt_expr(src.get().base_.control.get()));
            choice
                .sub_mut(|c| &c.base_)
                .set_child(|s| &s.control, control);
            let then_expr = crate::compat::cpp_try!(self.opt_expr(src.get().then_expr.get()));
            choice.set_child(|c| &c.then_expr, then_expr);
            let else_expr = crate::compat::cpp_try!(self.opt_expr(src.get().else_expr.get()));
            choice.set_child(|c| &c.else_expr, else_expr);
            choice.base_.selected.clear();
            Ok(choice.publish_derived().upcast().upcast())
        } else {
            let src = selection.cast::<GenericExpr>();
            let mut generic = crate::compat::cpp_try!(self.arena.copy_node(src));
            let control = crate::compat::cpp_try!(self.opt_expr(src.get().base_.control.get()));
            generic
                .sub_mut(|g| &g.base_)
                .set_child(|s| &s.control, control);
            generic.base_.selected.clear();
            let mut associations =
                crate::compat::cpp_try!(self.arena.copy_slice(src.get().associations.as_slice()));
            for (item, orig) in associations.iter_mut().zip(src.get().associations.iter()) {
                let ty = crate::compat::cpp_try!(self.opt_type_id(orig.r#type.get()));
                item.set_ref(|a| &a.r#type, ty);
                let expr = crate::compat::cpp_try!(self.opt_expr(orig.expression.get()));
                item.set_child(|a| &a.expression, expr);
            }
            generic.set_list(|g| &g.associations, associations.publish());
            Ok(generic.publish_derived().upcast().upcast())
        }
    }
    #[cold]
    #[inline(never)]
    pub(super) fn new_expr<'src: 'ident>(
        &mut self,
        src: Node<'src, NewExpr>,
    ) -> Result<Node<'out, Expr>, CloneFailure<E>> {
        let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
        let placement = crate::compat::cpp_try!(self.opt_exprs(src.get().placement.as_slice()));
        result.set_opt_child_list(|e| &e.placement, placement);
        let ty = crate::compat::cpp_try!(self.opt_type_id(src.get().r#type.get()));
        result.set_ref(|e| &e.r#type, ty);
        let init = crate::compat::cpp_try!(self.opt_initializer(src.get().initializer.get()));
        result.set_ref(|e| &e.initializer, init);
        result.constructor.clear();
        result.count.clear();
        result.deallocation.clear();
        result.implicit_alignment.set(0);
        Ok(result.publish_derived().upcast())
    }
    #[cold]
    #[inline(never)]
    pub(super) fn clone_c_designators<'src: 'ident>(
        &mut self,
        src_designations: &'src [CDesignatedEntry],
    ) -> Result<ArenaSlice<'out, CDesignatedEntry>, CloneFailure<E>> {
        let mut designations = crate::compat::cpp_try!(self.arena.copy_slice(src_designations));
        for (entry, src_entry) in designations.iter_mut().zip(src_designations.iter()) {
            let mut path =
                crate::compat::cpp_try!(self.arena.copy_slice(src_entry.path.as_slice()));
            for (step, src_step) in path.iter_mut().zip(src_entry.path.iter()) {
                if src_step.target.is_indexed() {
                    let index = crate::compat::cpp_try!(self.expr(src_step.target.index())).must();
                    let range_end =
                        crate::compat::cpp_try!(self.opt_expr(src_step.target.range_end()));
                    step.set_index_member_index(|d| &d.target, index, range_end);
                }
            }
            entry.set_list(|e| &e.path, path.publish());
        }
        Ok(designations.publish())
    }
    #[cold]
    #[inline(never)]
    pub(super) fn fold_expr<'src: 'ident>(
        &mut self,
        fold: Node<'src, FoldExpr>,
    ) -> Result<Node<'out, Expr>, CloneFailure<E>> {
        if self.state.expander_.is_some()
            && self.state.collecting_.is_none()
            && let Some(expanded) = crate::compat::cpp_try!(self.expanded_fold(fold))
        {
            return Ok(expanded);
        }
        let mut copied = crate::compat::cpp_try!(self.arena.copy_node(fold));
        if self.state.collecting_.is_none() {
            let pattern = crate::compat::cpp_try!(self.opt_expr(fold.get().pattern.get()));
            copied.set_child(|f| &f.pattern, pattern);
            let init = crate::compat::cpp_try!(self.opt_expr(fold.get().init.get()));
            copied.set_child(|f| &f.init, init);
        } else {
            crate::compat::cpp_try!(self.nested_expansion(|s| {
                crate::compat::cpp_try!(s.opt_expr(fold.get().pattern.get()));
                crate::compat::cpp_try!(s.opt_expr(fold.get().init.get()));
                Ok(())
            }));
        }
        Ok(copied.publish_derived().upcast())
    }
    #[cold]
    #[inline(never)]
    pub(super) fn pack_expansion_expr<'src: 'ident>(
        &mut self,
        src: Node<'src, PackExpansionExpr>,
    ) -> Result<Node<'out, Expr>, CloneFailure<E>> {
        let mut expansion = crate::compat::cpp_try!(self.arena.copy_node(src));
        if self.state.collecting_.is_none() {
            let pattern = crate::compat::cpp_try!(self.opt_expr(src.get().pattern.get()));
            expansion.set_child(|e| &e.pattern, pattern);
        } else {
            crate::compat::cpp_try!(self.nested_expansion(|s| {
                crate::compat::cpp_try!(s.opt_expr(src.get().pattern.get()));
                Ok(())
            }));
        }
        Ok(expansion.publish_derived().upcast())
    }
}
