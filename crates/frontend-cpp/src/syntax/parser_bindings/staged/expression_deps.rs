use super::*;
use parser_expressions::ExpressionDeps;

impl<'a> ExpressionDeps<'a, ExpansionFailure> for Integrated {
    fn parse_initializer_clause<'s>(
        this: P<'_, 's, 'a>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_initializer_clause(this)
    }
    fn parse_conditional_expression<'s>(
        this: P<'_, 's, 'a>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_conditional_expression(this)
    }
    fn parse_cast_expression<'s>(this: P<'_, 's, 'a>) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_cast_expression(this)
    }
    fn continue_expression<'s>(
        this: P<'_, 's, 'a>,
        primary: Node<'s, Expr>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::continue_expression(this, primary)
    }
    fn parse_typeof_operand<'s>(this: P<'_, 's, 'a>) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_typeof_operand(this)
    }
    fn parse_left_fold<'s>(
        this: P<'_, 's, 'a>,
        start: u32,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_left_fold(this, start)
    }
    fn parse_fold_rest<'s>(
        this: P<'_, 's, 'a>,
        start: u32,
        left: Option<Node<'s, Expr>>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_fold_rest(this, start, left)
    }
    fn parse_builtin_trait<'s>(
        this: P<'_, 's, 'a>,
        r#trait: GnuTrait,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_builtin_trait(this, r#trait)
    }
    fn parse_postfix_expression<'s>(
        this: P<'_, 's, 'a>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_postfix_expression(this)
    }
    fn parse_postfix_suffixes<'s>(
        this: P<'_, 's, 'a>,
        expr: Node<'s, Expr>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_postfix_suffixes(this, expr)
    }
    fn parse_new<'s>(this: P<'_, 's, 'a>) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_new(this)
    }
    fn parse_delete<'s>(this: P<'_, 's, 'a>) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_delete(this)
    }
    fn parse_type_trait<'s>(
        this: P<'_, 's, 'a>,
        keyword: TokenKind,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_type_trait(this, keyword)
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
    fn collect_attribute_specifiers<'s>(
        this: P<'_, 's, 'a>,
        list: &mut AttributeChain<'s>,
        standard: Option<&mut bool>,
        alignment: CAlignment,
    ) -> Result<bool, Failure> {
        Staged::collect_attribute_specifiers(this, list, standard, alignment)
    }
    fn parse_compound_statement<'s>(
        this: P<'_, 's, 'a>,
        new_scope: bool,
    ) -> Result<Option<Node<'s, CompoundStmt>>, Failure> {
        Staged::parse_compound_statement(this, new_scope)
    }
    fn parse_initializer<'s>(
        this: P<'_, 's, 'a>,
        allow_parenthesized: bool,
    ) -> Result<Option<RefNode<'s, Initializer>>, Failure> {
        Staged::parse_initializer(this, allow_parenthesized)
    }
    fn parse_template_parameter_clause<'s>(
        this: P<'_, 's, 'a>,
    ) -> Result<Option<RefNode<'s, TemplateParameterList>>, Failure> {
        Staged::parse_template_parameter_clause(this)
    }
    fn coroutine_operator<'s>(
        this: P<'_, 's, 'a>,
        keyword: Option<&'a Identifier>,
    ) -> Result<bool, Failure> {
        Staged::coroutine_operator(this, keyword)
    }
    fn coroutine_operation<'s>(
        this: P<'_, 's, 'a>,
        kind: TokenKind,
        operand: Option<Node<'s, Expr>>,
        location: u32,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::coroutine_operation(this, kind, operand, location)
    }
    fn parenthesized_from_name<'s>(
        this: P<'_, 's, 'a>,
        start: u32,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parenthesized_from_name(this, start)
    }
    fn parse_sizeof_operand<'s>(
        this: P<'_, 's, 'a>,
        r#type: &mut Option<RefNode<'s, TypeId>>,
        operand: &mut Option<Node<'s, Expr>>,
        parenthesized: &mut bool,
        function_types: bool,
    ) -> Result<bool, Failure> {
        Staged::parse_sizeof_operand(this, r#type, operand, parenthesized, function_types)
    }
    fn parse_lambda<'s>(this: P<'_, 's, 'a>) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_lambda(this)
    }
    fn parse_generic_selection<'s>(this: P<'_, 's, 'a>) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_generic_selection(this)
    }
    fn parse_choose_expression<'s>(this: P<'_, 's, 'a>) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_choose_expression(this)
    }
    fn local_label<'s>(this: &P<'_, 's, 'a>, name: &'a Identifier) -> &'a Identifier {
        Staged::local_label_ident(this, name)
    }
    fn parse_throw_types<'s>(
        this: P<'_, 's, 'a>,
    ) -> Result<Option<ArenaSlice<'s, OptRef<TypeId>>>, Failure> {
        Staged::parse_throw_types(this)
    }
}
