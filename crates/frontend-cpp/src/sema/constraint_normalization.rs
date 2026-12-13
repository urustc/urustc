//! Translation of dev/src/sema/constraint_normalization.cpp.
#![forbid(unsafe_code)]
use super::analysis_records_h::BodyContext;
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::analyzer_keys_h::{EntityPair, SpecializationKey};
use super::ast_clone_h::{CloneFailure, CloneFailureKind, SyntaxCloner};
use super::ast_expressions_h::{BinaryExpr, Expr, ExprKind, IdExpr, ParenExpr};
use super::ast_names_h::Name;
use super::entity_records_h::FactState;
use super::instantiation_context_h::InstantiationContext;
use super::lookup_h::{LookupFilter, NameLookup};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{BindingKind, Scope};
use super::semantic_types_h::Type;
use super::small_list_h::SmallList;
use super::template_records_h::{
    ConceptEntity, ConstraintNode, ConstraintNodeKind, ConstraintNormalization,
    ConstraintPredicate, TemplateHead, TypeList,
};
use super::token_kind_h::TokenKind;
use crate::compat::arena_h::{ArenaNode, KeySlice};
use crate::compat::arena_link::Link;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, RefNode};
use crate::compat::{BadAlloc, CppDefault, cpp_try};
use std::{cell::Cell, mem::MaybeUninit, ptr};

fn clone_failure(error: CloneFailure<AnalyzerFailure>) -> AnalyzerFailure {
    match error.into_kind() {
        CloneFailureKind::Allocation(e) => AnalyzerFailure::Allocation(e),
        CloneFailureKind::Expansion(e) => e,
    }
}

#[derive(Clone, Copy)]
struct ConstraintRef<'a>(&'a ConstraintNode);

impl CppDefault for ConstraintRef<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

fn FormValue(root: &ConstraintNode, atoms: &PointerMap) -> Result<bool, BadAlloc> {
    #[derive(Clone, Copy)]
    struct Work<'a> {
        node: &'a ConstraintNode,
        stage: u8,
    }
    impl CppDefault for Work<'_> {
        fn cpp_default() -> MaybeUninit<Self> {
            MaybeUninit::uninit()
        }
    }

    let mut pending = SmallList::<Work<'_>, 16>::new();
    let mut values = PointerMap::new();
    cpp_try!(pending.push(Work {
        node: root,
        stage: 0
    }));
    let mut result = false;
    while !pending.is_empty() {
        let current = pending.last_mut().must();
        let node = current.node;
        let identity = ptr::from_ref(node).cast();
        if current.stage == 0 {
            let known = values.find(identity);
            if known != PointerMap::kMissing {
                result = known != 0;
            } else if node.kind == ConstraintNodeKind::Atom {
                let present = atoms.find(identity);
                result = present != PointerMap::kMissing && present != 0;
            } else {
                current.stage = 1;
                cpp_try!(pending.push(Work {
                    node: node.left.get().must(),
                    stage: 0
                }));
                continue;
            }
        } else if current.stage == 1 && result == (node.kind == ConstraintNodeKind::Conjunction) {
            current.stage = 2;
            cpp_try!(pending.push(Work {
                node: node.right.get().must(),
                stage: 0
            }));
            continue;
        }
        cpp_try!(values.set(identity, u32::from(result)));
        let _ = pending.pop();
    }
    Ok(result)
}

#[derive(Clone, Copy)]
struct ConstraintStep {
    kind: ConstraintNodeKind,
    left: u32,
    right: u32,
    roles: u8,
    variable: u8,
}

impl CppDefault for ConstraintStep {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

fn AppendConstraint(
    root: &ConstraintNode,
    steps: &mut SmallList<ConstraintStep, 32>,
    indices: &mut PointerMap,
) -> Result<u32, BadAlloc> {
    let mut pending = SmallList::<ConstraintRef<'_>, 16>::new();
    cpp_try!(pending.push(ConstraintRef(root)));
    while !pending.is_empty() {
        let node = pending.last().must().0;
        let identity = ptr::from_ref(node).cast();
        if indices.find(identity) != PointerMap::kMissing {
            let _ = pending.pop();
            continue;
        }
        let (mut left, mut right) = (0, 0);
        if node.kind != ConstraintNodeKind::Atom {
            left = indices.find(node.left.ptr().cast());
            right = indices.find(node.right.ptr().cast());
            if left == PointerMap::kMissing || right == PointerMap::kMissing {
                let child = if left == PointerMap::kMissing {
                    node.left.get().must()
                } else {
                    node.right.get().must()
                };
                cpp_try!(pending.push(ConstraintRef(child)));
                continue;
            }
        }
        cpp_try!(indices.set(identity, steps.len() as u32));
        cpp_try!(steps.push(ConstraintStep {
            kind: node.kind,
            left,
            right,
            roles: 0,
            variable: 0,
        }));
        let _ = pending.pop();
    }
    Ok(indices.find(ptr::from_ref(root).cast()))
}

fn TryBitwiseSubsumption(
    first: &ConstraintNode,
    second: &ConstraintNode,
    subsumes: &mut bool,
) -> Result<bool, BadAlloc> {
    const kMaxVariables: u8 = 20;
    const kFirst: u8 = 1;
    const kSecond: u8 = 2;
    let mut steps = SmallList::<ConstraintStep, 32>::new();
    let mut indices = PointerMap::new();
    let premise = cpp_try!(AppendConstraint(first, &mut steps, &mut indices)) as usize;
    let conclusion = cpp_try!(AppendConstraint(second, &mut steps, &mut indices)) as usize;
    steps[premise].roles |= kFirst;
    steps[conclusion].roles |= kSecond;
    let mut variables = 0;
    let count = steps.len();
    for i in (0..count).rev() {
        let step = steps[i];
        if step.kind != ConstraintNodeKind::Atom {
            steps[step.left as usize].roles |= step.roles;
            steps[step.right as usize].roles |= step.roles;
        } else if step.roles == (kFirst | kSecond) {
            steps[i].variable = variables;
            variables += 1;
            if variables > kMaxVariables {
                return Ok(false);
            }
        }
    }
    const kPatterns: [u64; 6] = [
        0xaaaaaaaaaaaaaaaa,
        0xcccccccccccccccc,
        0xf0f0f0f0f0f0f0f0,
        0xff00ff00ff00ff00,
        0xffff0000ffff0000,
        0xffffffff00000000,
    ];
    let batches = 1u32 << variables.saturating_sub(6);
    let mut values = cpp_try!(SmallList::<u64, 32>::try_with_len(count, 0));
    for batch in 0..batches {
        for i in 0..count {
            let step = steps[i];
            let value = if step.kind == ConstraintNodeKind::Conjunction {
                values[step.left as usize] & values[step.right as usize]
            } else if step.kind == ConstraintNodeKind::Disjunction {
                values[step.left as usize] | values[step.right as usize]
            } else if step.roles != (kFirst | kSecond) {
                if step.roles == kFirst { !0u64 } else { 0 }
            } else if step.variable < 6 {
                kPatterns[step.variable as usize]
            } else {
                0u64.wrapping_sub(u64::from((batch >> (step.variable - 6)) & 1))
            };
            values[i] = value;
        }
        if (values[premise] & !values[conclusion]) != 0 {
            *subsumes = false;
            return Ok(true);
        }
    }
    *subsumes = true;
    Ok(true)
}

fn IncludesOperand(
    form: &ConstraintNode,
    operand: &ConstraintNode,
    connective: ConstraintNodeKind,
) -> Result<bool, BadAlloc> {
    if form.kind != connective {
        return Ok(false);
    }
    let left = form.left.get().must();
    let right = form.right.get().must();
    if ptr::eq(left, operand) || ptr::eq(right, operand) {
        return Ok(true);
    }
    if left.kind != connective && right.kind != connective {
        return Ok(false);
    }
    let mut pending = SmallList::<ConstraintRef<'_>, 16>::new();
    let mut visited = PointerMap::new();
    cpp_try!(pending.push(ConstraintRef(form)));
    while let Some(ConstraintRef(node)) = pending.pop() {
        if ptr::eq(node, operand) {
            return Ok(true);
        }
        let identity = ptr::from_ref(node).cast();
        if node.kind == connective && visited.find(identity) == PointerMap::kMissing {
            cpp_try!(visited.set(identity, 0));
            cpp_try!(pending.push(ConstraintRef(node.right.get().must())));
            cpp_try!(pending.push(ConstraintRef(node.left.get().must())));
        }
    }
    Ok(false)
}

fn Subsumes(
    first: Option<&ConstraintNode>,
    second: Option<&ConstraintNode>,
) -> Result<bool, BadAlloc> {
    let Some(second) = second else {
        return Ok(true);
    };
    let Some(first) = first else {
        return Ok(false);
    };
    if ptr::eq(first, second) {
        return Ok(true);
    }
    #[derive(Clone, Copy)]
    struct Pending<'a> {
        node: Option<&'a ConstraintNode>,
        next: u32,
    }
    impl CppDefault for Pending<'_> {
        fn cpp_default() -> MaybeUninit<Self> {
            MaybeUninit::uninit()
        }
    }
    #[derive(Clone, Copy)]
    struct Choice<'a> {
        node: &'a ConstraintNode,
        next: u32,
        work: u32,
        atoms: u32,
    }
    impl CppDefault for Choice<'_> {
        fn cpp_default() -> MaybeUninit<Self> {
            MaybeUninit::uninit()
        }
    }

    if cpp_try!(IncludesOperand(
        first,
        second,
        ConstraintNodeKind::Conjunction
    )) || cpp_try!(IncludesOperand(
        second,
        first,
        ConstraintNodeKind::Disjunction
    )) {
        return Ok(true);
    }
    let end = u32::MAX;
    let mut work = SmallList::<Pending<'_>, 16>::new();
    let mut choices = SmallList::<Choice<'_>, 8>::new();
    let mut trail = SmallList::<*const ConstraintNode, 16>::new();
    let mut atoms = PointerMap::new();
    cpp_try!(work.push(Pending {
        node: Some(first),
        next: end,
    }));
    let mut next = 0;
    let mut clauses = 0;
    loop {
        while next != end {
            let current = work[next as usize];
            next = current.next;
            let node = current.node.must();
            let identity = ptr::from_ref(node).cast();
            let present = atoms.find(identity);
            if present != PointerMap::kMissing && present != 0 {
                continue;
            }
            cpp_try!(atoms.set(identity, 1));
            cpp_try!(trail.push(ptr::from_ref(node)));
            if node.kind != ConstraintNodeKind::Atom {
                let left = node.left.get().must();
                let right = node.right.get().must();
                if node.kind == ConstraintNodeKind::Disjunction {
                    cpp_try!(choices.push(Choice {
                        node: right,
                        next,
                        work: work.len() as u32,
                        atoms: trail.len() as u32,
                    }));
                } else {
                    cpp_try!(work.push(Pending {
                        node: Some(right),
                        next,
                    }));
                    next = (work.len() - 1) as u32;
                }
                cpp_try!(work.push(Pending {
                    node: Some(left),
                    next,
                }));
                next = (work.len() - 1) as u32;
            }
        }
        if !cpp_try!(FormValue(second, &atoms)) {
            return Ok(false);
        }
        if choices.is_empty() {
            return Ok(true);
        }
        if clauses < 128 {
            clauses += 1;
            if clauses == 128 {
                let mut result = false;
                if cpp_try!(TryBitwiseSubsumption(first, second, &mut result)) {
                    return Ok(result);
                }
            }
        }
        let choice = choices.pop().must();
        while trail.len() != choice.atoms as usize {
            cpp_try!(atoms.set((*trail.last().must()).cast(), 0));
            let _ = trail.pop();
        }
        let fill = Pending {
            node: None,
            next: 0,
        };
        cpp_try!(work.try_resize(choice.work as usize, fill));
        cpp_try!(work.push(Pending {
            node: Some(choice.node),
            next: choice.next,
        }));
        next = (work.len() - 1) as u32;
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn normalized_constraint(
        &self,
        predicate: Option<ArenaNode<'a, ConstraintPredicate>>,
    ) -> Result<Option<&'a ConstraintNode>, AnalyzerFailure> {
        let Some(predicate) = predicate else {
            return Ok(None);
        };
        let predicate_ref = predicate.as_ref();
        if predicate_ref.normalization_state.get() == FactState::InProgress {
            return Err(Self::error(
                self,
                predicate_ref.location(),
                Message::new(c"recursive constraint normalization"),
            ));
        }
        if predicate_ref.normalization_state.get() == FactState::Done {
            return Ok(predicate_ref.normalized.get());
        }
        predicate_ref.normalization_state.set(FactState::InProgress);
        let mut arguments = TypeList::new();
        let head = predicate_ref.head.get();
        if let Some(head) = head {
            for (i, &parameter) in head.parameter_list().iter().enumerate() {
                let argument = cpp_try!(self.synthesized_argument(parameter, i as u32));
                let element = if parameter.pack.get() {
                    cpp_try!(self.types_.pack(&[argument]))
                } else {
                    argument
                };
                cpp_try!(arguments.push(Some(element)));
            }
        }
        let depth = cpp_try!(Self::enter_instantiation(
            self,
            self.instantiation_depth_.get().wrapping_add(1),
            predicate_ref.location(),
        ));
        InstantiationContext::with(
            self,
            depth,
            false,
            head.map_or(NameLookup::kNoLimit, TemplateHead::ordinal),
            || {
                self.template_depth_.set(1);
                let owner = predicate.get_same_link(|p| &p.base.owner).must();
                let frame = if head.is_none() {
                    owner
                } else {
                    cpp_try!(
                        self.instantiation_frame(
                            self.arena_
                                .own_graph(predicate_ref.parameters.handle().must()),
                            arguments.as_slice(),
                            owner,
                            None,
                            None,
                        )
                    )
                };
                let mut result: Option<&'a ConstraintNode> = None;
                let arena = self.arena_;
                let mut append = |next: &'a ConstraintNode| -> Result<(), BadAlloc> {
                    if let Some(left) = result {
                        let node = cpp_try!(arena.alloc_node(ConstraintNode {
                            kind: ConstraintNodeKind::Conjunction,
                            left: Link::null(),
                            right: Link::null(),
                        }));
                        node.set_link_ref(|n| &n.left, Some(left));
                        node.set_link_ref(|n| &n.right, Some(next));
                        result = Some(node.as_ref());
                    } else {
                        result = Some(next);
                    }
                    Ok(())
                };
                if let Some(head) = head {
                    let parameters_scope = predicate_ref.parameters.get().must();
                    for constraint in predicate_ref.type_constraint_list() {
                        let idx = constraint.index.get();
                        let parameter = head.parameter_list()[idx as usize];
                        if parameter.pack.get() {
                            let node = cpp_try!(self.arena_.alloc_node(ConstraintNode {
                                kind: ConstraintNodeKind::Atom,
                                left: Link::null(),
                                right: Link::null(),
                            }));
                            cpp_try!(append(node.as_ref()));
                        } else {
                            let ty = if parameter.non_type.get() {
                                cpp_try!(self.synthesized_type(idx))
                            } else {
                                arguments[idx as usize].must()
                            };
                            let name = constraint.name.get().must();
                            let normalized = cpp_try!(self.names_.with_parameter_prefix(
                                frame.as_ref(),
                                parameters_scope,
                                idx,
                                || self.normalize_type_constraint(name, ty, frame),
                            ));
                            cpp_try!(append(normalized));
                        }
                    }
                }
                if let Some(definition) = predicate_ref.definition.node() {
                    cpp_try!(append(cpp_try!(
                        self.normalize_constraint(definition, frame)
                    )));
                }
                if let Some(trailing) = predicate_ref.trailing.node() {
                    let mut body = BodyContext::zeroed();
                    body.this_type = predicate_ref.this_type.get();
                    let normalized = cpp_try!(self.with_body_context(body, || {
                        let scope =
                            cpp_try!(self.constraint_trailing_scope(predicate_ref, &arguments));
                        self.normalize_constraint(trailing, scope)
                    }));
                    cpp_try!(append(normalized));
                }
                predicate.set_link_ref(|p| &p.normalized, result);
                predicate_ref.normalization_state.set(FactState::Done);
                Ok(predicate_ref.normalized.get())
            },
        )
    }

    pub(super) fn normalize_type_constraint(
        &self,
        source: &'a Name,
        ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<&'a ConstraintNode, AnalyzerFailure> {
        let mut cloner =
            SyntaxCloner::<AnalyzerFailure>::new(self.arena_.as_discard_arena(), true, None);
        let name = cpp_try!(
            cloner
                .name(Some(RefNode::from_ref(source)), true)
                .map_err(clone_failure)
        )
        .must()
        .get();
        let found = cpp_try!(self.lookup_name(name, scope, LookupFilter::Ordinary));
        let Some(binding) = found
            .binding
            .filter(|binding| binding.kind == BindingKind::Concept)
        else {
            return Err(Self::error(
                self,
                source.location,
                Message::new(c"a type-constraint must name a concept"),
            ));
        };
        let definition_node = binding
            .get_same_link(|b| &b.entity)
            .must()
            .cast::<ConstraintPredicate>()
            .cast::<ConceptEntity>();
        let definition = definition_node.as_ref();
        let mut arguments = TypeList::new();
        if !cpp_try!(self.concept_arguments(
            definition_node,
            name.last_component(),
            scope,
            &mut arguments,
            Some(ty),
        )) {
            return Err(Self::error(
                self,
                source.location,
                Message::new(c"invalid type-constraint argument mapping"),
            ));
        }
        let normalization =
            cpp_try!(self.constraint_normalization(definition, &arguments, source.location));
        let norm_ref = normalization.as_ref();
        if norm_ref.state.get() == FactState::Done {
            return Ok(norm_ref.node.get().must());
        }
        norm_ref.state.set(FactState::InProgress);
        let depth = cpp_try!(Self::enter_instantiation(
            self,
            self.instantiation_depth_.get().wrapping_add(1),
            source.location,
        ));
        InstantiationContext::with(
            self,
            depth,
            false,
            definition.base.head.get().must().ordinal(),
            || {
                self.template_depth_.set(1);
                let owner = definition_node.get_same_link(|d| &d.base.base.owner).must();
                let frame = cpp_try!(
                    self.instantiation_frame(
                        self.arena_
                            .own_graph(definition.base.parameters.handle().must()),
                        arguments.as_slice(),
                        owner,
                        None,
                        None,
                    )
                );
                let normalized = cpp_try!(
                    self.normalize_constraint(definition.base.definition.node().must(), frame,)
                );
                normalization.set_link_ref(|n| &n.node, Some(normalized));
                norm_ref.state.set(FactState::Done);
                Ok(normalized)
            },
        )
    }

    pub(super) fn constraint_normalization(
        &self,
        definition: &'a ConceptEntity,
        arguments: &TypeList<'a>,
        location: u32,
    ) -> Result<ArenaNode<'a, ConstraintNormalization>, AnalyzerFailure> {
        let probe = SpecializationKey {
            primary: ptr::from_ref(&definition.base.base),
            arguments: KeySlice::from_slice(arguments.as_slice()),
        };
        if let Some(known) = self.constraint_normalizations_.find_by(&probe) {
            if known.as_ref().state.get() == FactState::InProgress {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"recursive concept normalization"),
                ));
            }
            return Ok(known);
        }
        let normalization = cpp_try!(self.arena_.alloc_node(ConstraintNormalization {
            state: Cell::new(FactState::NotStarted),
            node: Link::null(),
        }));
        let copied_arguments = cpp_try!(self.arena_.copy_slice(arguments.as_slice()));
        let key = SpecializationKey {
            primary: ptr::from_ref(&definition.base.base),
            arguments: KeySlice::from_slice(copied_arguments),
        };
        cpp_try!(self.constraint_normalizations_.insert(&key, &normalization));
        Ok(normalization)
    }

    pub(super) fn normalize_constraint(
        &self,
        expression: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<&'a ConstraintNode, AnalyzerFailure> {
        #[derive(Clone, Copy)]
        struct Work<'a> {
            expr: Node<'a, Expr>,
            scope: ArenaNode<'a, Scope>,
            left: Option<&'a ConstraintNode>,
            normalization: Option<ArenaNode<'a, ConstraintNormalization>>,
            depth: u32,
            limit: u32,
            stage: u8,
        }
        impl CppDefault for Work<'_> {
            fn cpp_default() -> MaybeUninit<Self> {
                MaybeUninit::uninit()
            }
        }

        let mut pending = SmallList::<Work<'a>, 16>::new();
        let saved_limit = self.names_.limit();
        cpp_try!(pending.push(Work {
            expr: expression,
            scope,
            left: None,
            normalization: None,
            depth: self.instantiation_depth_.get(),
            limit: saved_limit,
            stage: 0,
        }));
        let mut result: Option<&'a ConstraintNode> = None;
        while !pending.is_empty() {
            let current = pending.last_mut().must();
            self.names_.set_limit(current.limit);
            let mut expr = current.expr;
            while let Some(paren) = expr.downcast::<ParenExpr>() {
                expr = paren.get().inner.get();
                current.expr = expr;
            }
            if let Some(binary) = expr.downcast::<BinaryExpr>()
                && (binary.op == TokenKind::OP_LAND || binary.op == TokenKind::OP_LOR)
            {
                if current.stage == 0 {
                    current.stage = 1;
                    let child = Work {
                        expr: binary.get().left.get().must(),
                        scope: current.scope,
                        left: None,
                        normalization: None,
                        depth: current.depth,
                        limit: current.limit,
                        stage: 0,
                    };
                    cpp_try!(pending.push(child));
                } else if current.stage == 1 {
                    current.stage = 2;
                    current.left = result;
                    let child = Work {
                        expr: binary.get().right.get().must(),
                        scope: current.scope,
                        left: None,
                        normalization: None,
                        depth: current.depth,
                        limit: current.limit,
                        stage: 0,
                    };
                    cpp_try!(pending.push(child));
                } else {
                    let left = current.left.must();
                    let right = result.must();
                    if !ptr::eq(left, right) {
                        let node = cpp_try!(self.arena_.alloc_node(ConstraintNode {
                            kind: if binary.op == TokenKind::OP_LAND {
                                ConstraintNodeKind::Conjunction
                            } else {
                                ConstraintNodeKind::Disjunction
                            },
                            left: Link::null(),
                            right: Link::null(),
                        }));
                        node.set_link_ref(|n| &n.left, Some(left));
                        node.set_link_ref(|n| &n.right, Some(right));
                        result = Some(node.as_ref());
                    }
                    let _ = pending.pop();
                }
                continue;
            }
            if expr.kind == ExprKind::Concept {
                if current.stage != 0 {
                    let normalization = current.normalization.must();
                    normalization.set_link_ref(|n| &n.node, result);
                    normalization.as_ref().state.set(FactState::Done);
                    let _ = pending.pop();
                    continue;
                }
                let mut cloner = SyntaxCloner::<AnalyzerFailure>::new(
                    self.arena_.as_discard_arena(),
                    true,
                    None,
                );
                let name = cpp_try!(
                    cloner
                        .name(expr.cast::<IdExpr>().get().name.get(), true)
                        .map_err(clone_failure)
                )
                .must()
                .get();
                let found = cpp_try!(self.lookup_name(name, current.scope, LookupFilter::Ordinary));
                let binding = if found.found() { found.binding } else { None };
                let Some(binding) = binding.filter(|binding| binding.kind == BindingKind::Concept)
                else {
                    return Err(Self::error(
                        self,
                        expr.location,
                        Message::new(c"a normalized concept-id must name a concept"),
                    ));
                };
                let definition_node = binding
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<ConstraintPredicate>()
                    .cast::<ConceptEntity>();
                let definition = definition_node.as_ref();
                let mut arguments = TypeList::new();
                if !cpp_try!(self.concept_arguments(
                    definition_node,
                    name.last_component(),
                    current.scope,
                    &mut arguments,
                    None,
                )) {
                    return Err(Self::error(
                        self,
                        expr.location,
                        Message::new(c"invalid concept argument mapping"),
                    ));
                }
                let normalization =
                    cpp_try!(self.constraint_normalization(definition, &arguments, expr.location,));
                current.normalization = Some(normalization);
                let norm_ref = normalization.as_ref();
                if norm_ref.state.get() == FactState::Done {
                    result = norm_ref.node.get();
                    let _ = pending.pop();
                    continue;
                }
                norm_ref.state.set(FactState::InProgress);
                let owner = definition_node.get_same_link(|d| &d.base.base.owner).must();
                let frame = cpp_try!(
                    self.instantiation_frame(
                        self.arena_
                            .own_graph(definition.base.parameters.handle().must()),
                        arguments.as_slice(),
                        owner,
                        None,
                        None,
                    )
                );
                current.stage = 1;
                let depth = cpp_try!(Self::enter_instantiation(
                    self,
                    current.depth.wrapping_add(1),
                    expr.location,
                ));
                cpp_try!(pending.push(Work {
                    expr: definition.base.definition.node().must(),
                    scope: frame,
                    left: None,
                    normalization: None,
                    depth,
                    limit: definition.base.head.get().must().ordinal(),
                    stage: 0,
                }));
                continue;
            }

            let base = self.decltype_words_.len();
            cpp_try!(self.decltype_words_.push_u64(expr.as_ptr().addr() as u64));
            let mut cloner =
                SyntaxCloner::<AnalyzerFailure>::new(self.arena_.as_discard_arena(), true, None);
            let copy = cpp_try!(cloner.expr(Some(expr)).map_err(clone_failure));
            if !cpp_try!(self.constraint_words(copy, Some(current.scope))) {
                return Err(Self::error(
                    self,
                    expr.location,
                    Message::new(c"unsupported atomic constraint structure"),
                ));
            }
            if let Some(known) = self
                .constraint_atoms_
                .find_typed_key_tail(&self.decltype_words_, base)
            {
                result = Some(known);
            } else {
                let node = cpp_try!(self.arena_.alloc_node(ConstraintNode {
                    kind: ConstraintNodeKind::Atom,
                    left: Link::null(),
                    right: Link::null(),
                }))
                .as_ref();
                let copied = cpp_try!(
                    self.decltype_words_
                        .copy_u64_tail_to_arena(base, self.arena_)
                );
                cpp_try!(
                    self.constraint_atoms_
                        .insert(&KeySlice::from_slice(copied), &node)
                );
                result = Some(node);
            }
            self.decltype_words_.truncate(base);
            let _ = pending.pop();
        }
        self.names_.set_limit(saved_limit);
        Ok(result.must())
    }

    pub(super) fn constraints_subsume(
        &self,
        first: Option<&'a TemplateHead>,
        second: Option<&'a TemplateHead>,
    ) -> Result<bool, AnalyzerFailure> {
        self.predicates_subsume(
            self.template_constraint(first),
            self.template_constraint(second),
        )
    }

    #[inline(never)]
    pub(super) fn predicates_subsume(
        &self,
        from: Option<ArenaNode<'a, ConstraintPredicate>>,
        to: Option<ArenaNode<'a, ConstraintPredicate>>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(to) = to else {
            return Ok(true);
        };
        let Some(from) = from else {
            return Ok(false);
        };
        if ptr::eq(from.as_ref(), to.as_ref()) {
            return Ok(true);
        }
        let key = EntityPair {
            first: ptr::from_ref(&from.as_ref().base),
            second: ptr::from_ref(&to.as_ref().base),
        };
        if let Some(known) = self.constraint_subsumptions_.find(&key) {
            return Ok(known);
        }
        let left = cpp_try!(self.normalized_constraint(Some(from)));
        let right = cpp_try!(self.normalized_constraint(Some(to)));
        let result = cpp_try!(Subsumes(left, right));
        cpp_try!(self.constraint_subsumptions_.insert(&key, &result));
        Ok(result)
    }
}
