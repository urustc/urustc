use super::*;
use parser_specifiers::SpecifierDeps;

impl<'a> SpecifierDeps<'a, ExpansionFailure> for Integrated {
    fn continue_expression<'s>(
        this: P<'_, 's, 'a>,
        primary: Node<'s, Expr>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::continue_expression(this, primary)
    }
    fn parse_builtin_trait<'s>(
        this: P<'_, 's, 'a>,
        r#trait: GnuTrait,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_builtin_trait(this, r#trait)
    }
    fn parse_typeof_operand<'s>(this: P<'_, 's, 'a>) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_typeof_operand(this)
    }
    fn parse_declaration_seq<'s>(
        this: P<'_, 's, 'a>,
        list: &mut NodeFrame<'_, 's, Decl>,
        until_brace: bool,
        context: DeclContext,
    ) -> Result<bool, Failure> {
        Staged::parse_declaration_seq(this, list, until_brace, context)
    }
    fn parse_deferred_bodies<'s>(
        this: P<'_, 's, 'a>,
        from: QueueMark<'s, BodyQueue>,
    ) -> Result<bool, Failure> {
        Staged::parse_deferred_bodies(this, from)
    }
}
