use super::*;
use crate::compat::node::DraftNode;
use parser_declarations::DeclarationDeps;
use parser_declarators::CIdentifierList;

impl<'a> DeclarationDeps<'a, ExpansionFailure> for Integrated {
    fn collect_attribute_specifiers<'s>(
        this: P<'_, 's, 'a>,
        list: &mut AttributeChain<'s>,
        standard: Option<&mut bool>,
        alignment: CAlignment,
    ) -> Result<bool, Failure> {
        Staged::collect_attribute_specifiers(this, list, standard, alignment)
    }
    fn parse_decl_specifier_seq<'s>(
        this: P<'_, 's, 'a>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        definite: bool,
        type_only: bool,
        alignment: CAlignment,
    ) -> Result<bool, Failure> {
        Staged::parse_decl_specifier_seq(this, list, info, definite, type_only, alignment)
    }
    fn parse_decl_specifiers<'s>(
        this: P<'_, 's, 'a>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        alignment: CAlignment,
    ) -> Result<bool, Failure> {
        Staged::parse_decl_specifiers(this, list, info, alignment)
    }
    fn parse_declarator_c<'s>(
        this: P<'_, 's, 'a>,
        mode: DeclaratorMode,
    ) -> Result<Option<(RefNode<'s, Declarator>, Vec<CIdentifierList<'s>>)>, Failure> {
        Staged::parse_declarator_c(this, mode)
    }
    fn parse_declarator<'s>(
        this: P<'_, 's, 'a>,
        mode: DeclaratorMode,
    ) -> Result<Option<RefNode<'s, Declarator>>, Failure> {
        Staged::parse_declarator(this, mode)
    }
    fn parse_type_id_specified<'s>(
        this: P<'_, 's, 'a>,
        mode: DeclaratorMode,
        definite: bool,
        specified: Option<&mut SpecifierInfo<'a, Linked<'s>>>,
        context: TypeIdContext,
    ) -> Result<Option<RefNode<'s, TypeId>>, Failure> {
        Staged::parse_type_id_specified(this, mode, definite, specified, context)
    }
    fn parse_conditional_expression<'s>(
        this: P<'_, 's, 'a>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_conditional_expression(this)
    }
    fn parse_initializer_clause<'s>(
        this: P<'_, 's, 'a>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_initializer_clause(this)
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
    fn parse_function_body<'s>(
        this: P<'_, 's, 'a>,
        body: &LateRecord<'s, FunctionBody>,
        allow_ctor_initializer: bool,
    ) -> Result<bool, Failure> {
        Staged::parse_function_body(this, body, allow_ctor_initializer)
    }
    fn parse_declaration_seq<'s>(
        this: P<'_, 's, 'a>,
        list: &mut NodeFrame<'_, 's, Decl>,
        until_brace: bool,
        context: DeclContext,
    ) -> Result<bool, Failure> {
        Staged::parse_declaration_seq(this, list, until_brace, context)
    }
    fn parse_declarator_suffixes<'s>(
        this: P<'_, 's, 'a>,
        mode: DeclaratorMode,
        declarator: &mut DraftNode<'s, Declarator>,
        attributes: &mut AttributeChain<'s>,
        named: bool,
        member_of: Option<ScopeRef<'a>>,
    ) -> Result<bool, Failure> {
        Staged::parse_declarator_suffixes(
            this, mode, declarator, attributes, named, member_of, false, None,
        )
    }
    fn parse_asm_declaration<'s>(this: P<'_, 's, 'a>) -> Result<Option<Node<'s, Decl>>, Failure> {
        Staged::parse_asm_declaration(this)
    }
}
