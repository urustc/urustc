//! Translation of dev/src/syntax/ast_clone.cpp.
//! Safe arena-scoped AST cloning using `DiscardArena`, `DraftNode`, `DraftVal`,
//! `DraftSlice`, `Node`, and `RefNode`. Collect-only copies are discarded on
//! normal exit of `DiscardArena::discard_scope`, and source failures
//! intentionally skip later restorations (matching C++).
#![forbid(unsafe_code)]
use super::ast_clone_h::{CloneFailure, CloneState, CloneThrown, SyntaxCloner};
use super::ast_h::*;
use super::identifier_table_h::Identifier;
use super::small_list_h::SmallList;
use super::token_kind_h::{IsAssignmentOperator, TokenKind};
use crate::compat::arena_h::{DiscardArena, DraftSlice};
use crate::compat::arena_slice::ArenaSlice;
use crate::compat::node::Must as _;
use crate::compat::node::{Child, DraftNode, DraftVal, Node, OptChild, OptRef, RefNode};
use crate::compat::{BadAlloc, CppDefault, vector};
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::ptr;

/// Borrowed instantiation callbacks. The implementation owns neither the cloner
/// nor its arena and must not reenter them. Lookup/renaming follow source order.
pub trait PackExpander<'ident> {
    type Error;
    fn pack_length(&mut self, name: &'ident Identifier) -> Result<i32, Self::Error>;
    fn element_name(
        &mut self,
        name: &'ident Identifier,
        index: u32,
    ) -> Result<&'ident Identifier, Self::Error>;
    fn mismatch(&mut self, location: u32) -> Result<(), Self::Error>;
    // The protected, nonvirtual C++ destructor has an empty body. The borrowed
    // interface never deletes its implementation; its concrete owner drops it.
    #[inline]
    fn destroy(&mut self) {}
}

// The local C++ virtual interface carries the enclosing callback error type;
// this zero-sized marker introduces no owned state or allocation.
struct DeferredPacks<E>(PhantomData<E>);
impl<'ident, E> PackExpander<'ident> for DeferredPacks<E> {
    type Error = E;
    fn pack_length(&mut self, _: &'ident Identifier) -> Result<i32, E> {
        Ok(-1)
    }
    fn element_name(&mut self, name: &'ident Identifier, _: u32) -> Result<&'ident Identifier, E> {
        Ok(name)
    }
    fn mismatch(&mut self, _: u32) -> Result<(), E> {
        Ok(())
    }
}

/// Borrowed cloner view over `CloneState` and a `DiscardArena<'out>`, allowing
/// `pattern_packs` to rebind the arena to a rank-2 `'tmp` discard scope while
/// keeping `'ident: 'out` implied by `_outlives`.
pub(super) struct Cloner<'c, 'out, 'exp, 'ident, E> {
    pub(super) state: &'c mut CloneState<'exp, 'ident, E>,
    pub(super) arena: &'c mut DiscardArena<'out>,
    pub(super) in_nested: bool,
    _outlives: PhantomData<&'out &'ident ()>,
}

#[derive(Clone, Copy)]
struct OptIdentSlot<'ident>(Option<&'ident Identifier>);

impl CppDefault for OptIdentSlot<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

enum EitherRef<'src, 'out, T> {
    Shared(RefNode<'src, T>),
    Owned(DraftNode<'out, T>),
}

impl<'src: 'out, 'out, T> EitherRef<'src, 'out, T> {
    #[inline(always)]
    fn publish(self) -> RefNode<'out, T> {
        match self {
            Self::Shared(node) => node,
            Self::Owned(draft) => draft.publish_ref(),
        }
    }
}

struct ClonedTypeId<'src, 'out> {
    node: EitherRef<'src, 'out, TypeId>,
    declarator: Option<RefNode<'out, Declarator>>,
}

#[inline(always)]
fn opt_ref_draft<'out, T>(target: Option<RefNode<'out, T>>) -> DraftVal<'out, OptRef<T>> {
    let mut slot: DraftVal<'out, OptRef<T>> = DraftVal::zeroed();
    slot.set_ref(|x| x, target);
    slot
}

fn declarator_name<'a>(
    mut declarator: Option<RefNode<'a, Declarator>>,
) -> Option<RefNode<'a, Name>> {
    while let Some(current) = declarator {
        let current = current.get();
        if let Some(name) = current.name.get() {
            return Some(name);
        }
        declarator = current.nested.get();
    }
    None
}

fn declarator_unqualified_ident<'a>(
    mut declarator: Option<RefNode<'a, Declarator>>,
) -> Option<&'a Identifier> {
    while let Some(current) = declarator {
        let current = current.get();
        let Some(name) = current.name.get() else {
            declarator = current.nested.get();
            continue;
        };
        let name = name.get();
        if name.qualified() || name.last_component().kind != NameComponentKind::Identifier {
            declarator = current.nested.get();
            continue;
        }
        return name.last_component().identifier();
    }
    None
}

// The copy is not published while the lambda policy demands its fields.
// Its draft handle is held here, alongside the cloner and the linked source.
pub(super) struct LambdaAssembly<'call, 'c, 'src, 'out, 'exp, 'ident, E> {
    cloner: &'call mut Cloner<'c, 'out, 'exp, 'ident, E>,
    source: Node<'src, LambdaExpr>,
    output: DraftNode<'out, LambdaExpr>,
}

// The replacement column is private until the completed list's copy is
// published. Every recursive demand can rewind only its own later storage.
pub(super) struct LambdaTemplateAssembly<'call, 'c, 'src, 'out, 'exp, 'ident, E> {
    cloner: &'call mut Cloner<'c, 'out, 'exp, 'ident, E>,
    source: RefNode<'src, TemplateParameterList>,
    changed: Option<DraftSlice<'out, OptRef<TemplateParameter>>>,
}

impl<'c, 'out, 'exp, 'ident: 'out, E: CloneThrown> Cloner<'c, 'out, 'exp, 'ident, E> {
    #[inline(never)]
    pub(super) fn begin_lambda<'call, 'src: 'ident>(
        &'call mut self,
        source: Node<'src, LambdaExpr>,
    ) -> Result<LambdaAssembly<'call, 'c, 'src, 'out, 'exp, 'ident, E>, CloneFailure<E>> {
        let output = crate::compat::cpp_try!(self.arena.copy_node(source));
        Ok(LambdaAssembly {
            cloner: self,
            source,
            output,
        })
    }

    pub(super) fn begin_lambda_template<'call, 'src: 'ident>(
        &'call mut self,
        source: RefNode<'src, TemplateParameterList>,
    ) -> LambdaTemplateAssembly<'call, 'c, 'src, 'out, 'exp, 'ident, E> {
        LambdaTemplateAssembly {
            cloner: self,
            source,
            changed: None,
        }
    }

    #[inline(never)]
    pub(super) fn shadow_lambda_declarator<'src: 'ident>(
        &mut self,
        declarator: RefNode<'_, Declarator>,
        source_parameters: Option<RefNode<'src, ParameterClause>>,
    ) -> Result<(), CloneFailure<E>> {
        if self.state.expander_.is_none() {
            return Ok(());
        }
        let Some(cloned_id) = declarator_unqualified_ident(Some(declarator)) else {
            return Ok(());
        };
        let target = ptr::from_ref(cloned_id);
        let mut found = None;
        if let Some(params) = source_parameters {
            for entry in &params.get().parameters {
                if let Some(param) = entry.get()
                    && let Some(src_id) = declarator_unqualified_ident(param.get().declarator.get())
                    && ptr::eq(src_id, target)
                {
                    found = Some(src_id);
                    break;
                }
            }
        }
        if let Some(id) = self.recover_ident(target, found) {
            crate::compat::cpp_try!(self.shadow_ident(id, -2));
        }
        Ok(())
    }
}

impl<'c, 'src: 'ident, 'out, 'exp, 'ident: 'out, E: CloneThrown>
    LambdaAssembly<'_, 'c, 'src, 'out, 'exp, 'ident, E>
{
    pub(super) fn cloner(&mut self) -> &mut Cloner<'c, 'out, 'exp, 'ident, E> {
        self.cloner
    }

    #[inline(never)]
    pub(super) fn captures(&mut self) -> Result<(), CloneFailure<E>> {
        let captures = crate::compat::cpp_try!(self.cloner.captures(&self.source.get().captures));
        self.output.set_list(|l| &l.captures, captures);
        Ok(())
    }

    #[inline(never)]
    pub(super) fn template_parameters(&mut self) -> Result<(), CloneFailure<E>> {
        let list = crate::compat::cpp_try!(
            self.cloner
                .lambda_template_parameters(self.source.get().template_parameters.get())
        );
        self.output.set_ref(|l| &l.template_parameters, list);
        Ok(())
    }

    #[inline(never)]
    pub(super) fn parameter_clauses(&mut self) -> Result<(), CloneFailure<E>> {
        let params = crate::compat::cpp_try!(
            self.cloner
                .opt_parameter_clause(self.source.get().parameters.get())
        );
        self.output.set_ref(|l| &l.parameters, params);
        let generic = crate::compat::cpp_try!(
            self.cloner
                .opt_parameter_clause(self.source.get().generic_parameters.get())
        );
        self.output.set_ref(|l| &l.generic_parameters, generic);
        Ok(())
    }

    #[inline(never)]
    pub(super) fn parameter_packs(&mut self, packs: usize) -> Result<(), CloneFailure<E>> {
        assert!(
            packs <= self.cloner.state.parameter_packs_.len(),
            "lambda pack range"
        );
        self.output.set_ref(
            |l| &l.pattern_parameters,
            self.source.get().parameters.get(),
        );
        let copied = crate::compat::cpp_try!(self.cloner.copied_parameter_packs(packs));
        self.output.set_list(|l| &l.parameter_packs, copied);
        Ok(())
    }

    #[inline(never)]
    pub(super) fn with_parameters<R>(
        &mut self,
        visit: impl FnOnce(
            &mut Cloner<'c, 'out, 'exp, 'ident, E>,
            Option<RefNode<'_, ParameterClause>>,
            Option<RefNode<'src, ParameterClause>>,
        ) -> R,
    ) -> R {
        let parameters = self.output.parameters.get();
        let source_parameters = self.source.get().parameters.get();
        visit(self.cloner, parameters, source_parameters)
    }

    #[inline(never)]
    pub(super) fn noexcept_operand(&mut self) -> Result<(), CloneFailure<E>> {
        let operand = crate::compat::cpp_try!(
            self.cloner
                .opt_expr(self.source.get().noexcept_operand.get())
        );
        self.output.set_child(|l| &l.noexcept_operand, operand);
        Ok(())
    }

    #[inline(never)]
    pub(super) fn throw_types(&mut self) -> Result<(), CloneFailure<E>> {
        let slice = self.source.get().throw_types.as_slice();
        let mut iter = slice.iter();
        let mut i = 0usize;
        while let Some(original) = iter.next() {
            let ty = crate::compat::cpp_try!(self.cloner.opt_type_id(original.get()));
            if ty.map_or(ptr::null_mut(), RefNode::as_ptr) != original.ptr() {
                let mut changed = crate::compat::cpp_try!(self.cloner.arena.copy_link_slice(slice));
                let mut dst_iter = changed.iter_mut().skip(i);
                if let Some(first) = dst_iter.next() {
                    first.set_ref(|x| x, ty);
                }
                for (slot, orig) in dst_iter.zip(iter) {
                    let next_ty = crate::compat::cpp_try!(self.cloner.opt_type_id(orig.get()));
                    slot.set_ref(|x| x, next_ty);
                }
                self.output
                    .set_opt_ref_list(|l| &l.throw_types, changed.publish());
                break;
            }
            i += 1;
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn trailing_and_attributes(&mut self) -> Result<(), CloneFailure<E>> {
        let trailing =
            crate::compat::cpp_try!(self.cloner.type_id(self.source.get().trailing.get()));
        self.output.set_ref(|l| &l.trailing, trailing);
        let attributes =
            crate::compat::cpp_try!(self.cloner.attributes(self.source.get().attributes.get()));
        self.output.set_ref(|l| &l.attributes, attributes);
        Ok(())
    }

    #[inline(never)]
    pub(super) fn constraints(&mut self) -> Result<(), CloneFailure<E>> {
        let Some(source) = self.source.get().constraints.get() else {
            return Ok(());
        };
        let mut copy = crate::compat::cpp_try!(self.cloner.arena.copy_ref(source));
        let head = crate::compat::cpp_try!(
            self.cloner
                .deferred_constraint_policy(source.get().head.get())
        );
        copy.set_child(|c| &c.head, head);
        let trailing = crate::compat::cpp_try!(
            self.cloner
                .deferred_constraint_policy(source.get().trailing.get())
        );
        copy.set_child(|c| &c.trailing, trailing);
        self.output
            .set_ref(|l| &l.constraints, Some(copy.publish_ref()));
        Ok(())
    }

    #[inline(never)]
    pub(super) fn body(&mut self) -> Result<(), CloneFailure<E>> {
        let body = crate::compat::cpp_try!(self.cloner.compound(self.source.get().body.get()));
        self.output.set_child_cell(|l| &l.body, body);
        Ok(())
    }

    pub(super) fn finish(self) -> Node<'out, LambdaExpr> {
        self.output.publish_derived()
    }
}

impl<'c, 'src: 'ident, 'out, 'exp, 'ident: 'out, E: CloneThrown>
    LambdaTemplateAssembly<'_, 'c, 'src, 'out, 'exp, 'ident, E>
{
    pub(super) fn cloner(&mut self) -> &mut Cloner<'c, 'out, 'exp, 'ident, E> {
        self.cloner
    }

    #[inline(never)]
    pub(super) fn parameter(
        &mut self,
        index: u32,
        after_head: impl FnOnce(
            &mut Cloner<'c, 'out, 'exp, 'ident, E>,
            RefNode<'src, TemplateParameter>,
        ) -> Result<(), CloneFailure<E>>,
    ) -> Result<(), CloneFailure<E>> {
        let original = self.source.get().parameters.get(index).must().get().must();
        let original_rec = original.get();
        let mut output = DraftVal::copy_of_ref_node(original);
        let specifiers =
            crate::compat::cpp_try!(self.cloner.opt_specifiers(original_rec.specifiers.view()));
        output.set_list(|p| &p.specifiers, specifiers);
        let declaration =
            crate::compat::cpp_try!(self.cloner.declarator(original_rec.declarator.get()));
        let declaration = crate::compat::cpp_try!(
            self.cloner
                .restored_parameter_name(declaration, original_rec.declarator.get())
        );
        output.set_ref(|p| &p.declarator, declaration);
        let parameters = crate::compat::cpp_try!(
            self.cloner
                .lambda_template_parameters(original_rec.parameters.get())
        );
        output.set_ref(|p| &p.parameters, parameters);
        crate::compat::cpp_try!(after_head(self.cloner, original));
        let default_type =
            crate::compat::cpp_try!(self.cloner.type_id(original_rec.default_type.get()));
        output.set_ref(|p| &p.default_type, default_type);
        let default_value =
            crate::compat::cpp_try!(self.cloner.expr(original_rec.default_value.get()));
        output.set_child(|p| &p.default_value, default_value);
        if output.specifiers.as_ptr() == original_rec.specifiers.as_ptr()
            && output.declarator.ptr() == original_rec.declarator.ptr()
            && output.default_type.ptr() == original_rec.default_type.ptr()
            && output.default_value.ptr() == original_rec.default_value.ptr()
            && output.parameters.ptr() == original_rec.parameters.ptr()
        {
            return Ok(());
        }
        if self.changed.is_none() {
            self.changed = Some(crate::compat::cpp_try!(
                self.cloner
                    .arena
                    .copy_link_slice(self.source.get().parameters.as_slice())
            ));
        }
        let copy = crate::compat::cpp_try!(self.cloner.arena.alloc_draft(output)).publish_ref();
        self.changed
            .as_mut()
            .must()
            .set_ref(index as usize, Some(copy));
        Ok(())
    }

    #[inline(never)]
    pub(super) fn finish(self) -> Result<RefNode<'out, TemplateParameterList>, CloneFailure<E>> {
        let Some(changed) = self.changed else {
            return Ok(self.source);
        };
        let mut output = crate::compat::cpp_try!(self.cloner.arena.copy_ref(self.source));
        output.set_opt_ref_list(|l| &l.parameters, changed.publish());
        Ok(output.publish_ref())
    }
}

impl<'out, 'exp, 'ident: 'out, E: CloneThrown> SyntaxCloner<'out, 'exp, 'ident, E> {
    #[inline(always)]
    fn view(&mut self) -> Cloner<'_, 'out, 'exp, 'ident, E> {
        Cloner {
            state: &mut self.state_,
            arena: &mut self.arena_,
            in_nested: false,
            _outlives: PhantomData,
        }
    }

    #[inline(never)]
    pub fn attributes<'src: 'ident>(
        &mut self,
        list: Option<RefNode<'src, Attribute>>,
    ) -> Result<Option<RefNode<'out, Attribute>>, CloneFailure<E>> {
        self.view().attributes(list)
    }

    #[inline(never)]
    pub fn name<'src: 'ident>(
        &mut self,
        name: Option<RefNode<'src, Name>>,
        leading: bool,
    ) -> Result<Option<RefNode<'out, Name>>, CloneFailure<E>> {
        self.view().opt_name(name, leading)
    }

    #[inline(never)]
    pub fn collect_packs<'src: 'ident>(
        &mut self,
        expr: Option<Node<'src, Expr>>,
        out: &mut Vec<&'ident Identifier>,
        mut nested: Option<&mut Vec<&'ident Identifier>>,
    ) -> Result<(), CloneFailure<E>> {
        let saved = self.state_.collecting_.replace(std::mem::take(out));
        let had_nested = nested.is_some();
        self.state_.nested_ = nested.as_mut().map(|v| std::mem::take(*v));
        self.state_.expansions_ = 0;
        self.state_.pack_sizes_ = 0;
        self.state_.this_uses_ = 0;
        let res = self.view().expr(expr);
        if let Some(collected) = self.state_.collecting_.take() {
            *out = collected;
        }
        if let Some(target) = nested
            && let Some(collected_nested) = self.state_.nested_.take()
        {
            *target = collected_nested;
        }
        match res {
            Ok(_) => {
                self.state_.collecting_ = saved;
                self.state_.nested_ = None;
                Ok(())
            }
            Err(err) => {
                // Preserve C++ non-null collector pointers on failure without
                // allocating (Vec::new() makes 0 heap requests).
                self.state_.collecting_ = Some(Vec::new());
                if had_nested {
                    self.state_.nested_ = Some(Vec::new());
                }
                Err(err)
            }
        }
    }

    #[inline(never)]
    pub fn element_expr<'src: 'ident>(
        &mut self,
        expr: Option<Node<'src, Expr>>,
        renames: &[(&'ident Identifier, &'ident Identifier)],
    ) -> Result<Option<Node<'out, Expr>>, CloneFailure<E>> {
        crate::compat::cpp_try!(vector::reserve(&mut self.state_.renames_, renames.len()));
        self.state_.renames_.clear();
        for &(from, to) in renames {
            self.state_.renames_.push((Some(from), Some(to)));
        }
        let result = crate::compat::cpp_try!(self.view().expr(expr));
        self.state_.renames_.clear();
        Ok(result)
    }

    #[inline(never)]
    pub fn type_id<'src: 'ident>(
        &mut self,
        ty: Option<RefNode<'src, TypeId>>,
    ) -> Result<Option<RefNode<'out, TypeId>>, CloneFailure<E>> {
        self.view().opt_type_id(ty)
    }

    #[inline(never)]
    pub fn parameter_clause<'src: 'ident>(
        &mut self,
        clause: Option<RefNode<'src, ParameterClause>>,
    ) -> Result<Option<RefNode<'out, ParameterClause>>, CloneFailure<E>> {
        self.view().opt_parameter_clause(clause)
    }

    #[inline(never)]
    pub fn declarator<'src: 'ident>(
        &mut self,
        declarator: Option<RefNode<'src, Declarator>>,
    ) -> Result<Option<RefNode<'out, Declarator>>, CloneFailure<E>> {
        self.view().opt_declarator(declarator)
    }

    #[inline(never)]
    pub fn initializer<'src: 'ident>(
        &mut self,
        initializer: Option<RefNode<'src, Initializer>>,
    ) -> Result<Option<RefNode<'out, Initializer>>, CloneFailure<E>> {
        self.view().opt_initializer(initializer)
    }

    #[inline(never)]
    pub fn expr<'src: 'ident>(
        &mut self,
        expr: Option<Node<'src, Expr>>,
    ) -> Result<Option<Node<'out, Expr>>, CloneFailure<E>> {
        self.view().expr(expr)
    }

    #[inline(never)]
    pub fn stmt<'src: 'ident>(
        &mut self,
        stmt: Option<Node<'src, Stmt>>,
    ) -> Result<Option<Node<'out, Stmt>>, CloneFailure<E>> {
        self.view().stmt(stmt)
    }

    #[inline(never)]
    pub fn body<'src: 'ident>(
        &mut self,
        body: Option<RefNode<'src, FunctionBody>>,
    ) -> Result<Option<RefNode<'out, FunctionBody>>, CloneFailure<E>> {
        self.view().body(body)
    }

    #[inline(never)]
    pub fn enum_specifier<'src: 'ident>(
        &mut self,
        specifier: Option<RefNode<'src, EnumSpecifier>>,
    ) -> Result<Option<RefNode<'out, EnumSpecifier>>, CloneFailure<E>> {
        self.view().enum_specifier(specifier)
    }

    #[inline(never)]
    pub fn class_specifier<'src: 'ident>(
        &mut self,
        specifier: Option<RefNode<'src, ClassSpecifier>>,
    ) -> Result<Option<RefNode<'out, ClassSpecifier>>, CloneFailure<E>> {
        self.view().class_specifier(specifier)
    }

    #[inline(never)]
    pub fn decl<'src: 'ident>(
        &mut self,
        decl: Option<Node<'src, Decl>>,
    ) -> Result<Option<Node<'out, Decl>>, CloneFailure<E>> {
        self.view().decl(decl)
    }
}

fn IsPackArgument(argument: &TemplateArgument) -> bool {
    argument.pack
        || argument.r#type.get().is_some_and(|ty| {
            ty.declarator
                .get()
                .is_some_and(|declarator| declarator.pack.get() != PackPosition::None)
        })
}

#[inline(always)]
fn is_plain_abstract_declarator(d: &Declarator) -> bool {
    d.name.is_null()
        && d.nested.is_null()
        && d.suffixes.empty()
        && d.attributes.is_null()
        && (d.pointers.empty() || d.pointers.as_slice().iter().all(|p| p.class_name.is_null()))
}

enum PatternWalk<'src> {
    Expr(Option<Node<'src, Expr>>),
    TemplateArg(&'src TemplateArgument),
    TypeId(RefNode<'src, TypeId>),
    Parameter(
        RefNode<'src, ParameterDeclaration>,
        RefNode<'src, Declarator>,
    ),
    Name(Option<RefNode<'src, Name>>),
    MemInit(&'src MemInitializer),
    Attribute(&'src Attribute),
}

impl<'out, 'exp, 'ident: 'out, E: CloneThrown> Cloner<'_, 'out, 'exp, 'ident, E> {
    #[cold]
    #[inline(never)]
    pub(super) fn clone_constraint_with_pack_policy<'src: 'ident>(
        &mut self,
        source: Option<Node<'src, Expr>>,
        defer_packs: bool,
    ) -> Result<Option<Node<'out, Expr>>, CloneFailure<E>> {
        if !defer_packs {
            return self.opt_expr(source);
        }
        let mut packs = DeferredPacks::<E>(PhantomData);
        let mut deferred_state = CloneState {
            shadows_: Vec::new(),
            this_uses_: 0,
            pack_sizes_: 0,
            nested_: None,
            expansions_: 0,
            parameter_packs_: Vec::new(),
            collecting_: None,
            renames_: Vec::new(),
            expander_: Some(&mut packs),
            collecting_expansion_: false,
            bodies_: self.state.bodies_,
        };
        crate::compat::cpp_try!(vector::assign_copy(
            &mut deferred_state.renames_,
            &self.state.renames_
        ));
        let mut deferred = Cloner {
            state: &mut deferred_state,
            arena: self.arena,
            in_nested: false,
            _outlives: PhantomData,
        };
        deferred.opt_expr(source)
    }

    #[inline(always)]
    fn opt_expr<'src: 'ident>(
        &mut self,
        expr: Option<Node<'src, Expr>>,
    ) -> Result<Option<Node<'out, Expr>>, CloneFailure<E>> {
        match expr {
            Some(expr) => self.expr(Some(expr)),
            None => Ok(None),
        }
    }

    #[inline(always)]
    fn opt_stmt<'src: 'ident>(
        &mut self,
        stmt: Option<Node<'src, Stmt>>,
    ) -> Result<Option<Node<'out, Stmt>>, CloneFailure<E>> {
        match stmt {
            Some(stmt) => self.stmt(Some(stmt)),
            None => Ok(None),
        }
    }

    #[inline(always)]
    fn opt_decl<'src: 'ident>(
        &mut self,
        decl: Option<Node<'src, Decl>>,
    ) -> Result<Option<Node<'out, Decl>>, CloneFailure<E>> {
        match decl {
            Some(decl) => self.decl(Some(decl)),
            None => Ok(None),
        }
    }

    #[inline]
    pub(super) fn attributes<'src: 'ident>(
        &mut self,
        list: Option<RefNode<'src, Attribute>>,
    ) -> Result<Option<RefNode<'out, Attribute>>, CloneFailure<E>> {
        match list {
            Some(list) => self.attribute_list(list),
            None => Ok(None),
        }
    }

    pub(super) fn copy_restored_lambda_declarator<'src: 'out>(
        &mut self,
        source: RefNode<'out, Declarator>,
        name: Option<RefNode<'src, Name>>,
        nested: Option<RefNode<'out, Declarator>>,
    ) -> Result<RefNode<'out, Declarator>, BadAlloc> {
        let mut result = crate::compat::cpp_try!(self.arena.copy_ref(source));
        result.set_ref(|d| &d.name, name);
        result.set_ref(|d| &d.nested, nested);
        Ok(result.publish_ref())
    }

    fn clone_ref_list<'src: 'ident, T: 'out>(
        &mut self,
        list: &'src OptRefList<T>,
        each: CloneOne<'src, 'out, Self, T, E>,
    ) -> Result<ArenaSlice<'out, OptRef<T>>, CloneFailure<E>> {
        let slice = list.as_slice();
        let mut iter = slice.iter();
        let mut i = 0usize;
        while let Some(original) = iter.next() {
            let item = crate::compat::cpp_try!(each(self, original.get()));
            if item.map_or(ptr::null_mut(), RefNode::as_ptr) != original.ptr() {
                let mut out = crate::compat::cpp_try!(self.arena.alloc_copied_links(slice));
                let mut dst_iter = out.iter_mut().skip(i);
                if let Some(first) = dst_iter.next() {
                    first.set_ref(|x| x, item);
                }
                for (slot, orig) in dst_iter.zip(iter) {
                    let next_item = crate::compat::cpp_try!(each(self, orig.get()));
                    slot.set_ref(|x| x, next_item);
                }
                return Ok(out.publish());
            }
            i += 1;
        }
        Ok(ArenaSlice::<OptRef<T>>::from_opt_ref_list(list))
    }

    #[inline(never)]
    fn clone_decl_list<'src: 'ident>(
        &mut self,
        list: &'src OptChildList<Decl>,
    ) -> Result<ArenaSlice<'out, OptChild<Decl>>, CloneFailure<E>> {
        let slice = list.as_slice();
        let mut iter = slice.iter();
        let mut i = 0usize;
        while let Some(original) = iter.next() {
            let Some(decl_node) = original.get() else {
                i += 1;
                continue;
            };
            if matches!(
                decl_node.kind,
                DeclKind::Empty
                    | DeclKind::Asm
                    | DeclKind::Access
                    | DeclKind::NamespaceAlias
                    | DeclKind::UsingDirective
            ) {
                i += 1;
                continue;
            }
            let item = crate::compat::cpp_try!(self.decl(Some(decl_node)));
            if item.map_or(ptr::null_mut(), Node::as_ptr) != decl_node.as_ptr() {
                let mut out = crate::compat::cpp_try!(self.arena.alloc_copied_links(slice));
                let mut dst_iter = out.iter_mut().skip(i);
                if let Some(first) = dst_iter.next() {
                    first.set_child(|x| x, item);
                }
                for (slot, orig) in dst_iter.zip(iter) {
                    let Some(next_decl) = orig.get() else {
                        continue;
                    };
                    if matches!(
                        next_decl.kind,
                        DeclKind::Empty
                            | DeclKind::Asm
                            | DeclKind::Access
                            | DeclKind::NamespaceAlias
                            | DeclKind::UsingDirective
                    ) {
                        continue;
                    }
                    let next_item = crate::compat::cpp_try!(self.decl(Some(next_decl)));
                    slot.set_child(|x| x, next_item);
                }
                return Ok(out.publish());
            }
            i += 1;
        }
        Ok(ArenaSlice::<OptChild<Decl>>::from_opt_child_list(list))
    }

    #[inline(always)]
    fn opt_exprs<'src: 'ident>(
        &mut self,
        list: &'src [OptChild<Expr>],
    ) -> Result<ArenaSlice<'out, OptChild<Expr>>, CloneFailure<E>> {
        if list.is_empty() {
            return Ok(ArenaSlice::from_slice(list));
        }
        self.exprs(list)
    }

    #[inline(never)]
    fn exprs<'src: 'ident>(
        &mut self,
        list: &'src [OptChild<Expr>],
    ) -> Result<ArenaSlice<'out, OptChild<Expr>>, CloneFailure<E>> {
        if list.is_empty() {
            return Ok(ArenaSlice::from_slice(list));
        }
        if self.state.expander_.is_some() && self.state.collecting_.is_none() {
            for item in list {
                if item
                    .get()
                    .is_some_and(|expr| expr.kind == ExprKind::PackExpansion)
                {
                    return self.expanded_exprs(list);
                }
            }
        }
        let mut out = crate::compat::cpp_try!(self.arena.alloc_copied_links(list));
        for (slot, item) in out.iter_mut().zip(list.iter()) {
            let cloned = crate::compat::cpp_try!(self.opt_expr(item.get()));
            slot.set_child(|x| x, cloned);
        }
        Ok(out.publish())
    }

    #[cold]
    #[inline(never)]
    fn collect_pack_template_arg<'src: 'ident>(
        &mut self,
        original: &'src TemplateArgument,
    ) -> Result<(), CloneFailure<E>> {
        self.nested_expansion(|s| {
            crate::compat::cpp_try!(s.opt_type_id(original.r#type.get()));
            crate::compat::cpp_try!(s.opt_expr(original.expression.get()));
            Ok(())
        })
    }

    #[cold]
    #[inline(never)]
    fn component_slow<'src: 'ident>(
        &mut self,
        input: &'src NameComponent,
        out: &mut DraftVal<'out, NameComponent>,
        leading: bool,
    ) -> Result<bool, CloneFailure<E>> {
        let mut changed = false;
        if self.state.expander_.is_some() && leading && input.kind == NameComponentKind::Identifier
        {
            if self.state.collecting_.is_some() {
                if let Some(id) = input.identifier() {
                    crate::compat::cpp_try!(self.collect_pack_name(id));
                }
            } else if !self.state.renames_.is_empty()
                && let Some(id) = input.identifier()
                && let Some(element) = self.renamed(id)
            {
                out.set_tagged_a(|c| &c.head, Some(element));
                changed = true;
            }
        }
        if input.kind == NameComponentKind::Conversion {
            let conversion = crate::compat::cpp_try!(self.opt_type_id(input.conversion()));
            out.set_tagged_r1(|c| &c.head, conversion);
            changed = changed || out.conversion_ptr() != input.conversion_ptr();
        } else if input.kind == NameComponentKind::Decltype
            || (input.kind == NameComponentKind::Destructor && input.destructor_decltype)
        {
            let operand = crate::compat::cpp_try!(self.opt_expr(input.decltype_operand()));
            out.set_tagged_n2(|c| &c.head, operand);
            changed = true;
        }
        if input.arguments.empty() {
            return Ok(changed);
        }
        if self.state.expander_.is_some() && self.state.collecting_.is_none() {
            for argument in input.arguments.iter() {
                if IsPackArgument(argument) {
                    let expanded =
                        crate::compat::cpp_try!(self.expanded_arguments(&input.arguments));
                    out.set_list(|c| &c.arguments, expanded);
                    out.update_tagged_head(|c| &c.head, |h| h.expanded = true);
                    return Ok(true);
                }
            }
        }
        let mut arguments =
            crate::compat::cpp_try!(self.arena.alloc_copied_slice(input.arguments.as_slice()));
        let mut arguments_changed = false;
        for (item, original) in arguments.iter_mut().zip(input.arguments.iter()) {
            if self.state.collecting_.is_some() && IsPackArgument(original) {
                crate::compat::cpp_try!(self.collect_pack_template_arg(original));
                continue;
            }
            if let Some(ty_node) = original.r#type.get() {
                let ty = crate::compat::cpp_try!(self.opt_type_id(Some(ty_node)));
                if ty.map_or(ptr::null_mut(), RefNode::as_ptr) != ty_node.as_ptr() {
                    item.set_ref(|a| &a.r#type, ty);
                    arguments_changed = true;
                }
            }
            if let Some(expr_node) = original.expression.get() {
                let expr = crate::compat::cpp_try!(self.expr(Some(expr_node)));
                item.set_child(|a| &a.expression, expr);
                if expr.is_some() {
                    arguments_changed = true;
                }
            }
        }
        if arguments_changed {
            out.set_list(|c| &c.arguments, arguments.publish());
        }
        Ok(changed || arguments_changed)
    }

    #[inline(always)]
    fn can_skip_leading_ident(&self, name: &Name, leading: bool) -> bool {
        !leading
            || (self.state.collecting_.is_none() && self.state.renames_.is_empty())
            || self.state.expander_.is_none()
            || name.global
    }

    #[inline(always)]
    fn is_plain_ident_name(&self, name: &Name, leading: bool) -> bool {
        let len = name.components.len();
        if len == 1 {
            let Some(c0) = name.components.get(0) else {
                return false;
            };
            c0.kind == NameComponentKind::Identifier
                && c0.arguments.empty()
                && self.can_skip_leading_ident(name, leading)
        } else if len == 2 {
            let Some(c0) = name.components.get(0) else {
                return false;
            };
            let Some(c1) = name.components.get(1) else {
                return false;
            };
            c0.kind == NameComponentKind::Identifier
                && c0.arguments.empty()
                && c1.kind == NameComponentKind::Identifier
                && c1.arguments.empty()
                && self.can_skip_leading_ident(name, leading)
        } else {
            false
        }
    }

    #[inline(always)]
    fn is_plain_declarator(&self, d: &Declarator) -> bool {
        d.nested.is_null()
            && d.suffixes.empty()
            && d.attributes.is_null()
            && (d.pointers.empty() || d.pointers.as_slice().iter().all(|p| p.class_name.is_null()))
            && d.name
                .get()
                .is_none_or(|n| self.is_plain_ident_name(n.get(), true))
    }

    #[inline(always)]
    fn is_plain_specifiers(&self, list: ArenaSlice<'_, DeclSpecifier>) -> bool {
        if list.is_empty() {
            return true;
        }
        for input in list.as_slice() {
            let kind = input.kind;
            if kind == DeclSpecKind::Keyword {
                if !input.operand_ptr().is_null() {
                    return false;
                }
            } else if kind == DeclSpecKind::Name {
                if let Some(n) = input.name()
                    && !self.is_plain_ident_name(n.get(), true)
                {
                    return false;
                }
            } else {
                return false;
            }
        }
        true
    }

    #[inline(always)]
    fn opt_type_id_hot<'src: 'ident>(
        &mut self,
        ty_node: RefNode<'src, TypeId>,
    ) -> Result<Option<RefNode<'out, TypeId>>, CloneFailure<E>> {
        let ty = ty_node.get();
        if ty
            .declarator
            .get()
            .is_none_or(|d| is_plain_abstract_declarator(d.get()))
            && self.is_plain_specifiers(ty.specifiers.view())
        {
            return Ok(Some(ty_node));
        }
        self.type_id(Some(ty_node))
    }

    #[inline(always)]
    pub(super) fn opt_name<'src: 'ident>(
        &mut self,
        name: Option<RefNode<'src, Name>>,
        leading: bool,
    ) -> Result<Option<RefNode<'out, Name>>, CloneFailure<E>> {
        let Some(name_node) = name else {
            return Ok(None);
        };
        if self.is_plain_ident_name(name_node.get(), leading) {
            return Ok(Some(name_node));
        }
        self.name(Some(name_node), leading)
    }

    #[inline(never)]
    fn finish_name<'src: 'ident>(
        &mut self,
        name_node: RefNode<'src, Name>,
        components: DraftSlice<'out, NameComponent>,
    ) -> Result<Option<RefNode<'out, Name>>, CloneFailure<E>> {
        let mut result = crate::compat::cpp_try!(self.arena.copy_ref(name_node));
        result.set_list(|n| &n.components, components.publish());
        Ok(Some(result.publish_ref()))
    }

    #[inline(never)]
    fn ensure_name_components<'o, 'src: 'out>(
        components: &'o mut Option<DraftSlice<'out, NameComponent>>,
        arena: &mut DiscardArena<'out>,
        comp_slice: &'src [NameComponent],
        i: usize,
    ) -> Result<Option<&'o mut DraftVal<'out, NameComponent>>, CloneFailure<E>> {
        let slice = match components {
            Some(slice) => slice,
            None => components.insert(crate::compat::cpp_try!(
                arena.alloc_copied_slice(comp_slice)
            )),
        };
        Ok(slice.as_mut_slice().get_mut(i))
    }

    #[inline(never)]
    pub(super) fn name<'src: 'ident>(
        &mut self,
        name: Option<RefNode<'src, Name>>,
        leading: bool,
    ) -> Result<Option<RefNode<'out, Name>>, CloneFailure<E>> {
        let Some(name_node) = name else {
            return Ok(None);
        };
        let name = name_node.get();
        let comp_slice = name.components.as_slice();
        let mut components: Option<DraftSlice<'out, NameComponent>> = None;
        let mut lead = leading && !name.global;
        for (i, input) in comp_slice.iter().enumerate() {
            if input.kind == NameComponentKind::Identifier {
                let mut renamed_id: Option<&'ident Identifier> = None;
                if lead && self.state.expander_.is_some() {
                    if self.state.collecting_.is_some() {
                        if let Some(id) = input.identifier() {
                            crate::compat::cpp_try!(self.collect_pack_name(id));
                        }
                    } else if !self.state.renames_.is_empty()
                        && let Some(id) = input.identifier()
                    {
                        renamed_id = self.renamed(id);
                    }
                }
                if input.arguments.empty() {
                    if let Some(element) = renamed_id
                        && let Some(slot) = crate::compat::cpp_try!(Self::ensure_name_components(
                            &mut components,
                            self.arena,
                            comp_slice,
                            i,
                        ))
                    {
                        slot.set_tagged_a(|c| &c.head, Some(element));
                    }
                    lead = false;
                    continue;
                }
                let arg_slice = input.arguments.as_slice();
                if self.state.expander_.is_some() && self.state.collecting_.is_none() {
                    let mut has_pack = false;
                    for argument in arg_slice {
                        if IsPackArgument(argument) {
                            has_pack = true;
                            break;
                        }
                    }
                    if has_pack {
                        let expanded =
                            crate::compat::cpp_try!(self.expanded_arguments(&input.arguments));
                        if let Some(slot) = crate::compat::cpp_try!(Self::ensure_name_components(
                            &mut components,
                            self.arena,
                            comp_slice,
                            i,
                        )) {
                            if let Some(element) = renamed_id {
                                slot.set_tagged_a(|c| &c.head, Some(element));
                            }
                            slot.set_list(|c| &c.arguments, expanded);
                            slot.update_tagged_head(|c| &c.head, |h| h.expanded = true);
                        }
                        lead = false;
                        continue;
                    }
                }
                let mut arguments =
                    crate::compat::cpp_try!(self.arena.alloc_copied_slice(arg_slice));
                let mut arguments_changed = false;
                let collecting = self.state.collecting_.is_some();
                for (item, original) in arguments.iter_mut().zip(arg_slice.iter()) {
                    if collecting && IsPackArgument(original) {
                        crate::compat::cpp_try!(self.collect_pack_template_arg(original));
                        continue;
                    }
                    if let Some(ty_node) = original.r#type.get() {
                        let ty = crate::compat::cpp_try!(self.opt_type_id_hot(ty_node));
                        if ty.map_or(ptr::null_mut(), RefNode::as_ptr) != ty_node.as_ptr() {
                            item.set_ref(|a| &a.r#type, ty);
                            arguments_changed = true;
                        }
                    }
                    if let Some(expr_node) = original.expression.get() {
                        let expr = crate::compat::cpp_try!(self.expr(Some(expr_node)));
                        item.set_child(|a| &a.expression, expr);
                        if expr.is_some() {
                            arguments_changed = true;
                        }
                    }
                }
                if (renamed_id.is_some() || arguments_changed)
                    && let Some(slot) = crate::compat::cpp_try!(Self::ensure_name_components(
                        &mut components,
                        self.arena,
                        comp_slice,
                        i,
                    ))
                {
                    if let Some(element) = renamed_id {
                        slot.set_tagged_a(|c| &c.head, Some(element));
                    }
                    if arguments_changed {
                        slot.set_list(|c| &c.arguments, arguments.publish());
                    }
                }
                lead = false;
                continue;
            }
            if input.arguments.empty()
                && input.kind != NameComponentKind::Conversion
                && input.kind != NameComponentKind::Decltype
                && !(input.kind == NameComponentKind::Destructor && input.destructor_decltype)
            {
                lead = false;
                continue;
            }
            let mut item = DraftVal::copy_of(input);
            let changed = crate::compat::cpp_try!(self.component_slow(input, &mut item, lead));
            if changed
                && let Some(slot) = crate::compat::cpp_try!(Self::ensure_name_components(
                    &mut components,
                    self.arena,
                    comp_slice,
                    i,
                ))
            {
                *slot = item;
            }
            lead = false;
        }
        match components {
            None => Ok(Some(name_node)),
            Some(components) => self.finish_name(name_node, components),
        }
    }

    fn length(&mut self, name: &'ident Identifier) -> Result<i32, CloneFailure<E>> {
        for &(shadow, count) in self.state.shadows_.iter().rev() {
            if shadow.is_some_and(|s| ptr::eq(s, name)) {
                return Ok(count);
            }
        }
        let name_ptr = ptr::from_ref(name);
        for pack in self.state.parameter_packs_.iter().rev() {
            if pack.first == name_ptr {
                return Ok(pack.second as i32);
            }
        }
        self.state
            .expander_
            .as_deref_mut()
            .must()
            .pack_length(name)
            .map_err(CloneFailure::Expansion)
    }

    #[inline(never)]
    fn collect_pack_name(&mut self, name: &'ident Identifier) -> Result<(), CloneFailure<E>> {
        let count = crate::compat::cpp_try!(self.length(name));
        if count >= 0 || (count == -2 && self.state.collecting_expansion_) {
            let collecting = self.state.collecting_.as_mut().must();
            if !collecting.iter().any(|&item| ptr::eq(item, name)) {
                crate::compat::cpp_try!(vector::push(collecting, name));
            }
        }
        Ok(())
    }

    fn renamed(&self, name: &Identifier) -> Option<&'ident Identifier> {
        for &(from, to) in &self.state.renames_ {
            if from.is_some_and(|f| ptr::eq(f, name)) {
                return to;
            }
        }
        None
    }

    fn recover_ident<'src: 'ident>(
        &self,
        target: *const Identifier,
        fallback: Option<&'src Identifier>,
    ) -> Option<&'ident Identifier> {
        if let Some(id) = fallback
            && ptr::eq(id, target)
        {
            return Some(id);
        }
        for &(_, to) in &self.state.renames_ {
            if let Some(id) = to
                && ptr::eq(id, target)
            {
                return Some(id);
            }
        }
        None
    }

    #[inline(never)]
    fn pattern_packs<'src: 'ident>(
        &mut self,
        walk: PatternWalk<'src>,
        packs: &mut Vec<&'ident Identifier>,
        location: u32,
    ) -> Result<i32, CloneFailure<E>> {
        let saved_in_nested = self.in_nested;
        let (saved_collecting, saved_nested) = if saved_in_nested {
            let cur = self.state.collecting_.replace(std::mem::take(packs));
            (None, std::mem::replace(&mut self.state.nested_, cur))
        } else {
            (self.state.collecting_.replace(std::mem::take(packs)), None)
        };
        let saved_expansion = self.state.collecting_expansion_;
        let mut saved_renames = Vec::new();
        std::mem::swap(&mut saved_renames, &mut self.state.renames_);
        self.state.collecting_expansion_ = true;
        let walk_res = self.arena.discard_scope(|tmp| {
            let mut sub = Cloner {
                state: self.state,
                arena: tmp,
                in_nested: false,
                _outlives: PhantomData,
            };
            match walk {
                PatternWalk::Expr(expr) => {
                    crate::compat::cpp_try!(sub.opt_expr(expr));
                }
                PatternWalk::TemplateArg(argument) => {
                    crate::compat::cpp_try!(sub.opt_type_id(argument.r#type.get()));
                    crate::compat::cpp_try!(sub.opt_expr(argument.expression.get()));
                }
                PatternWalk::TypeId(syntax) => {
                    crate::compat::cpp_try!(sub.type_id(Some(syntax)));
                }
                PatternWalk::Parameter(parameter, declarator_node) => {
                    crate::compat::cpp_try!(sub.opt_specifiers(parameter.get().specifiers.view()));
                    let shadows = sub.state.shadows_.len();
                    crate::compat::cpp_try!(sub.shadow(Some(declarator_node), -1));
                    crate::compat::cpp_try!(sub.declarator(Some(declarator_node)));
                    sub.state.shadows_.truncate(shadows);
                }
                PatternWalk::Name(name) => {
                    crate::compat::cpp_try!(sub.name(name, true));
                }
                PatternWalk::MemInit(initializer) => {
                    crate::compat::cpp_try!(sub.name(initializer.name.get(), true));
                    crate::compat::cpp_try!(sub.opt_exprs(initializer.arguments.as_slice()));
                    crate::compat::cpp_try!(sub.opt_expr(initializer.list.get().map(Node::upcast)));
                }
                PatternWalk::Attribute(list) => {
                    crate::compat::cpp_try!(sub.opt_type_id(list.r#type()));
                    crate::compat::cpp_try!(sub.opt_expr(list.expression.get()));
                }
            }
            Ok(())
        });
        if let Err(err) = walk_res {
            if saved_in_nested {
                let nested_vec = std::mem::replace(&mut self.state.nested_, saved_nested);
                self.state.collecting_ = nested_vec;
            } else if saved_collecting.is_some() {
                self.state.collecting_ = saved_collecting;
            }
            return Err(err);
        }
        *packs = self.state.collecting_.take().unwrap_or_default();
        if saved_in_nested {
            let nested_vec = std::mem::replace(&mut self.state.nested_, saved_nested);
            self.state.collecting_ = nested_vec;
        } else {
            self.state.collecting_ = saved_collecting;
        }
        self.state.collecting_expansion_ = saved_expansion;
        std::mem::swap(&mut self.state.renames_, &mut saved_renames);
        if packs.is_empty() {
            return Ok(-1);
        }
        for &pack in packs.iter() {
            if crate::compat::cpp_try!(self.length(pack)) < 0 {
                return Ok(-1);
            }
        }
        let count = crate::compat::cpp_try!(self.length(packs[0]));
        for &pack in packs.iter() {
            if crate::compat::cpp_try!(self.length(pack)) != count {
                crate::compat::cpp_try!(
                    self.state
                        .expander_
                        .as_deref_mut()
                        .must()
                        .mismatch(location)
                        .map_err(CloneFailure::Expansion)
                );
            }
        }
        Ok(count)
    }

    fn shadow_ident(&mut self, id: &'ident Identifier, length: i32) -> Result<(), CloneFailure<E>> {
        if self.state.expander_.is_none() {
            return Ok(());
        }
        if length == -2 || crate::compat::cpp_try!(self.length(id)) >= 0 {
            crate::compat::cpp_try!(vector::push(&mut self.state.shadows_, (Some(id), length)));
        }
        Ok(())
    }

    pub(super) fn shadow<'src: 'ident>(
        &mut self,
        declarator: Option<RefNode<'src, Declarator>>,
        length: i32,
    ) -> Result<(), CloneFailure<E>> {
        if self.state.expander_.is_none() {
            return Ok(());
        }
        if let Some(id) = declarator_unqualified_ident(declarator) {
            crate::compat::cpp_try!(self.shadow_ident(id, length));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn shadow_template_packs<'src: 'ident>(
        &mut self,
        list: Option<RefNode<'src, TemplateParameterList>>,
    ) -> Result<(), CloneFailure<E>> {
        if self.state.expander_.is_none() {
            return Ok(());
        }
        let Some(list) = list else {
            return Ok(());
        };
        for entry in list.get().parameters.iter() {
            let parameter = entry.get().must();
            let parameter_rec = parameter.get();
            if !parameter_rec.is_pack() {
                continue;
            }
            if parameter_rec.kind == TemplateParameterKind::NonType {
                crate::compat::cpp_try!(self.shadow(parameter_rec.declarator.get(), -2));
            } else if let Some(name) = parameter_rec.name.get() {
                crate::compat::cpp_try!(vector::push(&mut self.state.shadows_, (Some(name), -2)));
            }
        }
        Ok(())
    }

    fn nested_expansion(
        &mut self,
        walk: impl FnOnce(&mut Self) -> Result<(), CloneFailure<E>>,
    ) -> Result<(), CloneFailure<E>> {
        self.state.expansions_ = self.state.expansions_.wrapping_add(1);
        if self.in_nested {
            return walk(self);
        }
        if self.state.nested_.is_none() {
            return Ok(());
        }
        std::mem::swap(&mut self.state.collecting_, &mut self.state.nested_);
        self.in_nested = true;
        let res = walk(self);
        self.in_nested = false;
        std::mem::swap(&mut self.state.collecting_, &mut self.state.nested_);
        res
    }

    #[inline(never)]
    fn rename_to(
        &mut self,
        packs: &[&'ident Identifier],
        index: u32,
    ) -> Result<(), CloneFailure<E>> {
        self.state.renames_.clear();
        for &pack in packs {
            let element = crate::compat::cpp_try!(
                self.state
                    .expander_
                    .as_deref_mut()
                    .must()
                    .element_name(pack, index)
                    .map_err(CloneFailure::Expansion)
            );
            crate::compat::cpp_try!(vector::push(
                &mut self.state.renames_,
                (Some(pack), Some(element))
            ));
        }
        Ok(())
    }

    #[inline(never)]
    fn expanded_exprs<'src: 'ident>(
        &mut self,
        list: &'src [OptChild<Expr>],
    ) -> Result<ArenaSlice<'out, OptChild<Expr>>, CloneFailure<E>> {
        let mut out: Vec<Option<Node<'out, Expr>>> = Vec::new();
        for entry in list {
            let Some(item) = entry.get() else {
                crate::compat::cpp_try!(vector::push(&mut out, None));
                continue;
            };
            if item.kind != ExprKind::PackExpansion {
                let cloned = crate::compat::cpp_try!(self.expr(Some(item)));
                crate::compat::cpp_try!(vector::push(&mut out, cloned));
                continue;
            }
            let pattern = item.cast::<PackExpansionExpr>().get().pattern.get();
            let mut packs = Vec::new();
            let count = crate::compat::cpp_try!(self.pattern_packs(
                PatternWalk::Expr(pattern),
                &mut packs,
                item.location,
            ));
            if count < 0 {
                let cloned = crate::compat::cpp_try!(self.expr(Some(item)));
                crate::compat::cpp_try!(vector::push(&mut out, cloned));
                continue;
            }
            let mut saved = Vec::new();
            std::mem::swap(&mut saved, &mut self.state.renames_);
            for i in 0..count {
                crate::compat::cpp_try!(self.rename_to(&packs, i as u32));
                let cloned = crate::compat::cpp_try!(self.expr(pattern));
                crate::compat::cpp_try!(vector::push(&mut out, cloned));
            }
            std::mem::swap(&mut self.state.renames_, &mut saved);
        }
        if out.is_empty() {
            return Ok(ArenaSlice::empty());
        }
        Ok(crate::compat::cpp_try!(
            self.arena.copy_opt_child_slice(&out)
        ))
    }

    #[cold]
    #[inline(never)]
    fn expanded_fold<'src: 'ident>(
        &mut self,
        fold: Node<'src, FoldExpr>,
    ) -> Result<Option<Node<'out, Expr>>, CloneFailure<E>> {
        let fold = fold.get();
        let mut pattern = fold.pattern.get();
        let mut init = fold.init.get();
        let mut right = fold.right;
        let mut packs = Vec::new();
        let mut count = crate::compat::cpp_try!(self.pattern_packs(
            PatternWalk::Expr(pattern),
            &mut packs,
            fold.base_.location,
        ));
        if count < 0 && init.is_some() {
            packs.clear();
            count = crate::compat::cpp_try!(self.pattern_packs(
                PatternWalk::Expr(init),
                &mut packs,
                fold.base_.location,
            ));
            if count >= 0 {
                std::mem::swap(&mut pattern, &mut init);
                right = false;
            }
        }
        if count < 0 {
            return Ok(None);
        }
        let mut elements: Vec<Option<Node<'out, Expr>>> = Vec::new();
        let mut saved = Vec::new();
        std::mem::swap(&mut saved, &mut self.state.renames_);
        for i in 0..count {
            crate::compat::cpp_try!(self.rename_to(&packs, i as u32));
            let cloned = crate::compat::cpp_try!(self.expr(pattern));
            crate::compat::cpp_try!(vector::push(&mut elements, cloned));
        }
        std::mem::swap(&mut self.state.renames_, &mut saved);
        let mut accumulated = if init.is_some() {
            crate::compat::cpp_try!(self.expr(init))
        } else {
            None
        };
        if accumulated.is_none() && elements.is_empty() {
            if fold.op == TokenKind::OP_COMMA {
                let mut specifier =
                    crate::compat::cpp_try!(self.arena.alloc_zeroed::<DeclSpecifier>());
                specifier.update_tagged_head(
                    |s| &s.head,
                    |h| {
                        h.kind = DeclSpecKind::Keyword;
                        h.keyword = TokenKind::KW_VOID;
                        h.location = fold.base_.location;
                    },
                );
                let mut cast =
                    crate::compat::cpp_try!(self.arena.alloc_zeroed::<FunctionalCastExpr>());
                cast.sub_mut(|c| &c.base_)
                    .set(|b| &b.kind, ExprKind::FunctionalCast);
                cast.sub_mut(|c| &c.base_)
                    .set(|b| &b.location, fold.base_.location);
                cast.set_list(|c| &c.r#type, specifier.into_single_slice());
                cast.set_opt_child_list(|c| &c.arguments, ArenaSlice::empty());
                cast.set_child(|c| &c.braced, None);
                return Ok(Some(cast.publish_derived().upcast()));
            }
            if fold.op != TokenKind::OP_LAND && fold.op != TokenKind::OP_LOR {
                return Ok(None);
            }
            let mut literal =
                crate::compat::cpp_try!(self.arena.alloc_zeroed::<KeywordLiteralExpr>());
            literal
                .sub_mut(|l| &l.base_)
                .set(|b| &b.kind, ExprKind::KeywordLiteral);
            literal
                .sub_mut(|l| &l.base_)
                .set(|b| &b.location, fold.base_.location);
            literal.set(
                |l| &l.keyword,
                if fold.op == TokenKind::OP_LAND {
                    TokenKind::KW_TRUE
                } else {
                    TokenKind::KW_FALSE
                },
            );
            return Ok(Some(literal.publish_derived().upcast()));
        }
        let assignment = fold.op != TokenKind::OP_COMMA && IsAssignmentOperator(fold.op);
        let apply = |arena: &mut DiscardArena<'out>,
                     left: Option<Node<'out, Expr>>,
                     right_operand: Option<Node<'out, Expr>>|
         -> Result<Option<Node<'out, Expr>>, CloneFailure<E>> {
            let mut node = crate::compat::cpp_try!(arena.alloc_zeroed::<BinaryExpr>());
            node.sub_mut(|n| &n.base_).set(
                |b| &b.kind,
                if assignment {
                    ExprKind::Assign
                } else {
                    ExprKind::Binary
                },
            );
            node.sub_mut(|n| &n.base_)
                .set(|b| &b.location, fold.base_.location);
            node.set(|n| &n.op, fold.op);
            node.set(|n| &n.alternative, false);
            node.set_child(|n| &n.left, left);
            node.set_child(|n| &n.right, right_operand);
            Ok(Some(node.publish_derived().upcast()))
        };
        if right {
            if accumulated.is_none() {
                accumulated = elements.pop().unwrap();
            }
            for i in (0..elements.len()).rev() {
                accumulated = crate::compat::cpp_try!(apply(self.arena, elements[i], accumulated));
            }
        } else {
            let mut first = 0;
            if accumulated.is_none() {
                accumulated = elements[first];
                first += 1;
            }
            for &element in &elements[first..] {
                accumulated = crate::compat::cpp_try!(apply(self.arena, accumulated, element));
            }
        }
        let accumulated = accumulated.must();
        let mut paren = crate::compat::cpp_try!(
            self.arena
                .alloc_derived_with_child::<ParenExpr, _>(|p| &p.inner, accumulated)
        );
        paren
            .sub_mut(|p| &p.base_)
            .set(|b| &b.kind, ExprKind::Paren);
        paren
            .sub_mut(|p| &p.base_)
            .set(|b| &b.location, fold.base_.location);
        Ok(Some(paren.publish_derived().upcast()))
    }

    #[inline(never)]
    fn expanded_arguments<'src: 'ident>(
        &mut self,
        list: &'src ListLink<TemplateArgument>,
    ) -> Result<ArenaSlice<'out, TemplateArgument>, CloneFailure<E>> {
        let mut out = Vec::<DraftVal<'out, TemplateArgument>>::new();
        for argument in list.iter() {
            if !IsPackArgument(argument) {
                let mut item = DraftVal::copy_of(argument);
                let ty = crate::compat::cpp_try!(self.opt_type_id(argument.r#type.get()));
                item.set_ref(|a| &a.r#type, ty);
                let expr = crate::compat::cpp_try!(self.expr(argument.expression.get()));
                item.set_child(|a| &a.expression, expr);
                crate::compat::cpp_try!(vector::push(&mut out, item));
                continue;
            }
            let mut packs = Vec::new();
            let location = if let Some(ty) = argument.r#type.get() {
                ty.location
            } else {
                argument.expression.get().must().location
            };
            let count = crate::compat::cpp_try!(self.pattern_packs(
                PatternWalk::TemplateArg(argument),
                &mut packs,
                location,
            ));
            if count < 0 {
                let mut item = DraftVal::copy_of(argument);
                let ty = crate::compat::cpp_try!(self.opt_type_id(argument.r#type.get()));
                item.set_ref(|a| &a.r#type, ty);
                let expr = crate::compat::cpp_try!(self.expr(argument.expression.get()));
                item.set_child(|a| &a.expression, expr);
                crate::compat::cpp_try!(vector::push(&mut out, item));
                continue;
            }
            let mut saved = Vec::new();
            std::mem::swap(&mut saved, &mut self.state.renames_);
            for i in 0..count {
                crate::compat::cpp_try!(self.rename_to(&packs, i as u32));
                let mut item = DraftVal::copy_of(argument);
                item.set(|a| &a.pack, false);
                let ty = match crate::compat::cpp_try!(self.type_id_draft(argument.r#type.get())) {
                    Some(cloned) => {
                        if let Some(pattern_declarator) = cloned.declarator
                            && pattern_declarator.pack.get() != PackPosition::None
                        {
                            let mut type_id = match cloned.node {
                                EitherRef::Shared(r) => {
                                    crate::compat::cpp_try!(self.arena.copy_ref(r))
                                }
                                EitherRef::Owned(d) => d,
                            };
                            let copied =
                                crate::compat::cpp_try!(self.arena.copy_ref(pattern_declarator));
                            copied.pack.set(PackPosition::None);
                            type_id.set_ref(|t| &t.declarator, Some(copied.publish_ref()));
                            Some(type_id.publish_ref())
                        } else {
                            Some(cloned.node.publish())
                        }
                    }
                    None => None,
                };
                item.set_ref(|a| &a.r#type, ty);
                let expr = crate::compat::cpp_try!(self.expr(argument.expression.get()));
                item.set_child(|a| &a.expression, expr);
                crate::compat::cpp_try!(vector::push(&mut out, item));
            }
            std::mem::swap(&mut self.state.renames_, &mut saved);
        }
        if out.is_empty() {
            return Ok(ArenaSlice::empty());
        }
        Ok(crate::compat::cpp_try!(self.arena.copy_drafts(&mut out)))
    }

    #[cold]
    #[inline(never)]
    fn expanded_type_ids<'src: 'ident>(
        &mut self,
        list: &'src OptRefList<TypeId>,
    ) -> Result<ArenaSlice<'out, OptRef<TypeId>>, CloneFailure<E>> {
        let mut out = SmallList::<DraftVal<'out, OptRef<TypeId>>, 4>::new();
        for entry in list.iter() {
            let syntax = entry.get().must();
            if syntax
                .get()
                .declarator
                .get()
                .is_none_or(|declarator| declarator.pack.get() == PackPosition::None)
            {
                let value = crate::compat::cpp_try!(self.opt_type_id(Some(syntax)));
                crate::compat::cpp_try!(out.push(opt_ref_draft(value)));
                continue;
            }
            let mut packs = Vec::new();
            let count = crate::compat::cpp_try!(self.pattern_packs(
                PatternWalk::TypeId(syntax),
                &mut packs,
                syntax.location,
            ));
            if count < 0 {
                let value = crate::compat::cpp_try!(self.opt_type_id(Some(syntax)));
                crate::compat::cpp_try!(out.push(opt_ref_draft(value)));
                continue;
            }
            let mut saved = Vec::new();
            std::mem::swap(&mut saved, &mut self.state.renames_);
            for i in 0..count {
                crate::compat::cpp_try!(self.rename_to(&packs, i as u32));
                let cloned = crate::compat::cpp_try!(self.type_id_draft(Some(syntax))).must();
                let mut element = match cloned.node {
                    EitherRef::Shared(r) => crate::compat::cpp_try!(self.arena.copy_ref(r)),
                    EitherRef::Owned(d) => d,
                };
                let pattern_declarator = cloned.declarator.must();
                let declarator = crate::compat::cpp_try!(self.arena.copy_ref(pattern_declarator));
                declarator.pack.set(PackPosition::None);
                element.set_ref(|t| &t.declarator, Some(declarator.publish_ref()));
                crate::compat::cpp_try!(out.push(opt_ref_draft(Some(element.publish_ref()))));
            }
            std::mem::swap(&mut self.state.renames_, &mut saved);
        }
        let values = out.as_mut_slice();
        if values.is_empty() {
            return Ok(ArenaSlice::empty());
        }
        Ok(crate::compat::cpp_try!(self.arena.copy_link_drafts(values)))
    }

    #[inline(never)]
    fn parameter_element<'src: 'ident>(
        &mut self,
        parameter: RefNode<'src, ParameterDeclaration>,
    ) -> Result<RefNode<'out, ParameterDeclaration>, CloneFailure<E>> {
        let mut result = crate::compat::cpp_try!(self.arena.copy_ref(parameter));
        // Each expansion may itself contain a function parameter pack.
        let enclosing_packs = self.state.parameter_packs_.len();
        let parameter = parameter.get();
        let specifiers = crate::compat::cpp_try!(self.specifiers(parameter.specifiers.view(), 0));
        result.set_list_cell(|p| &p.specifiers, specifiers);
        let declarator =
            match crate::compat::cpp_try!(self.declarator_draft(parameter.declarator.get())) {
                Some(EitherRef::Shared(r)) => {
                    crate::compat::cpp_try!(self.arena.copy_ref(r))
                }
                Some(EitherRef::Owned(d)) => d,
                None => unreachable!("pack parameter without declarator"),
            };
        declarator.pack.set(PackPosition::None);
        result.set_ref_cell(|p| &p.declarator, Some(declarator.publish_ref()));
        let default_argument =
            crate::compat::cpp_try!(self.opt_initializer(parameter.default_argument.get()));
        self.state.parameter_packs_.truncate(enclosing_packs);
        result.set_ref(|p| &p.default_argument, default_argument);
        Ok(result.publish_ref())
    }

    #[inline(never)]
    fn expanded_parameters<'src: 'ident>(
        &mut self,
        list: &'src OptRefList<ParameterDeclaration>,
        mut shadow_idents: Option<&mut SmallList<OptIdentSlot<'ident>, 16>>,
    ) -> Result<ArenaSlice<'out, OptRef<ParameterDeclaration>>, CloneFailure<E>> {
        let mut out: Vec<Option<RefNode<'out, ParameterDeclaration>>> = Vec::new();
        for entry in list.iter() {
            let parameter = entry.get().must();
            let declarator = parameter.get().declarator.get();
            if declarator.is_none_or(|d| d.pack.get() == PackPosition::None) {
                let cloned = crate::compat::cpp_try!(self.parameter(Some(parameter)));
                if let Some(ref mut idents) = shadow_idents
                    && let Some(cloned_p) = cloned
                    && cloned_p
                        .get()
                        .declarator
                        .get()
                        .is_none_or(|d| d.pack.get() == PackPosition::None)
                    && let Some(cid) = declarator_unqualified_ident(cloned_p.get().declarator.get())
                {
                    let src_id = declarator_unqualified_ident(parameter.get().declarator.get());
                    let recovered = self.recover_ident(ptr::from_ref(cid), src_id);
                    crate::compat::cpp_try!(idents.push(OptIdentSlot(recovered)));
                }
                crate::compat::cpp_try!(vector::push(&mut out, cloned));
                continue;
            }
            let declarator_node = declarator.must();
            let mut packs = Vec::new();
            let count = crate::compat::cpp_try!(self.pattern_packs(
                PatternWalk::Parameter(parameter, declarator_node),
                &mut packs,
                parameter.location,
            ));
            if count < 0 {
                let cloned = crate::compat::cpp_try!(self.parameter(Some(parameter)));
                crate::compat::cpp_try!(vector::push(&mut out, cloned));
                continue;
            }
            let mut id: Option<&'ident Identifier> = None;
            let mut d = Some(declarator_node);
            while let Some(cur) = d
                && id.is_none()
            {
                let cur = cur.get();
                if let Some(name) = cur.name.get()
                    && name.last_component().kind == NameComponentKind::Identifier
                {
                    id = name.get().last_component().identifier();
                }
                d = cur.nested.get();
            }
            let mut saved = Vec::new();
            std::mem::swap(&mut saved, &mut self.state.renames_);
            for i in 0..count {
                crate::compat::cpp_try!(self.rename_to(&packs, i as u32));
                let mut element_ident: Option<&'ident Identifier> = None;
                if let Some(id) = id {
                    let element = crate::compat::cpp_try!(
                        self.state
                            .expander_
                            .as_deref_mut()
                            .must()
                            .element_name(id, i as u32)
                            .map_err(CloneFailure::Expansion)
                    );
                    element_ident = Some(element);
                    crate::compat::cpp_try!(vector::push(
                        &mut self.state.renames_,
                        (Some(id), Some(element)),
                    ));
                }
                let cloned = crate::compat::cpp_try!(self.parameter_element(parameter));
                if let Some(ref mut idents) = shadow_idents
                    && let Some(cid) = declarator_unqualified_ident(cloned.get().declarator.get())
                {
                    let recovered = if let Some(el) = element_ident
                        && ptr::eq(el, cid)
                    {
                        Some(el)
                    } else {
                        let src_id = declarator_unqualified_ident(parameter.get().declarator.get());
                        self.recover_ident(ptr::from_ref(cid), src_id)
                    };
                    crate::compat::cpp_try!(idents.push(OptIdentSlot(recovered)));
                }
                crate::compat::cpp_try!(vector::push(&mut out, Some(cloned)));
            }
            std::mem::swap(&mut self.state.renames_, &mut saved);
            crate::compat::cpp_try!(vector::push(
                &mut self.state.parameter_packs_,
                ParameterPack {
                    first: id.map_or(ptr::null(), ptr::from_ref),
                    second: count as u32,
                },
            ));
        }
        if out.is_empty() {
            return Ok(ArenaSlice::empty());
        }
        Ok(crate::compat::cpp_try!(self.arena.copy_opt_ref_slice(&out)))
    }

    #[inline(never)]
    fn bases<'src: 'ident>(
        &mut self,
        list: &'src ListLink<BaseSpecifier>,
    ) -> Result<ArenaSlice<'out, BaseSpecifier>, CloneFailure<E>> {
        let mut out = Vec::<DraftVal<'out, BaseSpecifier>>::new();
        for base in list.iter() {
            if !base.pack || self.state.expander_.is_none() {
                let mut item = DraftVal::copy_of(base);
                let name = crate::compat::cpp_try!(self.opt_name(base.name.get(), true));
                item.set_ref(|b| &b.name, name);
                crate::compat::cpp_try!(vector::push(&mut out, item));
                continue;
            }
            let mut packs = Vec::new();
            let count = crate::compat::cpp_try!(self.pattern_packs(
                PatternWalk::Name(base.name.get()),
                &mut packs,
                base.location,
            ));
            if count < 0 {
                let mut item = DraftVal::copy_of(base);
                let name = crate::compat::cpp_try!(self.opt_name(base.name.get(), true));
                item.set_ref(|b| &b.name, name);
                crate::compat::cpp_try!(vector::push(&mut out, item));
                continue;
            }
            let mut saved = Vec::new();
            std::mem::swap(&mut saved, &mut self.state.renames_);
            for i in 0..count {
                crate::compat::cpp_try!(self.rename_to(&packs, i as u32));
                let mut item = DraftVal::copy_of(base);
                item.set(|b| &b.pack, false);
                let name = crate::compat::cpp_try!(self.opt_name(base.name.get(), true));
                item.set_ref(|b| &b.name, name);
                crate::compat::cpp_try!(vector::push(&mut out, item));
            }
            std::mem::swap(&mut self.state.renames_, &mut saved);
        }
        if out.is_empty() {
            return Ok(ArenaSlice::empty());
        }
        Ok(crate::compat::cpp_try!(self.arena.copy_drafts(&mut out)))
    }

    #[inline(never)]
    pub(super) fn captures<'src: 'ident>(
        &mut self,
        list: &'src ListLink<LambdaCapture>,
    ) -> Result<ArenaSlice<'out, LambdaCapture>, CloneFailure<E>> {
        let mut initialized = false;
        for capture in list.iter() {
            initialized = initialized || !capture.initializer.is_null();
        }
        if self.state.expander_.is_none() && !initialized {
            return Ok(ArenaSlice::from_list_link(list));
        }
        let mut changes = false;
        for capture in list.iter() {
            changes = changes || !capture.initializer.is_null();
            if self.state.collecting_.is_some() && !capture.initializer.is_null() {
                crate::compat::cpp_try!(self.opt_initializer(capture.initializer.get()));
                continue;
            }
            if capture.kind == TokenKind::KW_THIS || capture.name.is_null() {
                continue;
            }
            let cap_name = capture.name.get().must();
            if self.state.collecting_.is_some() {
                if !capture.pack {
                    crate::compat::cpp_try!(self.collect_pack_name(cap_name));
                }
                continue;
            }
            changes = changes
                || if capture.pack {
                    self.state.expander_.is_some()
                        && crate::compat::cpp_try!(self.length(cap_name)) >= 0
                } else {
                    self.renamed(cap_name).is_some()
                };
        }
        if !changes {
            return Ok(ArenaSlice::from_list_link(list));
        }
        let mut out = Vec::<DraftVal<'out, LambdaCapture>>::new();
        for capture in list.iter() {
            let cap_name = if capture.kind != TokenKind::KW_THIS {
                capture.name.get()
            } else {
                None
            };
            let count = if let Some(name) = cap_name
                && capture.pack
                && self.state.expander_.is_some()
            {
                crate::compat::cpp_try!(self.length(name))
            } else {
                -1
            };
            let init = crate::compat::cpp_try!(self.opt_initializer(capture.initializer.get()));
            if count >= 0 {
                let name = cap_name.must();
                for i in 0..count {
                    let mut item = DraftVal::copy_of(capture);
                    item.set_ref(|c| &c.initializer, init);
                    item.set(|c| &c.pack, false);
                    let element = crate::compat::cpp_try!(
                        self.state
                            .expander_
                            .as_deref_mut()
                            .must()
                            .element_name(name, i as u32)
                            .map_err(CloneFailure::Expansion)
                    );
                    item.set_ident(|c| &c.name, Some(element));
                    crate::compat::cpp_try!(vector::push(&mut out, item));
                }
                continue;
            }
            let mut item = DraftVal::copy_of(capture);
            item.set_ref(|c| &c.initializer, init);
            if let Some(name) = cap_name
                && !capture.pack
                && capture.initializer.is_null()
                && let Some(element) = self.renamed(name)
            {
                item.set_ident(|c| &c.name, Some(element));
            }
            crate::compat::cpp_try!(vector::push(&mut out, item));
        }
        if out.is_empty() {
            return Ok(ArenaSlice::empty());
        }
        Ok(crate::compat::cpp_try!(self.arena.copy_drafts(&mut out)))
    }

    #[inline(never)]
    fn mem_initializers<'src: 'ident>(
        &mut self,
        list: &'src ListLink<MemInitializer>,
    ) -> Result<ArenaSlice<'out, MemInitializer>, CloneFailure<E>> {
        let mut out = Vec::<DraftVal<'out, MemInitializer>>::new();
        for initializer in list.iter() {
            let mut packs = Vec::new();
            let count = if !initializer.pack || self.state.expander_.is_none() {
                -1
            } else {
                crate::compat::cpp_try!(self.pattern_packs(
                    PatternWalk::MemInit(initializer),
                    &mut packs,
                    initializer.location,
                ))
            };
            let mut saved = Vec::new();
            if count >= 0 {
                std::mem::swap(&mut saved, &mut self.state.renames_);
            }
            for i in 0..if count < 0 { 1 } else { count } {
                if count >= 0 {
                    crate::compat::cpp_try!(self.rename_to(&packs, i as u32));
                }
                let mut item = DraftVal::copy_of(initializer);
                if count >= 0 {
                    item.set(|m| &m.pack, false);
                }
                let name = crate::compat::cpp_try!(self.opt_name(initializer.name.get(), true));
                item.set_ref(|m| &m.name, name);
                let arguments =
                    crate::compat::cpp_try!(self.exprs(initializer.arguments.as_slice()));
                item.set_opt_child_list(|m| &m.arguments, arguments);
                let braced =
                    crate::compat::cpp_try!(self.expr(initializer.list.get().map(Node::upcast)))
                        .map(Node::cast::<BracedInitList>);
                item.set_child(|m| &m.list, braced);
                crate::compat::cpp_try!(vector::push(&mut out, item));
            }
            if count >= 0 {
                std::mem::swap(&mut self.state.renames_, &mut saved);
            }
        }
        if out.is_empty() {
            return Ok(ArenaSlice::empty());
        }
        Ok(crate::compat::cpp_try!(self.arena.copy_drafts(&mut out)))
    }

    #[inline(never)]
    fn specifier<'src: 'ident>(
        &mut self,
        input: &'src DeclSpecifier,
        out: &mut DraftVal<'out, DeclSpecifier>,
    ) -> Result<bool, CloneFailure<E>> {
        match input.kind {
            DeclSpecKind::Constinit
            | DeclSpecKind::AtomicQualifier
            | DeclSpecKind::DecltypeAuto
            | DeclSpecKind::CAutoType
            | DeclSpecKind::Mode => Ok(false),
            DeclSpecKind::Keyword => {
                let operand = crate::compat::cpp_try!(self.expr(input.operand()));
                out.set_tagged_n2(|s| &s.head, operand);
                Ok(out.operand_ptr() != input.operand_ptr())
            }
            DeclSpecKind::Name | DeclSpecKind::ConstrainedAuto | DeclSpecKind::Elaborated => {
                let name = crate::compat::cpp_try!(self.opt_name(input.name(), true));
                out.set_tagged_r1(|s| &s.head, name);
                Ok(out.name_ptr() != input.name_ptr())
            }
            DeclSpecKind::Decltype | DeclSpecKind::Vector => {
                let operand = crate::compat::cpp_try!(self.expr(input.operand()));
                out.set_tagged_n2(|s| &s.head, operand);
                Ok(true)
            }
            DeclSpecKind::Class => {
                let class_spec =
                    crate::compat::cpp_try!(self.class_specifier(input.class_specifier()));
                out.set_tagged_r3(|s| &s.head, class_spec);
                Ok(true)
            }
            DeclSpecKind::Enum => {
                let enum_spec =
                    crate::compat::cpp_try!(self.enum_specifier(input.enum_specifier()));
                out.set_tagged_r4(|s| &s.head, enum_spec);
                Ok(out.enum_specifier_ptr() != input.enum_specifier_ptr())
            }
            _ => Ok(false),
        }
    }

    #[inline(always)]
    pub(super) fn opt_specifiers<'src: 'ident>(
        &mut self,
        list: ArenaSlice<'src, DeclSpecifier>,
    ) -> Result<ArenaSlice<'out, DeclSpecifier>, CloneFailure<E>> {
        if list.is_empty() {
            return Ok(list);
        }
        for (i, input) in list.as_slice().iter().enumerate() {
            let kind = input.kind;
            if kind == DeclSpecKind::Keyword {
                if !input.operand_ptr().is_null() {
                    return self.specifiers(list, i);
                }
            } else if kind == DeclSpecKind::Name {
                if let Some(n) = input.name()
                    && !self.is_plain_ident_name(n.get(), true)
                {
                    return self.specifiers(list, i);
                }
            } else {
                return self.specifiers(list, i);
            }
        }
        Ok(list)
    }

    #[cold]
    #[inline(never)]
    fn bit_field_decl<'src: 'ident>(
        &mut self,
        field: Node<'src, BitFieldDecl>,
    ) -> Result<Option<Node<'out, Decl>>, CloneFailure<E>> {
        let mut result = crate::compat::cpp_try!(self.arena.copy_node(field));
        let specifiers =
            crate::compat::cpp_try!(self.opt_specifiers(field.get().base_.specifiers.view()));
        result
            .sub_mut(|f| &f.base_)
            .set_list(|s| &s.specifiers, specifiers);
        let declarators =
            crate::compat::cpp_try!(self.init_declarators(&field.get().base_.declarators));
        result
            .sub_mut(|f| &f.base_)
            .set_list(|s| &s.declarators, declarators);
        let mut widths =
            crate::compat::cpp_try!(self.arena.copy_slice(field.get().widths.as_slice()));
        for (entry, orig) in widths.iter_mut().zip(field.get().widths.iter()) {
            let width = crate::compat::cpp_try!(self.opt_expr(orig.width.get()));
            entry.set_child(|w| &w.width, width);
        }
        result.set_list(|f| &f.widths, widths.publish());
        let attributes =
            crate::compat::cpp_try!(self.attributes(field.get().base_.attributes.get()));
        result
            .sub_mut(|f| &f.base_)
            .set_ref(|s| &s.attributes, attributes);
        Ok(Some(result.publish_derived().upcast().upcast()))
    }

    #[inline(never)]
    pub(super) fn decl<'src: 'ident>(
        &mut self,
        decl: Option<Node<'src, Decl>>,
    ) -> Result<Option<Node<'out, Decl>>, CloneFailure<E>> {
        let Some(decl) = decl else {
            return Ok(None);
        };
        match decl.kind {
            DeclKind::Empty
            | DeclKind::Asm
            | DeclKind::Access
            | DeclKind::NamespaceAlias
            | DeclKind::UsingDirective => Ok(Some(decl)),
            DeclKind::UsingDeclaration => Ok(Some(
                crate::compat::cpp_try!(self.using_declaration(decl.cast::<UsingDecl>())).upcast(),
            )),
            DeclKind::Namespace => {
                let src = decl.cast::<NamespaceDecl>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let declarations =
                    crate::compat::cpp_try!(self.clone_decl_list(&src.get().declarations));
                result.set_opt_child_list(|n| &n.declarations, declarations);
                Ok(Some(result.publish_derived().upcast()))
            }
            DeclKind::Linkage => {
                let src = decl.cast::<LinkageDecl>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let declarations =
                    crate::compat::cpp_try!(self.clone_decl_list(&src.get().declarations));
                result.set_opt_child_list(|l| &l.declarations, declarations);
                Ok(Some(result.publish_derived().upcast()))
            }
            DeclKind::Concept => {
                let src = decl.cast::<ConceptDecl>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let constraint = crate::compat::cpp_try!(self.opt_expr(src.get().constraint.get()));
                result.set_child(|c| &c.constraint, constraint);
                Ok(Some(result.publish_derived().upcast()))
            }
            DeclKind::Alias => {
                let src = decl.cast::<AliasDecl>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                if let Some(ty_node) = src.get().r#type.get() {
                    let ty = crate::compat::cpp_try!(self.opt_type_id_hot(ty_node));
                    result.set_ref(|a| &a.r#type, ty);
                }
                if let Some(attrs) = src.get().attributes.get() {
                    let attributes = crate::compat::cpp_try!(self.attribute_list(attrs));
                    result.set_ref(|a| &a.attributes, attributes);
                }
                result.declared.clear();
                Ok(Some(result.publish_derived().upcast()))
            }
            DeclKind::ExplicitInstantiation => {
                let src = decl.cast::<ExplicitInstantiationDecl>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let inner = crate::compat::cpp_try!(self.opt_decl(src.get().declaration.get()));
                result.set_child(|e| &e.declaration, inner);
                Ok(Some(result.publish_derived().upcast()))
            }
            DeclKind::ConstrainedTemplate | DeclKind::Template => {
                let shadows = self.state.shadows_.len();
                let pattern = decl.cast::<TemplateDecl>();
                if self.state.expander_.is_some()
                    && let Some(params) = pattern.get().parameters.get()
                {
                    crate::compat::cpp_try!(self.shadow_template_packs(Some(params)));
                }
                let result = if decl.kind == DeclKind::ConstrainedTemplate {
                    let src = pattern.cast::<ConstrainedTemplateDecl>();
                    let mut constrained = crate::compat::cpp_try!(self.arena.copy_node(src));
                    let constraint = crate::compat::cpp_try!(
                        self.deferred_constraint_policy(src.get().constraint.get())
                    );
                    constrained.set_child(|c| &c.constraint, constraint);
                    let inner =
                        crate::compat::cpp_try!(self.opt_decl(src.get().base_.declaration.get()));
                    constrained
                        .sub_mut(|c| &c.base_)
                        .set_child(|t| &t.declaration, inner);
                    constrained.publish_derived().upcast().upcast()
                } else {
                    let mut copy = crate::compat::cpp_try!(self.arena.copy_node(pattern));
                    let inner =
                        crate::compat::cpp_try!(self.opt_decl(pattern.get().declaration.get()));
                    copy.set_child(|t| &t.declaration, inner);
                    copy.publish_derived().upcast()
                };
                self.state.shadows_.truncate(shadows);
                Ok(Some(result))
            }
            DeclKind::Class => {
                let src = decl.cast::<ClassDecl>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                crate::compat::cpp_try!(
                    self.specifier(&src.get().specifier, result.sub_mut(|c| &c.specifier))
                );
                Ok(Some(result.publish_derived().upcast()))
            }
            DeclKind::Enum => {
                let src = decl.cast::<EnumDecl>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let enum_spec =
                    crate::compat::cpp_try!(self.enum_specifier(src.get().enum_specifier.get()));
                result.set_ref(|e| &e.enum_specifier, enum_spec);
                Ok(Some(result.publish_derived().upcast()))
            }
            DeclKind::StaticAssert => {
                let assertion = decl.cast::<StaticAssertDecl>();
                if assertion.independent_condition.get() {
                    return Ok(Some(decl));
                }
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(assertion));
                let condition =
                    crate::compat::cpp_try!(self.opt_expr(assertion.get().condition.get()));
                result.set_child(|s| &s.condition, condition);
                Ok(Some(result.publish_derived().upcast()))
            }
            DeclKind::SpecialMember => {
                let packs = self.state.parameter_packs_.len();
                let special = decl.cast::<SpecialMemberDecl>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(special));
                let specifiers =
                    crate::compat::cpp_try!(self.opt_specifiers(special.get().specifiers.view()));
                result.set_list(|s| &s.specifiers, specifiers);
                if let Some(name_node) = special.get().name.get()
                    && !self.is_plain_ident_name(name_node.get(), true)
                {
                    let name = crate::compat::cpp_try!(self.name(Some(name_node), true));
                    result.set_ref(|s| &s.name, name);
                }
                let declarator =
                    crate::compat::cpp_try!(self.opt_declarator(special.get().declarator.get()));
                result.set_ref(|s| &s.declarator, declarator);
                if let Some(init_node) = special.get().initializer.get() {
                    let init = init_node.get();
                    if !init.expression.is_null() || !init.arguments.empty() {
                        let initializer =
                            crate::compat::cpp_try!(self.initializer(Some(init_node)));
                        result.set_ref(|s| &s.initializer, initializer);
                    }
                }
                if self.state.bodies_ && special.definition {
                    let copied = crate::compat::cpp_try!(
                        self.body(Some(RefNode::from_ref(&special.get().body)))
                    )
                    .must();
                    *result.sub_mut(|s| &s.body) = DraftVal::copy_of_ref_node(copied);
                }
                if let Some(attrs) = special.get().attributes.get() {
                    let attributes = crate::compat::cpp_try!(self.attribute_list(attrs));
                    result.set_ref_cell(|s| &s.attributes, attributes);
                }
                result.declared.clear();
                self.state.parameter_packs_.truncate(packs);
                Ok(Some(result.publish_derived().upcast()))
            }
            DeclKind::Function => {
                let packs = self.state.parameter_packs_.len();
                let function = decl.cast::<FunctionDecl>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(function));
                let specifiers =
                    crate::compat::cpp_try!(self.opt_specifiers(function.get().specifiers.view()));
                result.set_list(|f| &f.specifiers, specifiers);
                let declarator =
                    crate::compat::cpp_try!(self.opt_declarator(function.get().declarator.get()));
                result.set_ref(|f| &f.declarator, declarator);
                if self.state.bodies_ {
                    let copied = crate::compat::cpp_try!(
                        self.body(Some(RefNode::from_ref(&function.get().body)))
                    )
                    .must();
                    *result.sub_mut(|f| &f.body) = DraftVal::copy_of_ref_node(copied);
                }
                if let Some(attrs) = function.get().attributes.get() {
                    let attributes = crate::compat::cpp_try!(self.attribute_list(attrs));
                    result.set_ref(|f| &f.attributes, attributes);
                }
                result.declared.clear();
                self.state.parameter_packs_.truncate(packs);
                Ok(Some(result.publish_derived().upcast()))
            }
            DeclKind::DeductionGuide => {
                let packs = self.state.parameter_packs_.len();
                let src = decl.cast::<DeductionGuideDecl>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(src));
                let parameters =
                    crate::compat::cpp_try!(self.opt_parameter_clause(src.get().parameters.get()));
                result.set_ref(|d| &d.parameters, parameters);
                let ty = crate::compat::cpp_try!(self.opt_type_id(src.get().result.get()));
                result.set_ref(|d| &d.result, ty);
                self.state.parameter_packs_.truncate(packs);
                Ok(Some(result.publish_derived().upcast()))
            }
            DeclKind::Simple => {
                let packs = self.state.parameter_packs_.len();
                let simple = decl.cast::<SimpleDecl>();
                let mut result = crate::compat::cpp_try!(self.arena.copy_node(simple));
                let specifiers =
                    crate::compat::cpp_try!(self.opt_specifiers(simple.get().specifiers.view()));
                result.set_list(|s| &s.specifiers, specifiers);
                let declarators =
                    crate::compat::cpp_try!(self.init_declarators(&simple.get().declarators));
                result.set_list(|s| &s.declarators, declarators);
                if let Some(attrs) = simple.get().attributes.get() {
                    let attributes = crate::compat::cpp_try!(self.attribute_list(attrs));
                    result.set_ref(|s| &s.attributes, attributes);
                }
                self.state.parameter_packs_.truncate(packs);
                Ok(Some(result.publish_derived().upcast()))
            }
            DeclKind::BitField => {
                self.bit_field_decl(decl.cast::<SimpleDecl>().cast::<BitFieldDecl>())
            }
            _ => Ok(Some(decl)),
        }
    }

    pub(super) fn copied_parameter_packs(
        &mut self,
        first: usize,
    ) -> Result<ArenaSlice<'out, ParameterPack>, CloneFailure<E>> {
        Ok(crate::compat::cpp_try!(
            self.arena
                .alloc_copy_slice(&self.state.parameter_packs_[first..])
        ))
    }

    #[cold]
    #[inline(never)]
    fn requires_expression<'src: 'ident>(
        &mut self,
        expr: Node<'src, Expr>,
    ) -> Result<Node<'out, Expr>, CloneFailure<E>> {
        let src = expr.cast::<RequiresExpr>();
        if self.state.collecting_.is_some() {
            let required = src.get();
            let shadows = self.state.shadows_.len();
            if let Some(parameters) = required.parameters.get() {
                for parameter in &parameters.get().parameters {
                    let parameter = parameter.get().must();
                    let parameter = parameter.get();
                    let id = declarator_name(parameter.declarator.get());
                    let local = if let Some(id) = id
                        && id.last_component().kind == NameComponentKind::Identifier
                    {
                        id.get().last_component().identifier()
                    } else {
                        None
                    };
                    let pack = parameter
                        .declarator
                        .get()
                        .is_some_and(|declarator| declarator.pack.get() != PackPosition::None);
                    let pattern = |s: &mut Self| -> Result<(), CloneFailure<E>> {
                        crate::compat::cpp_try!(s.opt_specifiers(parameter.specifiers.view()));
                        let before = s.state.shadows_.len();
                        if let Some(local) = local {
                            crate::compat::cpp_try!(vector::push(
                                &mut s.state.shadows_,
                                (Some(local), if pack { -2 } else { -1 })
                            ));
                        }
                        crate::compat::cpp_try!(s.declarator(parameter.declarator.get()));
                        s.state.shadows_.truncate(before);
                        Ok(())
                    };
                    if pack {
                        crate::compat::cpp_try!(self.nested_expansion(pattern));
                    } else {
                        crate::compat::cpp_try!(pattern(self));
                    }
                    if let Some(local) = local {
                        crate::compat::cpp_try!(vector::push(
                            &mut self.state.shadows_,
                            (Some(local), if pack { -2 } else { -1 })
                        ));
                    }
                }
            }
            for requirement in &required.requirements {
                crate::compat::cpp_try!(self.opt_type_id(requirement.r#type.get()));
                crate::compat::cpp_try!(self.expr(requirement.expression.get()));
                crate::compat::cpp_try!(self.opt_name(requirement.return_constraint.get(), true));
            }
            self.state.shadows_.truncate(shadows);
            return Ok(expr);
        }
        let mut required = crate::compat::cpp_try!(self.arena.copy_node(src));
        let packs = self.state.parameter_packs_.len();
        let shadows = self.state.shadows_.len();
        let mut shadow_idents = SmallList::<OptIdentSlot<'ident>, 16>::new();
        let parameters = crate::compat::cpp_try!(self.parameter_clause(
            src.get().parameters.get(),
            if self.state.expander_.is_some() {
                Some(&mut shadow_idents)
            } else {
                None
            },
        ));
        required.set_ref(|r| &r.parameters, parameters);
        if self.state.parameter_packs_.len() > packs {
            required.set_ref(|r| &r.pattern_parameters, src.get().parameters.get());
            let copied_packs = crate::compat::cpp_try!(self.copied_parameter_packs(packs));
            required.set_list(|r| &r.parameter_packs, copied_packs);
        }
        for slot in shadow_idents.iter() {
            if let Some(id) = slot.0 {
                crate::compat::cpp_try!(self.shadow_ident(id, -1));
            }
        }
        let mut requirements =
            crate::compat::cpp_try!(self.arena.copy_slice(src.get().requirements.as_slice()));
        for (item, orig) in requirements.iter_mut().zip(src.get().requirements.iter()) {
            let ty = crate::compat::cpp_try!(self.opt_type_id(orig.r#type.get()));
            item.set_ref(|r| &r.r#type, ty);
            let expr = crate::compat::cpp_try!(self.expr(orig.expression.get()));
            item.set_child(|r| &r.expression, expr);
            let ret = crate::compat::cpp_try!(self.opt_name(orig.return_constraint.get(), true));
            item.set_ref(|r| &r.return_constraint, ret);
        }
        required.set_list(|r| &r.requirements, requirements.publish());
        self.state.parameter_packs_.truncate(packs);
        self.state.shadows_.truncate(shadows);
        Ok(required.publish_derived().upcast())
    }

    #[inline(never)]
    fn using_declaration<'src: 'ident>(
        &mut self,
        part: Node<'src, UsingDecl>,
    ) -> Result<Node<'out, UsingDecl>, CloneFailure<E>> {
        let mut node = crate::compat::cpp_try!(self.using_declarator(part));
        let following = match part.get().following.get() {
            Some(next) => Some(crate::compat::cpp_try!(self.using_declaration(next))),
            None => None,
        };
        node.set_child(|u| &u.following, following);
        Ok(node.publish_derived())
    }

    fn using_declarator<'src: 'ident>(
        &mut self,
        declaration: Node<'src, UsingDecl>,
    ) -> Result<DraftNode<'out, UsingDecl>, CloneFailure<E>> {
        let mut result = crate::compat::cpp_try!(self.arena.copy_node(declaration));
        let declaration = declaration.get();
        let target = crate::compat::cpp_try!(self.opt_name(declaration.target.get(), true));
        result.set_ref(|u| &u.target, target);
        if !declaration.pack || self.state.expander_.is_none() {
            return Ok(result);
        }
        let mut packs = Vec::new();
        let count = crate::compat::cpp_try!(self.pattern_packs(
            PatternWalk::Name(declaration.target.get()),
            &mut packs,
            declaration.base_.location,
        ));
        if count < 0 {
            return Ok(result);
        }
        let mut saved = Vec::new();
        std::mem::swap(&mut saved, &mut self.state.renames_);
        let mut targets: Vec<Option<RefNode<'out, Name>>> = Vec::new();
        for i in 0..count {
            crate::compat::cpp_try!(self.rename_to(&packs, i as u32));
            let name = crate::compat::cpp_try!(self.opt_name(declaration.target.get(), true));
            crate::compat::cpp_try!(vector::push(&mut targets, name));
        }
        std::mem::swap(&mut self.state.renames_, &mut saved);
        result.set(|u| &u.pack, false);
        result.set(|u| &u.expanded_pack, true);
        if !targets.is_empty() {
            result.set_ref(|u| &u.target, targets[0]);
        }
        let expanded = if targets.is_empty() {
            ArenaSlice::empty()
        } else {
            crate::compat::cpp_try!(self.arena.copy_opt_ref_slice(&targets))
        };
        result.set_opt_ref_list(|u| &u.expanded, expanded);
        Ok(result)
    }
}

#[path = "copying/declarators.rs"]
mod declarators;
#[path = "copying/expressions.rs"]
mod expressions;

type CloneOne<'src, 'out, C, T, E> =
    fn(&mut C, Option<RefNode<'src, T>>) -> Result<Option<RefNode<'out, T>>, CloneFailure<E>>;
