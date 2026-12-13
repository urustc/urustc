use super::*;
use parser_unit::UnitDeps;

impl<'a> UnitDeps<'a, ExpansionFailure> for Integrated {
    fn parse_lambda_body<'s>(
        this: P<'_, 's, 'a>,
    ) -> Result<Option<Node<'s, CompoundStmt>>, Failure> {
        Staged::parse_lambda_body(this)
    }
    fn parse_compound_statement<'s>(
        this: P<'_, 's, 'a>,
        new_scope: bool,
    ) -> Result<Option<Node<'s, CompoundStmt>>, Failure> {
        Staged::parse_compound_statement(this, new_scope)
    }
    fn parse_handler<'s>(
        this: P<'_, 's, 'a>,
        handler: &mut DraftVal<'s, Handler>,
    ) -> Result<bool, Failure> {
        Staged::parse_handler(this, handler)
    }
    fn parse_declaration<'s>(
        this: P<'_, 's, 'a>,
        context: DeclContext,
        leading: Option<RefNode<'s, Attribute>>,
    ) -> Result<Option<Node<'s, Decl>>, Failure> {
        Staged::parse_declaration(this, context, leading)
    }
    fn parse_braced_init_list<'s>(
        this: P<'_, 's, 'a>,
    ) -> Result<Option<Node<'s, BracedInitList>>, Failure> {
        Staged::parse_braced_init_list(this)
    }
    fn parse_expression_list<'s>(
        this: P<'_, 's, 'a>,
        list: &mut NodeFrame<'_, 's, Expr>,
        close: TokenKind,
    ) -> Result<bool, Failure> {
        Staged::parse_expression_list(this, list, close)
    }
}
