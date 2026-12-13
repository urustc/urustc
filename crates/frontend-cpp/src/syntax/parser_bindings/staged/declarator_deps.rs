use super::*;
use parser_declarators::DeclaratorDeps;
use parser_stage::FreshAttributes;

impl<'a> DeclaratorDeps<'a, ExpansionFailure> for Integrated {
    fn parse_initializer_clause<'s>(
        this: P<'_, 's, 'a>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        Staged::parse_initializer_clause(this)
    }
    fn collect_attribute_specifiers<'s>(
        this: P<'_, 's, 'a>,
        list: &mut AttributeChain<'s>,
        standard: Option<&mut bool>,
        alignment: CAlignment,
    ) -> Result<bool, Failure> {
        Staged::collect_attribute_specifiers(this, list, standard, alignment)
    }
    fn collect_fresh_attribute_specifiers<'s>(
        this: P<'_, 's, 'a>,
        list: &mut FreshAttributes<'s>,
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
    fn leading_type_attributes<'s>(
        this: P<'_, 's, 'a>,
        attributes: Option<RefNode<'s, Attribute>>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
    ) -> Result<(), BadAlloc> {
        Staged::leading_type_attributes(this, attributes, list)
    }
    fn parse_type_specifier_seq<'s>(
        this: P<'_, 's, 'a>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        context: TypeIdContext,
    ) -> Result<bool, Failure> {
        Staged::parse_type_specifier_seq(this, list, info, context)
    }
    fn continue_type_specifier_seq<'s>(
        this: P<'_, 's, 'a>,
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        context: TypeIdContext,
    ) -> Result<bool, Failure> {
        Staged::continue_type_specifier_seq(this, list, info, context)
    }
    fn add_default_c_int<'s>(
        list: &mut RecordFrame<'_, 's, DeclSpecifier>,
        info: &mut SpecifierInfo<'a, Linked<'s>>,
        location: u32,
    ) -> Result<(), BadAlloc> {
        Staged::add_default_c_int(list, info, location)
    }
}
