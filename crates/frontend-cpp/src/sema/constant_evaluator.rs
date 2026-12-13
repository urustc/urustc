//! Translation of dev/src/sema/constant_evaluator.h.
//! Method bodies retain their separate constant_evaluator.cpp mapping.
//! Reverse member order retains C++ destruction order.
#![forbid(unsafe_code)]

use super::analyzer_h::{Analyzer, Message};
use super::ast_expressions_h::BinaryExpr;
use super::semantic_graph_h::Scope;
use crate::compat::arena_h::ArenaNode;
use crate::compat::node::Node;

/// Accepted scope arguments for [`Analyzer::integral_constant`].
/// `Option<&'a Scope>` is retained only for lowering's already-analyzed
/// semantic expressions, which evaluate via `ConstantInterpreter` without a
/// scope.
pub(super) trait ScopeArg<'a> {
    fn into_opt_scope(self) -> Option<ArenaNode<'a, Scope>>;
}

impl<'a> ScopeArg<'a> for Option<&'a Scope> {
    #[inline(always)]
    fn into_opt_scope(self) -> Option<ArenaNode<'a, Scope>> {
        None
    }
}

impl<'a> ScopeArg<'a> for Option<ArenaNode<'a, Scope>> {
    #[inline(always)]
    fn into_opt_scope(self) -> Option<ArenaNode<'a, Scope>> {
        self
    }
}

impl<'a> ScopeArg<'a> for ArenaNode<'a, Scope> {
    #[inline(always)]
    fn into_opt_scope(self) -> Option<ArenaNode<'a, Scope>> {
        Some(self)
    }
}

/// The evaluator of one integral constant expression of types mode: a local
/// of the function that makes it, like a ConstantInterpreter ("constant
/// evaluation objects"), holding the analyzer's shared borrow for 'e.
pub struct ConstantEvaluator<'e, 'a> {
    pub(super) spine_: Vec<Node<'a, BinaryExpr>>,
    pub(super) failure_: Option<Message>,
    pub(super) failure_location_: u32,
    pub(super) skipping_: u32,
    pub(super) scope_: Option<ArenaNode<'a, Scope>>,
    pub(super) analyzer_: &'e Analyzer<'a>,
}
impl<'e, 'a> ConstantEvaluator<'e, 'a> {
    #[inline(always)]
    pub fn failure_location(&self) -> u32 {
        self.failure_location_
    }
    #[inline(always)]
    pub fn failure(&self) -> Option<Message> {
        self.failure_
    }
}
