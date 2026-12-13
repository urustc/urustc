//! Direct bindings for calls between the mapped grammar files.
use super::*;
use crate::compat::BadAlloc;
use crate::compat::node::{DraftVal, LateRecord, Node, RefNode};
use gnu_builtins_h::GnuTrait;
use identifier_table_h::Identifier;
use parser_constraints::ConstraintDeps;
use parser_names::NameDeps;
use parser_stage::{
    AttributeChain, BodyQueue, CommitDeps, LambdaQueue, Ps, QueueMark, ReadingLambdas,
};
use scratch_list_h::{NodeFrame, RecordFrame};

mod c_expression_deps;
mod declaration_deps;
mod declarator_deps;
mod expression_deps;
mod specifier_deps;
mod statement_deps;
mod unit_deps;

type Failure = ParserFailure<ExpansionFailure>;
type P<'p, 's, 'a> = Ps<'p, 's, 'a, ExpansionFailure>;

/// The whole grammar: every dependency is the mapped function itself.
///
/// Its trait implementations name one failure type and carry no inline
/// attribute, and must stay so. rustc counts every trait-impl method as
/// reachable from other crates, and walks the body of a reachable method
/// that is generic or `#[inline]`: everything such a body calls is then
/// exported from this crate. An exported grammar function keeps its dead
/// callback parameters (LLVM removes them only from local functions) and
/// loses interprocedural register allocation; the first build of this file
/// measured +0.97% instructions on the syntax workload from that alone.
/// Without the attribute LLVM still inlines these one-call bodies.
pub(crate) struct Integrated;
/// The staged grammar over it.
pub(crate) type Staged<'a> = parser_stage::Staged<'a, ExpansionFailure, Integrated>;

impl<'a> CommitDeps<'a, ExpansionFailure> for Integrated {
    fn parse_deferred_lambdas<'s>(
        this: P<'_, 's, 'a>,
        from: QueueMark<'s, LambdaQueue>,
    ) -> Result<(), Failure> {
        Staged::parse_deferred_lambdas(this, from)
    }
    fn parse_deferred_reading_lambdas<'s>(
        this: P<'_, 's, 'a>,
        from: QueueMark<'s, ReadingLambdas>,
    ) -> Result<(), Failure> {
        Staged::parse_deferred_reading_lambdas(this, from)
    }
}

impl<'a> ConstraintDeps<'a, ExpansionFailure> for Integrated {
    fn parse_name<'s>(
        this: P<'_, 's, 'a>,
        mode: NameMode,
        info: &mut NameInfo<'a>,
    ) -> Result<Option<RefNode<'s, Name>>, Failure> {
        Staged::parse_name_into(this, mode, info)
    }
    fn parse_primary_expression<'s>(
        this: P<'_, 's, 'a>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_primary_expression(this)
    }
    fn parse_binary<'s>(
        this: P<'_, 's, 'a>,
        precedence: i32,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_binary(this, precedence)
    }
    fn parse_parameter_clause<'s>(
        this: P<'_, 's, 'a>,
        declarator_scope: Option<ScopeRef<'a>>,
        requires_parameters: bool,
    ) -> Result<Option<RefNode<'s, ParameterClause>>, Failure> {
        Staged::parse_parameter_clause(this, declarator_scope, requires_parameters)
    }
}

impl<'a> NameDeps<'a, ExpansionFailure> for Integrated {
    fn parse_gnu_decltype_operand<'s>(
        this: P<'_, 's, 'a>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_gnu_decltype_operand(this)
    }
    fn parse_type_id<'s>(
        this: P<'_, 's, 'a>,
        mode: DeclaratorMode,
        definite: bool,
        context: TypeIdContext,
    ) -> Result<Option<RefNode<'s, TypeId>>, Failure> {
        Staged::parse_type_id(this, mode, definite, context)
    }
    fn parse_type_id_from_name<'s>(
        this: P<'_, 's, 'a>,
        name: RefNode<'s, Name>,
        info: &NameInfo<'a>,
        start: u32,
    ) -> Result<Option<RefNode<'s, TypeId>>, Failure> {
        Staged::parse_type_id_from_name(this, name, info, start)
    }
    fn primary_from_name<'s>(
        this: P<'_, 's, 'a>,
        name: RefNode<'s, Name>,
        info: &mut NameInfo<'a>,
        start: u32,
        constraint_operand: bool,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::primary_from_name(this, name, info, start, constraint_operand)
    }
    fn continue_assignment_expression<'s>(
        this: P<'_, 's, 'a>,
        left: Node<'s, Expr>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::continue_assignment_expression(this, left)
    }
    fn parse_assignment_expression<'s>(
        this: P<'_, 's, 'a>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_assignment_expression(this)
    }
    fn parse_expression<'s>(this: P<'_, 's, 'a>) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_expression(this)
    }
}
