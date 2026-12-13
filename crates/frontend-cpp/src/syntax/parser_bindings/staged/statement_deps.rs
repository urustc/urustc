use super::*;
use crate::compat::node::DraftVal;
use parser_statements::StatementDeps;

impl<'a> StatementDeps<'a, ExpansionFailure> for Integrated {
    fn collect_attribute_specifiers<'s>(
        this: P<'_, 's, 'a>,
        list: &mut AttributeChain<'s>,
        standard: Option<&mut bool>,
        alignment: CAlignment,
    ) -> Result<bool, Failure> {
        Staged::collect_attribute_specifiers(this, list, standard, alignment)
    }
    fn parse_braced_init_list<'s>(
        this: P<'_, 's, 'a>,
    ) -> Result<Option<Node<'s, BracedInitList>>, Failure> {
        Staged::parse_braced_init_list(this)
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
    fn parse_declaration<'s>(
        this: P<'_, 's, 'a>,
        context: DeclContext,
        leading: Option<RefNode<'s, Attribute>>,
    ) -> Result<Option<Node<'s, Decl>>, Failure> {
        Staged::parse_declaration(this, context, leading)
    }
    fn parse_declarator<'s>(
        this: P<'_, 's, 'a>,
        mode: DeclaratorMode,
    ) -> Result<Option<RefNode<'s, Declarator>>, Failure> {
        Staged::parse_declarator(this, mode)
    }
    fn parse_initializer<'s>(
        this: P<'_, 's, 'a>,
        allow_parenthesized: bool,
    ) -> Result<Option<RefNode<'s, Initializer>>, Failure> {
        Staged::parse_initializer(this, allow_parenthesized)
    }
    fn parse_using<'s>(this: P<'_, 's, 'a>) -> Result<Option<Node<'s, Decl>>, Failure> {
        Staged::parse_using(this)
    }
    fn parse_handlers<'s>(
        this: P<'_, 's, 'a>,
        handlers: &mut RecordFrame<'_, 's, Handler>,
    ) -> Result<bool, Failure> {
        Staged::parse_handlers(this, handlers)
    }
    fn declare_declarator<'s>(
        mut this: P<'_, 's, 'a>,
        declarator: RefNode<'s, Declarator>,
        info: &SpecifierInfo<'a, Linked<'s>>,
    ) -> Result<(), Failure> {
        Staged::declare_declarator(&mut this, declarator, info)
    }
    fn declarator_is_empty(declarator: RefNode<'_, Declarator>) -> bool {
        parser_declarators::declarator_is_empty(declarator.get())
    }
    fn at_constinit_specifier(this: P<'_, '_, 'a>) -> Result<bool, Failure> {
        Staged::at_constinit_specifier(this)
    }
    fn parse_binding_names<'s>(
        mut this: P<'_, 's, 'a>,
        rf: &mut TokenKind,
        hidden: &mut Option<&'a Identifier>,
        names: &mut Vec<RefNode<'s, Declarator>>,
    ) -> Result<bool, Failure> {
        Staged::parse_binding_names(&mut this, rf, hidden, names)
    }
    fn binding_declarator<'s>(
        mut this: P<'_, 's, 'a>,
        hidden: &'a Identifier,
        rf: TokenKind,
        location: u32,
    ) -> Result<Option<RefNode<'s, Declarator>>, Failure> {
        Staged::binding_declarator(&mut this, hidden, rf, location)
    }
    fn binding_declarators<'s>(
        mut this: P<'_, 's, 'a>,
        names: &[RefNode<'s, Declarator>],
        info: &SpecifierInfo<'a, Linked<'s>>,
        object: DraftVal<'s, InitDeclarator>,
    ) -> Result<ArenaSlice<'s, InitDeclarator>, Failure> {
        Staged::binding_declarators(&mut this, names, info, object)
    }
}
