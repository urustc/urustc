use super::*;
use parser_c_expressions::CExpressionDeps;

impl<'a> CExpressionDeps<'a, ExpansionFailure> for Integrated {
    fn parse_declaration<'s>(
        this: P<'_, 's, 'a>,
        context: DeclContext,
        leading: Option<RefNode<'s, Attribute>>,
    ) -> Result<Option<Node<'s, Decl>>, Failure> {
        Staged::parse_declaration(this, context, leading)
    }
}
