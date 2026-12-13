//! Translation of dev/src/sema/instantiation_context.h.
//! Nested declarations are module-level Rust types. Guards borrow the
//! stationary `Analyzer<'a>` through `&'s Analyzer<'a>` so nested analysis
//! never holds overlapping mutable owner references. Scratch fields are
//! reversed solely for C++ reverse member destruction.
#![forbid(unsafe_code)]
use super::analysis_records_h::Candidate;
use super::analyzer_h::{AccessPoint, Analyzer, SubstitutionFailure};
use super::ast_expressions_h::BinaryExpr;
use super::ast_names_h::TemplateParameterList;
use super::ast_types_h::Initializer;
use super::declaration_records_h::{NamePrefix, PendingPrototype};
use super::entity_records_h::ClassEntity;
use super::expression_facts_h::ConversionDraft;
use super::function_records_h::FunctionEntity;
use super::semantic_graph_h::{FunctionList, Scope};
use super::semantic_types_h::Type;
use super::token_kind_h::TokenKind;
use crate::compat::BadAlloc;
use crate::compat::arena_h::ArenaNode;
use crate::compat::derived::GraphRef;
use crate::compat::node::{Node, RefNode};
use crate::compat::reentrant::Slot;
use std::convert::Infallible;

pub struct InstantiationScratch<'a> {
    pub(super) binary_spine: Slot<Vec<Node<'a, BinaryExpr>>>,
    pub(super) adl_classes: Slot<Vec<GraphRef<'a, ClassEntity>>>,
    pub(super) adl_pending: Slot<Vec<GraphRef<'a, ClassEntity>>>,
    pub(super) adl_enclosing: Slot<Vec<GraphRef<'a, ClassEntity>>>,
    pub(super) adl_namespaces: Slot<Vec<GraphRef<'a, Scope>>>,
    pub(super) adl_functions: Slot<Vec<ArenaNode<'a, FunctionEntity>>>,
    pub(super) converter_scratch: Slot<Vec<&'a FunctionEntity>>,
    pub(super) operand_options: Slot<Vec<&'a Type>>,
    pub(super) operator_set: Slot<Vec<ArenaNode<'a, FunctionEntity>>>,
    pub(super) argument_scratch: Slot<Vec<ConversionDraft<'a>>>,
    pub(super) sequences: Slot<Vec<ConversionDraft<'a>>>,
    pub(super) overload_set: Slot<Vec<ArenaNode<'a, FunctionEntity>>>,
    pub(super) candidates: Slot<Vec<Candidate<'a>>>,
}
impl InstantiationScratch<'_> {
    pub(super) fn new() -> Self {
        Self {
            candidates: Slot::new(Vec::new()),
            overload_set: Slot::new(Vec::new()),
            sequences: Slot::new(Vec::new()),
            argument_scratch: Slot::new(Vec::new()),
            operator_set: Slot::new(Vec::new()),
            operand_options: Slot::new(Vec::new()),
            converter_scratch: Slot::new(Vec::new()),
            adl_functions: Slot::new(Vec::new()),
            adl_namespaces: Slot::new(Vec::new()),
            adl_enclosing: Slot::new(Vec::new()),
            adl_pending: Slot::new(Vec::new()),
            adl_classes: Slot::new(Vec::new()),
            binary_spine: Slot::new(Vec::new()),
        }
    }
}

/// Holds a depth-indexed scratch entry until the surrounding query ends.
pub(super) struct ScratchContext<'s, 'a> {
    pub(super) a_: &'s Analyzer<'a>,
    pub(super) scratch_: &'s InstantiationScratch<'a>,
}

impl<'s, 'a> ScratchContext<'s, 'a> {
    fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }

    fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
}

pub struct InstantiationContext<'s, 'a> {
    pub(super) a_: &'s Analyzer<'a>,
    pub(super) limit_: u32,
    pub(super) dependent_uses_: u64,
    pub(super) value_parameter_uses_: u64,
    pub(super) instantiation_depth_: u32,
    pub(super) class_depth_: u32,
    pub(super) template_depth_: u32,
    pub(super) template_list_: Option<RefNode<'a, TemplateParameterList>>,
    pub(super) template_scope_: Option<ArenaNode<'a, Scope>>,
    pub(super) template_owner_: Option<ArenaNode<'a, ClassEntity>>,
    pub(super) owner_specifiers_: bool,
    pub(super) placeholder_home_: Option<ArenaNode<'a, Scope>>,
    pub(super) namespace_friend_class_: Option<&'a Scope>,
    pub(super) access_point_: Option<AccessPoint<'a>>,
    pub(super) access_scope_: Option<&'a Scope>,
    pub(super) suppress_implicit_: bool,
    pub(super) current_access_: TokenKind,
    pub(super) member_scope_: Option<&'a Scope>,
    pub(super) expression_scope_: Option<ArenaNode<'a, Scope>>,
    pub(super) naming_class_: Option<&'a ClassEntity>,
    pub(super) last_functions_: Option<ArenaNode<'a, FunctionList>>,
    pub(super) last_prefix_: NamePrefix<'a>,
    pub(super) declaration_class_: Option<&'a Scope>,
    pub(super) access_deferral_: Option<&'a Scope>,
    pub(super) base_object_: Option<&'a ClassEntity>,
    pub(super) c_language_: bool,
    pub(super) linkage_extern_: bool,
    pub(super) linkage_specified_: bool,
    pub(super) pending_prototype_: PendingPrototype<'a>,
    pub(super) demanding_: Option<ArenaNode<'a, FunctionEntity>>,
    pub(super) current_epoch_: u32,
    pub(super) initializing_: Option<RefNode<'a, Initializer>>,
    pub(super) unevaluated_: u32,
    pub(super) deferring_: u32,
    pub(super) deferring_reserved_: u32,
    pub(super) template_arguments_: u32,
    pub(super) callee_name_: bool,
    pub(super) soft_substitution_: u32,
    pub(super) failure_: SubstitutionFailure,
    pub(super) substitution_: bool,
    pub(super) direct_class_: Option<&'a ClassEntity>,
    pub(super) standard_only_: bool,
    pub(super) explicit_specialization_: bool,
    pub(super) lexical_limit_: bool,
    pub(super) scratch_: ScratchContext<'s, 'a>,
}

impl<'s, 'a> InstantiationContext<'s, 'a> {
    /// Save and reset analyzer instantiation state (including safely clearing
    /// `analyzer.body_` and `analyzer.switch_statement_`) for the dynamic
    /// extent of `body`, restoring all saved fields and scratch vectors on
    /// normal return or unwind.
    #[inline(always)]
    pub fn with<R, E: From<BadAlloc>>(
        analyzer: &'s Analyzer<'a>,
        depth: u32,
        substitution: bool,
        limit: u32,
        body: impl FnOnce() -> Result<R, E>,
    ) -> Result<R, E> {
        let _context = Self::new(analyzer, depth, substitution, limit).map_err(E::from)?;
        analyzer
            .body_
            .with_cleared(|| analyzer.switch_statement_.with_cleared(body))
    }
}

pub struct SoftSubstitution<'s, 'a> {
    pub(super) a_: &'s Analyzer<'a>,
    pub(super) outer_: SubstitutionFailure,
}
