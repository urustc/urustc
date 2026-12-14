use super::*;
impl<'out, 'exp, 'ident: 'out, E: CloneThrown> Cloner<'_, 'out, 'exp, 'ident, E> {
    #[inline(never)]
    pub(in super::super) fn expr<'src: 'ident>(
        &mut self,
        expr: Option<Node<'src, Expr>>,
    ) -> Result<Option<Node<'out, Expr>>, CloneFailure<E>> {
        let Some(expr) = expr else {
            return Ok(None);
        };
        let result: Node<'out, Expr> = match expr.kind {
            ExprKind::Concept | ExprKind::Id => {
                let src = expr.cast::<IdExpr>();
                let mut id = crate::compat::cpp_try!(self.arena.copy_node(src));
                if let Some(name_node) = src.get().name.get()
                    && !self.is_plain_ident_name(name_node.get(), true)
                {
                    let name = crate::compat::cpp_try!(self.name(Some(name_node), true));
                    id.set_ref(|e| &e.name, name);
                }
                id.publish_derived().upcast()
            }
            ExprKind::Literal => {
                let literal = expr.cast::<LiteralExpr>();
                if !(literal.imaginary
                    | literal.floating
                    | literal.has_string_value
                    | literal.bit_int)
                {
                    crate::compat::cpp_try!(self.arena.copy_node(literal))
                        .publish_derived()
                        .upcast()
                } else {
                    crate::compat::cpp_try!(self.clone_non_plain_literal(literal))
                }
            }
            ExprKind::LabelAddress => {
                let src = expr.cast::<LabelAddressExpr>();
                let label = crate::compat::cpp_try!(self.arena.copy_node(src));
                label.function.clear();
                label.publish_derived().upcast()
            }
            ExprKind::KeywordLiteral => {
                let src = expr.cast::<KeywordLiteralExpr>();
                let result = crate::compat::cpp_try!(self.arena.copy_node(src));
                if self.state.collecting_.is_some() && src.keyword == TokenKind::KW_THIS {
                    self.state.this_uses_ = self.state.this_uses_.wrapping_add(1);
                }
                result.publish_derived().upcast()
            }
            ExprKind::SizeofPack => {
                let src = expr.cast::<SizeofPackExpr>();
                let result = crate::compat::cpp_try!(self.arena.copy_node(src));
                if self.state.collecting_.is_some() {
                    self.state.pack_sizes_ = self.state.pack_sizes_.wrapping_add(1);
                }
                result.publish_derived().upcast()
            }
            ExprKind::Paren => {
                let src = expr.cast::<ParenExpr>();
                let mut paren =
                    crate::compat::cpp_try!(self.arena.copy_node_with_child(src, |p| &p.inner));
                let inner = crate::compat::cpp_try!(self.expr(Some(src.get().inner.get()))).must();
                paren.set_child_req(|p| &p.inner, inner);
                paren.publish_derived().upcast()
            }
            ExprKind::Requires => {
                let result = crate::compat::cpp_try!(self.requires_expression(expr));
                if self.state.collecting_.is_some() {
                    return Ok(Some(result));
                }
                result
            }
            ExprKind::Selection => {
                crate::compat::cpp_try!(self.selection_expr(expr.cast::<SelectionExpr>()))
            }
            ExprKind::Binary | ExprKind::Assign => {
                let src = expr.cast::<BinaryExpr>();
                let mut binary = crate::compat::cpp_try!(self.arena.copy_node(src));
                let left = crate::compat::cpp_try!(self.expr(src.get().left.get()));
                binary.set_child(|b| &b.left, left);
                let right = crate::compat::cpp_try!(self.expr(src.get().right.get()));
                binary.set_child(|b| &b.right, right);
                binary.publish_derived().upcast()
            }
            ExprKind::Conditional => {
                let src = expr.cast::<ConditionalExpr>();
                let mut conditional = crate::compat::cpp_try!(self.arena.copy_node(src));
                let cond = crate::compat::cpp_try!(self.expr(src.get().condition.get()));
                conditional.set_child(|c| &c.condition, cond);
                let then_expr = crate::compat::cpp_try!(self.opt_expr(src.get().then_expr.get()));
                conditional.set_child(|c| &c.then_expr, then_expr);
                let else_expr = crate::compat::cpp_try!(self.expr(src.get().else_expr.get()));
                conditional.set_child(|c| &c.else_expr, else_expr);
                conditional.publish_derived().upcast()
            }
            ExprKind::Unary | ExprKind::Postfix => {
                let src = expr.cast::<UnaryExpr>();
                let mut unary = crate::compat::cpp_try!(self.arena.copy_node(src));
                let operand = crate::compat::cpp_try!(self.expr(src.get().operand.get()));
                unary.set_child(|u| &u.operand, operand);
                unary.publish_derived().upcast()
            }
            ExprKind::Delete => {
                let src = expr.cast::<DeleteExpr>();
                let mut deletion = crate::compat::cpp_try!(self.arena.copy_node(src));
                let operand = crate::compat::cpp_try!(self.opt_expr(src.get().operand.get()));
                deletion.set_child(|d| &d.operand, operand);
                deletion.publish_derived().upcast()
            }
            ExprKind::PackExpansion => {
                crate::compat::cpp_try!(self.pack_expansion_expr(expr.cast::<PackExpansionExpr>()))
            }
            ExprKind::Fold => crate::compat::cpp_try!(self.fold_expr(expr.cast::<FoldExpr>())),
            ExprKind::Coroutine => {
                let src = expr.cast::<CoroutineExpr>();
                let mut operation = crate::compat::cpp_try!(self.arena.copy_node(src));
                let operand = crate::compat::cpp_try!(self.opt_expr(src.get().operand.get()));
                operation.set_child(|o| &o.operand, operand);
                operation.publish_derived().upcast()
            }
            ExprKind::Throw => {
                let src = expr.cast::<ThrowExpr>();
                let mut thrown = crate::compat::cpp_try!(self.arena.copy_node(src));
                let operand = crate::compat::cpp_try!(self.opt_expr(src.get().operand.get()));
                thrown.set_child(|t| &t.operand, operand);
                thrown.publish_derived().upcast()
            }
            ExprKind::Statement => {
                let src = expr.cast::<StatementExpr>();
                let mut statement = crate::compat::cpp_try!(self.arena.copy_node(src));
                let body = crate::compat::cpp_try!(self.compound(src.get().body.get()));
                statement.set_child(|s| &s.body, body);
                statement.publish_derived().upcast()
            }
            ExprKind::Cast => {
                let src = expr.cast::<CastExpr>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let ty = crate::compat::cpp_try!(self.opt_type_id(src.get().r#type.get()));
                result.set_ref(|e| &e.r#type, ty);
                let operand = crate::compat::cpp_try!(self.opt_expr(src.get().operand.get()));
                result.set_child(|e| &e.operand, operand);
                result.publish_derived().upcast()
            }
            ExprKind::Sizeof => {
                let src = expr.cast::<SizeofExpr>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let ty = crate::compat::cpp_try!(self.opt_type_id(src.get().r#type.get()));
                result.set_ref(|e| &e.r#type, ty);
                let operand = crate::compat::cpp_try!(self.opt_expr(src.get().operand.get()));
                result.set_child(|e| &e.operand, operand);
                result.publish_derived().upcast()
            }
            ExprKind::TypeTrait => {
                let src = expr.cast::<TypeTraitExpr>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let ty = crate::compat::cpp_try!(self.opt_type_id(src.get().r#type.get()));
                result.set_ref(|e| &e.r#type, ty);
                let operand = crate::compat::cpp_try!(self.opt_expr(src.get().operand.get()));
                result.set_child(|e| &e.operand, operand);
                result.publish_derived().upcast()
            }
            ExprKind::BuiltinTrait => {
                let src = expr.cast::<BuiltinTraitExpr>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let types = crate::compat::cpp_try!(self.expanded_type_ids(&src.get().types));
                result.set_opt_ref_list(|e| &e.types, types);
                let operand = crate::compat::cpp_try!(self.opt_expr(src.get().operand.get()));
                result.set_child(|e| &e.operand, operand);
                result.publish_derived().upcast()
            }
            ExprKind::New => crate::compat::cpp_try!(self.new_expr(expr.cast::<NewExpr>())),
            ExprKind::FunctionalCast => {
                let src = expr.cast::<FunctionalCastExpr>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                result.aggregate.clear();
                let ty = crate::compat::cpp_try!(self.opt_specifiers(src.get().r#type.view()));
                result.set_list(|e| &e.r#type, ty);
                let args = crate::compat::cpp_try!(self.opt_exprs(src.get().arguments.as_slice()));
                result.set_opt_child_list(|e| &e.arguments, args);
                if let Some(braced_src) = src.get().braced.get() {
                    let braced = crate::compat::cpp_try!(self.expr(Some(braced_src.upcast())))
                        .map(Node::cast::<BracedInitList>);
                    result.set_child(|e| &e.braced, braced);
                }
                result.publish_derived().upcast()
            }
            ExprKind::Call => {
                let src = expr.cast::<CallExpr>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let callee = crate::compat::cpp_try!(self.expr(src.get().callee.node()));
                result.set_link_node(|e| &e.callee, callee);
                let args = crate::compat::cpp_try!(self.opt_exprs(src.get().arguments.as_slice()));
                result.set_opt_child_list_cell(|e| &e.arguments, args);
                result.publish_derived().upcast()
            }
            ExprKind::Subscript => {
                let src = expr.cast::<SubscriptExpr>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let base = crate::compat::cpp_try!(self.expr(src.get().base.get()));
                result.set_child(|e| &e.base, base);
                let index = crate::compat::cpp_try!(self.expr(src.get().index.get()));
                result.set_child(|e| &e.index, index);
                result.publish_derived().upcast()
            }
            ExprKind::Member => {
                let src = expr.cast::<MemberExpr>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let base = crate::compat::cpp_try!(self.expr(src.get().base.node()));
                result.set_link_node(|e| &e.base, base);
                if let Some(member_node) = src.get().member.get()
                    && !self.is_plain_ident_name(member_node.get(), false)
                {
                    let member = crate::compat::cpp_try!(self.name(Some(member_node), false));
                    result.set_ref(|e| &e.member, member);
                }
                result.publish_derived().upcast()
            }
            ExprKind::Lambda => {
                crate::compat::cpp_try!(self.lambda(expr.cast::<LambdaExpr>())).upcast()
            }
            ExprKind::BracedInit => {
                let src = expr.cast::<BracedInitList>();
                let src_rec = src.get();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let elems =
                    crate::compat::cpp_try!(self.opt_exprs(src_rec.items.elements.as_slice()));
                result.set_paired_keep_designators(|b| &b.items, elems, &src_rec.items);
                let src_designations = src_rec.c_designators.as_slice();
                if !src_designations.is_empty() {
                    let designations =
                        crate::compat::cpp_try!(self.clone_c_designators(src_designations));
                    result.set_list(|b| &b.c_designators, designations);
                }
                result.union_member.clear();
                result.result_source.clear();
                result.publish_derived().upcast()
            }
            _ => unreachable!("invalid ExprKind"),
        };
        result.facts.clear();
        Ok(Some(result))
    }
    pub(in super::super) fn compound<'src: 'ident>(
        &mut self,
        stmt: Option<Node<'src, CompoundStmt>>,
    ) -> Result<Option<Node<'out, CompoundStmt>>, CloneFailure<E>> {
        let Some(stmt_node) = stmt else {
            return Ok(None);
        };
        let mut result = crate::compat::cpp_try!(self.arena.copy_node(stmt_node));
        let stmt = stmt_node.get();
        if !stmt.items.empty() {
            let shadows = self.state.shadows_.len();
            let src_items = ArenaSlice::<Child<Stmt>>::from_located_child_list(&stmt.items);
            let mut items: DraftSlice<'out, Child<Stmt>> =
                crate::compat::cpp_try!(self.arena.alloc_copied_links(src_items.as_slice()));
            for (slot, item) in items.iter_mut().zip(stmt.items.iter()) {
                let cloned = crate::compat::cpp_try!(self.stmt(Some(item))).must();
                slot.set_child_req(|x| x, cloned);
            }
            result.set_located_child_list(|c| &c.items, items.publish());
            self.state.shadows_.truncate(shadows);
        }
        Ok(Some(result.publish_derived()))
    }
    #[inline(never)]
    pub(super) fn condition<'src: 'ident>(
        &mut self,
        input: &'src Condition,
        out: &mut DraftVal<'out, Condition>,
    ) -> Result<bool, CloneFailure<E>> {
        let expression = crate::compat::cpp_try!(self.opt_expr(input.expression.get()));
        out.set_child(|c| &c.expression, expression);
        out.set_ref(|c| &c.declaration, None);
        if let Some(src_decl) = input.declaration.get() {
            let mut declaration = crate::compat::cpp_try!(self.arena.copy_ref(src_decl));
            let specifiers =
                crate::compat::cpp_try!(self.opt_specifiers(src_decl.get().specifiers.view()));
            declaration.set_list(|d| &d.specifiers, specifiers);
            let declarator =
                crate::compat::cpp_try!(self.opt_declarator(src_decl.get().declarator.get()));
            declaration.set_ref(|d| &d.declarator, declarator);
            let initializer =
                crate::compat::cpp_try!(self.opt_initializer(src_decl.get().initializer.get()));
            declaration.set_ref(|d| &d.initializer, initializer);
            declaration.declared.clear();
            declaration.conversion.clear();
            out.set_ref(|c| &c.declaration, Some(declaration.publish_ref()));
            crate::compat::cpp_try!(self.shadow(src_decl.get().declarator.get(), -1));
        }
        Ok(true)
    }
    #[inline(never)]
    pub(super) fn handlers<'src: 'ident>(
        &mut self,
        list: &'src ListLink<Handler>,
    ) -> Result<ArenaSlice<'out, Handler>, CloneFailure<E>> {
        if list.empty() {
            return Ok(ArenaSlice::from_list_link(list));
        }
        let mut out = crate::compat::cpp_try!(self.arena.copy_slice(list.as_slice()));
        for (p, src) in out.iter_mut().zip(list.iter()) {
            let shadows = self.state.shadows_.len();
            let specifiers =
                crate::compat::cpp_try!(self.opt_specifiers(src.exception.specifiers.view()));
            p.sub_mut(|h| &h.exception)
                .set_list(|e| &e.specifiers, specifiers);
            let declarator =
                crate::compat::cpp_try!(self.opt_declarator(src.exception.declarator.get()));
            p.sub_mut(|h| &h.exception)
                .set_ref(|e| &e.declarator, declarator);
            crate::compat::cpp_try!(self.shadow(src.exception.declarator.get(), -1));
            let body = crate::compat::cpp_try!(self.compound(src.body.get()));
            p.set_child(|h| &h.body, body);
            self.state.shadows_.truncate(shadows);
        }
        Ok(out.publish())
    }
    pub(in super::super) fn shadow_declared<'src: 'ident>(
        &mut self,
        cloned: Option<Node<'_, Decl>>,
        source: Option<Node<'src, Decl>>,
    ) -> Result<(), CloneFailure<E>> {
        let (Some(decl), Some(src)) = (cloned, source) else {
            return Ok(());
        };
        if decl.kind == DeclKind::Simple {
            let simple = decl.cast::<SimpleDecl>();
            let src_simple = src.cast::<SimpleDecl>();
            for (item, src_item) in simple
                .get()
                .declarators
                .iter()
                .zip(src_simple.get().declarators.iter())
            {
                if let Some(cloned_id) = declarator_unqualified_ident(item.declarator.get()) {
                    let src_id = declarator_unqualified_ident(src_item.declarator.get());
                    if let Some(id) = self.recover_ident(ptr::from_ref(cloned_id), src_id) {
                        crate::compat::cpp_try!(self.shadow_ident(id, -1));
                    }
                }
            }
        } else if decl.kind == DeclKind::Alias && self.state.expander_.is_some() {
            let src_alias = src.cast::<AliasDecl>();
            if let Some(name) = src_alias.get().name.get()
                && crate::compat::cpp_try!(self.length(name)) >= 0
            {
                crate::compat::cpp_try!(vector::push(&mut self.state.shadows_, (Some(name), -1)));
            }
        }
        Ok(())
    }
    #[cold]
    #[inline(never)]
    pub(super) fn asm_stmt<'src: 'ident>(
        &mut self,
        src: Node<'src, AsmStmt>,
    ) -> Result<Option<Node<'out, Stmt>>, CloneFailure<E>> {
        let src_rec = src.get();
        let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
        result.program.clear();
        if src_rec.labels.empty() {
            result.set_opt_child_list(|s| &s.labels, ArenaSlice::empty());
        } else {
            let mut labels =
                crate::compat::cpp_try!(self.arena.copy_link_slice(src_rec.labels.as_slice()));
            for (slot, label) in labels.iter_mut().zip(src_rec.labels.iter()) {
                let copied = match label.get() {
                    Some(g) => {
                        Some(crate::compat::cpp_try!(self.arena.copy_node(g)).publish_derived())
                    }
                    None => None,
                };
                slot.set_child(|x| x, copied);
            }
            result.set_opt_child_list(|s| &s.labels, labels.publish());
        }
        if src_rec.outputs.empty() {
            result.set_list(|s| &s.outputs, ArenaSlice::empty());
        } else {
            let mut copies =
                crate::compat::cpp_try!(self.arena.copy_slice(src_rec.outputs.as_slice()));
            for (dst, orig) in copies.iter_mut().zip(src_rec.outputs.iter()) {
                let expr = crate::compat::cpp_try!(self.opt_expr(orig.expression.get()));
                dst.set_child(|o| &o.expression, expr);
            }
            result.set_list(|s| &s.outputs, copies.publish());
        }
        if src_rec.inputs.empty() {
            result.set_list(|s| &s.inputs, ArenaSlice::empty());
        } else {
            let mut copies =
                crate::compat::cpp_try!(self.arena.copy_slice(src_rec.inputs.as_slice()));
            for (dst, orig) in copies.iter_mut().zip(src_rec.inputs.iter()) {
                let expr = crate::compat::cpp_try!(self.opt_expr(orig.expression.get()));
                dst.set_child(|o| &o.expression, expr);
            }
            result.set_list(|s| &s.inputs, copies.publish());
        }
        Ok(Some(result.publish_derived().upcast()))
    }
    #[inline(never)]
    pub(in super::super) fn stmt<'src: 'ident>(
        &mut self,
        stmt: Option<Node<'src, Stmt>>,
    ) -> Result<Option<Node<'out, Stmt>>, CloneFailure<E>> {
        let Some(stmt) = stmt else {
            return Ok(None);
        };
        match stmt.kind {
            StmtKind::Compound => Ok(crate::compat::cpp_try!(
                self.compound(Some(stmt.cast::<CompoundStmt>()))
            )
            .map(Node::upcast)),
            StmtKind::Ambiguous => {
                let src = stmt.cast::<AmbiguousStmt>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                for i in (0..src.get().prefix.count() as usize).rev() {
                    let old = src.get().prefix.reading(i);
                    let cloned = crate::compat::cpp_try!(self.stmt(Some(old))).must();
                    result.set_prefix_reading(|s| &s.prefix, i, cloned);
                }
                let name = crate::compat::cpp_try!(self.opt_name(src.get().name.get(), true));
                result.set_ref(|s| &s.name, name);
                result.chosen.set(0);
                Ok(Some(result.publish_derived().upcast()))
            }
            StmtKind::Expression => {
                let src = stmt.cast::<ExpressionStmt>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let expression = crate::compat::cpp_try!(self.opt_expr(src.get().expression.get()));
                result.set_child(|s| &s.expression, expression);
                Ok(Some(result.publish_derived().upcast()))
            }
            StmtKind::Declaration => {
                let src = stmt.cast::<DeclarationStmt>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let src_decl = src.get().declaration.get();
                let cloned_decl = crate::compat::cpp_try!(self.opt_decl(src_decl));
                result.set_child(|s| &s.declaration, cloned_decl);
                crate::compat::cpp_try!(self.shadow_declared(cloned_decl, src_decl));
                Ok(Some(result.publish_derived().upcast()))
            }
            StmtKind::If => {
                let shadows = self.state.shadows_.len();
                let src = stmt.cast::<IfStmt>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                crate::compat::cpp_try!(
                    self.condition(&src.get().condition, result.sub_mut(|s| &s.condition))
                );
                let then_branch =
                    crate::compat::cpp_try!(self.opt_stmt(src.get().then_branch.get()));
                result.set_child(|s| &s.then_branch, then_branch);
                let else_branch =
                    crate::compat::cpp_try!(self.opt_stmt(src.get().else_branch.get()));
                result.set_child(|s| &s.else_branch, else_branch);
                self.state.shadows_.truncate(shadows);
                Ok(Some(result.publish_derived().upcast()))
            }
            StmtKind::Switch | StmtKind::While => {
                let shadows = self.state.shadows_.len();
                let src = stmt.cast::<ConditionalLoopStmt>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                crate::compat::cpp_try!(
                    self.condition(&src.get().condition, result.sub_mut(|s| &s.condition))
                );
                let body = crate::compat::cpp_try!(self.opt_stmt(src.get().body.get()));
                result.set_child(|s| &s.body, body);
                self.state.shadows_.truncate(shadows);
                Ok(Some(result.publish_derived().upcast()))
            }
            StmtKind::Do => {
                let src = stmt.cast::<DoStmt>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let body = crate::compat::cpp_try!(self.opt_stmt(src.get().body.get()));
                result.set_child(|s| &s.body, body);
                let cond = crate::compat::cpp_try!(self.opt_expr(src.get().condition.get()));
                result.set_child(|s| &s.condition, cond);
                Ok(Some(result.publish_derived().upcast()))
            }
            StmtKind::For => {
                let shadows = self.state.shadows_.len();
                let src = stmt.cast::<ForStmt>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let src_init_decl = src.get().init_declaration.get();
                let init_decl = crate::compat::cpp_try!(self.opt_decl(src_init_decl));
                result.set_child(|s| &s.init_declaration, init_decl);
                crate::compat::cpp_try!(self.shadow_declared(init_decl, src_init_decl));
                let init_expr =
                    crate::compat::cpp_try!(self.opt_expr(src.get().init_expression.get()));
                result.set_child(|s| &s.init_expression, init_expr);
                if let Some(src_cond) = src.get().condition.get() {
                    let mut cond = crate::compat::cpp_try!(self.arena.copy_ref(src_cond));
                    crate::compat::cpp_try!(self.condition(src_cond.get(), &mut cond));
                    result.set_ref(|s| &s.condition, Some(cond.publish_ref()));
                }
                let iteration = crate::compat::cpp_try!(self.opt_expr(src.get().iteration.get()));
                result.set_child(|s| &s.iteration, iteration);
                let body = crate::compat::cpp_try!(self.opt_stmt(src.get().body.get()));
                result.set_child(|s| &s.body, body);
                self.state.shadows_.truncate(shadows);
                Ok(Some(result.publish_derived().upcast()))
            }
            StmtKind::RangeFor => {
                let shadows = self.state.shadows_.len();
                let src = stmt.cast::<RangeForStmt>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                result.facts.clear();
                let specifiers =
                    crate::compat::cpp_try!(self.opt_specifiers(src.get().specifiers.view()));
                result.set_list(|s| &s.specifiers, specifiers);
                let declarator =
                    crate::compat::cpp_try!(self.opt_declarator(src.get().declarator.get()));
                result.set_ref(|s| &s.declarator, declarator);
                let range = crate::compat::cpp_try!(self.opt_expr(src.get().range.get()));
                result.set_child(|s| &s.range, range);
                crate::compat::cpp_try!(self.shadow(src.get().declarator.get(), -1));
                let body = crate::compat::cpp_try!(self.opt_stmt(src.get().body.get()));
                result.set_child(|s| &s.body, body);
                self.state.shadows_.truncate(shadows);
                Ok(Some(result.publish_derived().upcast()))
            }
            StmtKind::Case | StmtKind::Default | StmtKind::Labeled => {
                let mut labels = Vec::new();
                let mut stmt = stmt;
                while let Some(body) = LabelBody(stmt) {
                    let label = if stmt.kind == StmtKind::Case {
                        let src = stmt.cast::<CaseStmt>();
                        let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                        let value = crate::compat::cpp_try!(self.opt_expr(src.get().value.get()));
                        result.set_child(|s| &s.value, value);
                        if let Some(src_end) = src.get().range_end.get() {
                            let mut end = crate::compat::cpp_try!(self.arena.copy_ref(src_end));
                            let expr = crate::compat::cpp_try!(
                                self.opt_expr(src_end.get().expression.get())
                            );
                            end.set_child(|e| &e.expression, expr);
                            end.converted.set(0);
                            end.converted_high.set(0);
                            result.set_ref(|s| &s.range_end, Some(end.publish_ref()));
                        }
                        result.converted.set(0);
                        result.converted_high.set(0);
                        PendingLabel::Case(result)
                    } else {
                        PendingLabel::NamedOrDefault(
                            self.arena.copy_node(stmt.cast::<LabeledStmt>())?,
                        )
                    };
                    vector::push(&mut labels, label)?;
                    stmt = body;
                }
                let mut body = self.stmt(Some(stmt))?;
                for label in labels.into_iter().rev() {
                    body = Some(match label {
                        PendingLabel::Case(mut label) => {
                            label.set_child(|s| &s.body, body);
                            label.publish_derived().upcast()
                        }
                        PendingLabel::NamedOrDefault(mut label) => {
                            label.set_child(|s| &s.body, body);
                            label.publish_derived().upcast()
                        }
                    });
                }
                Ok(body)
            }
            StmtKind::Return | StmtKind::Throw => {
                let src = stmt.cast::<ValueStmt>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let value = crate::compat::cpp_try!(self.opt_expr(src.get().value.get()));
                result.set_child(|s| &s.value, value);
                Ok(Some(result.publish_derived().upcast()))
            }
            StmtKind::Try => {
                let src = stmt.cast::<TryStmt>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let body = crate::compat::cpp_try!(self.compound(src.get().body.get()));
                result.set_child(|s| &s.body, body);
                let handlers = crate::compat::cpp_try!(self.handlers(&src.get().handlers));
                result.set_list(|s| &s.handlers, handlers);
                Ok(Some(result.publish_derived().upcast()))
            }
            StmtKind::Goto => {
                let src = stmt.cast::<GotoStmt>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let target = crate::compat::cpp_try!(self.opt_expr(src.get().target.get()));
                result.set_child(|s| &s.target, target);
                Ok(Some(result.publish_derived().upcast()))
            }
            StmtKind::Break | StmtKind::Continue => {
                let copy = crate::compat::cpp_try!(self.arena.copy_node(stmt));
                Ok(Some(copy.publish_bare()))
            }
            StmtKind::Asm => self.asm_stmt(stmt.cast::<AsmStmt>()),
            _ => Ok(Some(stmt)),
        }
    }
    pub(super) fn ctor_initializer<'src: 'ident>(
        &mut self,
        list: Option<RefNode<'src, CtorInitializer>>,
    ) -> Result<Option<RefNode<'out, CtorInitializer>>, CloneFailure<E>> {
        let Some(list_node) = list else {
            return Ok(None);
        };
        let mut result = crate::compat::cpp_try!(self.arena.copy_ref(list_node));
        let list = list_node.get();
        if !list.initializers.empty() {
            let initializers = crate::compat::cpp_try!(self.mem_initializers(&list.initializers));
            result.set_list(|c| &c.initializers, initializers);
        }
        Ok(Some(result.publish_ref()))
    }
    #[inline(never)]
    pub(in super::super) fn body<'src: 'ident>(
        &mut self,
        body: Option<RefNode<'src, FunctionBody>>,
    ) -> Result<Option<RefNode<'out, FunctionBody>>, CloneFailure<E>> {
        let Some(body_node) = body else {
            return Ok(None);
        };
        let mut result = crate::compat::cpp_try!(self.arena.copy_ref(body_node));
        let saved = self.state.bodies_;
        self.state.bodies_ = true;
        let body = body_node.get();
        if let Some(ctor_init_src) = body.ctor_initializer.get() {
            let ctor_init = crate::compat::cpp_try!(self.ctor_initializer(Some(ctor_init_src)));
            result.set_ref_cell(|b| &b.ctor_initializer, ctor_init);
        }
        let compound = match body.body.get() {
            Some(c) => crate::compat::cpp_try!(self.compound(Some(c))),
            None => None,
        };
        result.set_child_cell(|b| &b.body, compound);
        if let Some(src_try) = body.try_block.get() {
            let mut try_block = crate::compat::cpp_try!(self.arena.copy_node(src_try));
            try_block.set_child(|t| &t.body, compound);
            let handlers = crate::compat::cpp_try!(self.handlers(&src_try.get().handlers));
            try_block.set_list(|t| &t.handlers, handlers);
            result.set_child_cell(|b| &b.try_block, Some(try_block.publish_derived()));
        }
        self.state.bodies_ = saved;
        Ok(Some(result.publish_ref()))
    }
    pub(super) fn init_declarators<'src: 'ident>(
        &mut self,
        list: &'src ListLink<InitDeclarator>,
    ) -> Result<ArenaSlice<'out, InitDeclarator>, CloneFailure<E>> {
        if list.empty() {
            return Ok(ArenaSlice::from_list_link(list));
        }
        let mut out = crate::compat::cpp_try!(self.arena.alloc_copied_slice(list.as_slice()));
        for (dst, src) in out.iter_mut().zip(list.iter()) {
            dst.set_link_graph(|d| &d.declared, None);
            if let Some(d_node) = src.declarator.get()
                && !self.is_plain_declarator(d_node.get())
            {
                let declarator = crate::compat::cpp_try!(self.declarator(Some(d_node)));
                dst.set_ref(|d| &d.declarator, declarator);
            }
            if let Some(init_node) = src.initializer.get() {
                let init = init_node.get();
                if !init.expression.is_null() || !init.arguments.empty() {
                    let initializer = crate::compat::cpp_try!(self.initializer(Some(init_node)));
                    dst.set_ref(|d| &d.initializer, initializer);
                }
            }
        }
        Ok(out.publish())
    }
    #[inline(never)]
    pub(in super::super) fn enum_specifier<'src: 'ident>(
        &mut self,
        specifier: Option<RefNode<'src, EnumSpecifier>>,
    ) -> Result<Option<RefNode<'out, EnumSpecifier>>, CloneFailure<E>> {
        let Some(specifier_node) = specifier else {
            return Ok(None);
        };
        let mut result = crate::compat::cpp_try!(self.arena.copy_ref(specifier_node));
        let specifier = specifier_node.get();
        let name = crate::compat::cpp_try!(self.opt_name(specifier.name.get(), true));
        result.set_ref(|e| &e.name, name);
        let underlying = crate::compat::cpp_try!(self.opt_type_id(specifier.underlying.get()));
        result.set_ref(|e| &e.underlying, underlying);
        let attributes = crate::compat::cpp_try!(self.attributes(specifier.attributes.get()));
        result.set_ref_cell(|e| &e.attributes, attributes);
        if !specifier.enumerators.empty() {
            let mut items =
                crate::compat::cpp_try!(self.arena.copy_slice(specifier.enumerators.as_slice()));
            for (dst, src) in items.iter_mut().zip(specifier.enumerators.iter()) {
                let value = crate::compat::cpp_try!(self.opt_expr(src.value.get()));
                dst.set_child(|e| &e.value, value);
            }
            result.set_list_cell(|e| &e.enumerators, items.publish());
        }
        Ok(Some(result.publish_ref()))
    }
    #[inline(never)]
    pub(in super::super) fn class_specifier<'src: 'ident>(
        &mut self,
        specifier: Option<RefNode<'src, ClassSpecifier>>,
    ) -> Result<Option<RefNode<'out, ClassSpecifier>>, CloneFailure<E>> {
        let Some(specifier_node) = specifier else {
            return Ok(None);
        };
        let mut result = crate::compat::cpp_try!(self.arena.copy_ref(specifier_node));
        let specifier = specifier_node.get();
        if let Some(name_node) = specifier.name.get()
            && !self.is_plain_ident_name(name_node.get(), true)
        {
            let name = crate::compat::cpp_try!(self.name(Some(name_node), true));
            result.set_ref(|c| &c.name, name);
        }
        if !specifier.bases.empty() {
            let bases = crate::compat::cpp_try!(self.bases(&specifier.bases));
            result.set_list(|c| &c.bases, bases);
        }
        if !specifier.members.empty() {
            let members = crate::compat::cpp_try!(self.clone_decl_list(&specifier.members));
            result.set_opt_child_list(|c| &c.members, members);
        }
        if let Some(attrs) = specifier.attributes.get() {
            let attributes = crate::compat::cpp_try!(self.attribute_list(attrs));
            result.set_ref(|c| &c.attributes, attributes);
        }
        result.storage.clear();
        Ok(Some(result.publish_ref()))
    }
}
