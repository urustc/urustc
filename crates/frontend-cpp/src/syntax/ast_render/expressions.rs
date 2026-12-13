//! Translation of dev/src/syntax/ast_render.cpp.
#![forbid(unsafe_code)]
use super::ast_h::*;
use super::ast_names_h::SliceIter;
use super::ast_render_h::SyntaxRenderer;
use super::ast_statements_h::compound_statements;
use super::gnu_builtins_cpp::GnuTraitName;
use super::identifier_table_h::Identifier;
use super::token_kind_cpp::{TokenKindSpelling, TokenKindSpelling_alternative};
use super::token_kind_h::TokenKind;
use crate::compat::node::{Node, OptChild, SpellingLink};
use crate::compat::{
    byte_string::{ByteString, StringError},
    vector,
};

fn IsWordStart(c: u8) -> bool {
    c.is_ascii_lowercase() || c.is_ascii_uppercase() || c == b'_' || c.is_ascii_digit() || c >= 0x80
}
fn IsCvKeyword(kind: TokenKind) -> bool {
    kind == TokenKind::KW_CONST || kind == TokenKind::KW_VOLATILE || kind == TokenKind::KW_RESTRICT
}

impl<'out, 'ast> SyntaxRenderer<'out, 'ast> {
    fn text_spelling(&mut self, spelling: &SpellingLink) -> Result<(), StringError> {
        self.out_.append(spelling.bytes())
    }

    #[inline(never)]
    pub(super) fn identifier(
        &mut self,
        identifier: Option<&Identifier>,
    ) -> Result<(), StringError> {
        if let Some(identifier) = identifier {
            crate::compat::cpp_try!(self.out_.append(identifier.spelling_bytes()));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn name_parts(
        &mut self,
        global: bool,
        typename_keyword: bool,
        typename_implied: bool,
        components: &'ast [NameComponent],
    ) -> Result<(), StringError> {
        {
            if typename_keyword && !typename_implied {
                crate::compat::cpp_try!(self.text(b"typename "));
            }
            if global {
                crate::compat::cpp_try!(self.text(b"::"));
            }
            let qualified = global || components.len() > 1;
            for (i, component) in components.iter().enumerate() {
                if i != 0 {
                    crate::compat::cpp_try!(self.text(b"::"));
                }
                crate::compat::cpp_try!(self.component(component, qualified));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub fn name(
        &mut self,
        name: RefNode<'ast, Name>,
        typename_keyword: bool,
    ) -> Result<(), StringError> {
        let name = name.get();
        let print_typename =
            typename_keyword && name.typename_keyword.get() && !name.typename_implied.get();
        self.name_parts(
            name.global,
            print_typename,
            false,
            name.components.as_slice(),
        )
    }

    #[inline(never)]
    pub(super) fn component(
        &mut self,
        component: &'ast NameComponent,
        qualified: bool,
    ) -> Result<(), StringError> {
        {
            if component.template_keyword {
                crate::compat::cpp_try!(self.text(b"template "));
            }
            match component.kind {
                NameComponentKind::Identifier => {
                    crate::compat::cpp_try!(self.identifier(component.identifier()))
                }
                NameComponentKind::Operator => {
                    let mut op = ByteString::new();
                    if component.op == TokenKind::KW_NEW || component.op == TokenKind::KW_DELETE {
                        op = crate::compat::cpp_try!(ByteString::from_bytes(
                            TokenKindSpelling(component.op).to_bytes(),
                        ));
                        if component.array_form {
                            crate::compat::cpp_try!(op.append(b"[]"));
                        }
                    } else if component.op == TokenKind::OP_LPAREN {
                        crate::compat::cpp_try!(op.append(b"()"));
                    } else if component.op == TokenKind::OP_LSQUARE {
                        crate::compat::cpp_try!(op.append(b"[]"));
                    } else if component.op == TokenKind::OP_RSHIFT {
                        crate::compat::cpp_try!(op.append(b">>"));
                    } else {
                        crate::compat::cpp_try!(
                            op.append(
                                TokenKindSpelling_alternative(component.op, component.alternative,)
                                    .to_bytes(),
                            )
                        );
                    }
                    crate::compat::cpp_try!(self.text(b"operator"));
                    if qualified && !op.as_bytes().is_empty() && IsWordStart(op.as_bytes()[0]) {
                        crate::compat::cpp_try!(self.text(b" "));
                    }
                    crate::compat::cpp_try!(self.out_.append(op.as_bytes()));
                }
                NameComponentKind::Conversion => {
                    let conversion = component.conversion().expect("conversion");
                    let ty = crate::compat::cpp_try!(RenderTypeId(conversion));
                    crate::compat::cpp_try!(self.text(b"operator"));
                    if qualified && !ty.as_bytes().is_empty() && IsWordStart(ty.as_bytes()[0]) {
                        crate::compat::cpp_try!(self.text(b" "));
                    }
                    crate::compat::cpp_try!(self.out_.append(ty.as_bytes()));
                }
                NameComponentKind::LiteralOperator => {
                    crate::compat::cpp_try!(self.text(b"operator\"\""));
                    crate::compat::cpp_try!(self.identifier(component.identifier()));
                }
                NameComponentKind::Destructor => {
                    crate::compat::cpp_try!(self.text(b"~"));
                    if component.destructor_decltype {
                        crate::compat::cpp_try!(self.text(b"decltype("));
                        let decltype_operand =
                            component.decltype_operand().expect("decltype_operand");
                        crate::compat::cpp_try!(self.expression(decltype_operand));
                        crate::compat::cpp_try!(self.text(b")"));
                    } else {
                        crate::compat::cpp_try!(self.identifier(component.identifier()));
                    }
                }
                NameComponentKind::Decltype => {
                    crate::compat::cpp_try!(self.text(b"decltype("));
                    let decltype_operand = component.decltype_operand().expect("decltype_operand");
                    crate::compat::cpp_try!(self.expression(decltype_operand));
                    crate::compat::cpp_try!(self.text(b")"));
                }
                _ => {}
            }
            if component.has_arguments {
                crate::compat::cpp_try!(self.text(b"<"));
                crate::compat::cpp_try!(self.template_arguments(&component.arguments));
                crate::compat::cpp_try!(self.text(b">"));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub fn template_arguments(
        &mut self,
        arguments: &'ast ListLink<TemplateArgument>,
    ) -> Result<(), StringError> {
        {
            for (i, argument) in arguments.iter().enumerate() {
                if i != 0 {
                    crate::compat::cpp_try!(self.text(b","));
                }
                if let Some(ty) = argument.r#type.get() {
                    crate::compat::cpp_try!(self.type_id(ty));
                } else {
                    crate::compat::cpp_try!(
                        self.expression(argument.expression.get().expect("expression"))
                    );
                }
                if argument.pack {
                    crate::compat::cpp_try!(self.text(b"..."));
                }
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn specifier(&mut self, specifier: &'ast DeclSpecifier) -> Result<(), StringError> {
        {
            match specifier.kind {
                DeclSpecKind::Keyword => {
                    crate::compat::cpp_try!(
                        self.text(TokenKindSpelling(specifier.keyword).to_bytes())
                    );
                    if IsCvKeyword(specifier.keyword) {
                        crate::compat::cpp_try!(self.text(b" "));
                    }
                }
                DeclSpecKind::Name => {
                    let name = specifier.name().expect("name");
                    crate::compat::cpp_try!(self.name(name, true))
                }
                DeclSpecKind::ConstrainedAuto => {
                    let name = specifier.name().expect("name");
                    crate::compat::cpp_try!(self.name(name, false));
                    crate::compat::cpp_try!(self.text(
                        if specifier.keyword == TokenKind::KW_AUTO {
                            b" auto"
                        } else {
                            b" decltype(auto)"
                        }
                    ));
                }
                DeclSpecKind::Constinit => {
                    crate::compat::cpp_try!(self.text(
                        if specifier.keyword == TokenKind::KW_CONSTINIT {
                            b"constinit "
                        } else {
                            b"__constinit "
                        }
                    ));
                }
                DeclSpecKind::AtomicQualifier => {
                    crate::compat::cpp_try!(self.text(b"_Atomic "));
                }
                DeclSpecKind::DecltypeAuto => {
                    crate::compat::cpp_try!(self.text(b"decltype(auto)"));
                }
                DeclSpecKind::Decltype => {
                    crate::compat::cpp_try!(self.text(b"decltype("));
                    let operand = specifier.operand().expect("operand");
                    crate::compat::cpp_try!(self.expression(operand));
                    crate::compat::cpp_try!(self.text(b")"));
                }
                DeclSpecKind::CAutoType => {
                    crate::compat::cpp_try!(self.text(
                        if specifier.keyword == TokenKind::KW_AUTO {
                            b"auto"
                        } else {
                            b"__auto_type"
                        },
                    ));
                }
                DeclSpecKind::Class => {
                    let class_specifier = specifier.class_specifier().expect("class_specifier");
                    crate::compat::cpp_try!(self.class_specifier(class_specifier))
                }
                DeclSpecKind::Elaborated => {
                    crate::compat::cpp_try!(
                        self.text(TokenKindSpelling(specifier.keyword).to_bytes())
                    );
                    crate::compat::cpp_try!(self.text(b" "));
                    let name = specifier.name().expect("name");
                    crate::compat::cpp_try!(self.name(name, true));
                }
                DeclSpecKind::Enum => {
                    let enum_specifier = specifier.enum_specifier().expect("enum_specifier");
                    crate::compat::cpp_try!(self.enum_specifier(enum_specifier))
                }
                DeclSpecKind::Mode => {
                    crate::compat::cpp_try!(self.text(b"__attribute__((__mode__("));
                    crate::compat::cpp_try!(self.identifier(specifier.mode()));
                    crate::compat::cpp_try!(self.text(b")))"));
                }
                DeclSpecKind::Vector => {
                    crate::compat::cpp_try!(self.text(
                        if specifier.keyword == TokenKind::KW_SIZEOF {
                            b"__attribute__((__vector_size__("
                        } else {
                            b"__attribute__((__ext_vector_type__("
                        },
                    ));
                    let operand = specifier.operand().expect("operand");
                    crate::compat::cpp_try!(self.expression(operand));
                    crate::compat::cpp_try!(self.text(b")))"));
                }
                _ => {}
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn class_specifier(
        &mut self,
        specifier: RefNode<'ast, ClassSpecifier>,
    ) -> Result<(), StringError> {
        {
            let specifier = specifier.get();
            crate::compat::cpp_try!(self.text(TokenKindSpelling(specifier.key).to_bytes()));
            crate::compat::cpp_try!(self.text(b" "));
            if let Some(name) = specifier.name.get() {
                crate::compat::cpp_try!(self.name(name, true));
            }
            if specifier.r#final {
                crate::compat::cpp_try!(self.text(b"final"));
            }
            if specifier.has_base_clause {
                crate::compat::cpp_try!(self.text(b":"));
                for (i, base) in specifier.bases.iter().enumerate() {
                    if i != 0 {
                        crate::compat::cpp_try!(self.text(b","));
                    }
                    if base.is_virtual && base.virtual_first {
                        crate::compat::cpp_try!(self.text(b"virtual"));
                    }
                    if base.has_access {
                        crate::compat::cpp_try!(
                            self.text(TokenKindSpelling(base.access).to_bytes())
                        );
                    }
                    if base.is_virtual && !base.virtual_first {
                        crate::compat::cpp_try!(self.text(b"virtual"));
                    }
                    crate::compat::cpp_try!(self.name(base.name.get().expect("name"), true));
                    if base.pack {
                        crate::compat::cpp_try!(self.text(b"..."));
                    }
                }
            }
            crate::compat::cpp_try!(self.text(b"{"));
            for member in specifier.members.iter() {
                crate::compat::cpp_try!(self.declaration(member.get().expect("member")));
            }
            crate::compat::cpp_try!(self.text(b"}"));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn enum_specifier(
        &mut self,
        specifier: RefNode<'ast, EnumSpecifier>,
    ) -> Result<(), StringError> {
        {
            let specifier = specifier.get();
            crate::compat::cpp_try!(self.text(b"enum "));
            if specifier.scoped {
                crate::compat::cpp_try!(self.text(TokenKindSpelling(specifier.key).to_bytes()));
                crate::compat::cpp_try!(self.text(b" "));
            }
            if let Some(name) = specifier.name.get() {
                crate::compat::cpp_try!(self.name(name, true));
            }
            if let Some(underlying) = specifier.underlying.get() {
                crate::compat::cpp_try!(self.text(b":"));
                crate::compat::cpp_try!(self.type_id(underlying));
            }
            if !specifier.has_body {
                return Ok(());
            }
            crate::compat::cpp_try!(self.text(b"{"));
            for (i, enumerator) in specifier.enumerators.iter().enumerate() {
                if i != 0 {
                    crate::compat::cpp_try!(self.text(b","));
                }
                crate::compat::cpp_try!(self.identifier(enumerator.name.get()));
                if let Some(value) = enumerator.value.get() {
                    crate::compat::cpp_try!(self.text(b"="));
                    crate::compat::cpp_try!(self.expression(value));
                }
            }
            if specifier.trailing_comma.get() {
                crate::compat::cpp_try!(self.text(b","));
            }
            crate::compat::cpp_try!(self.text(b"}"));
        }
        Ok(())
    }

    pub fn specifiers(
        &mut self,
        specifiers: ArenaSlice<'ast, DeclSpecifier>,
    ) -> Result<(), StringError> {
        {
            for specifier in specifiers.iter() {
                crate::compat::cpp_try!(self.specifier(specifier));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub fn type_id(&mut self, ty: RefNode<'ast, TypeId>) -> Result<(), StringError> {
        {
            let ty = ty.get();
            crate::compat::cpp_try!(self.specifiers(ty.specifiers.view()));
            if let Some(declarator) = ty.declarator.get() {
                crate::compat::cpp_try!(self.declarator(declarator));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub fn declarator(&mut self, declarator: RefNode<'ast, Declarator>) -> Result<(), StringError> {
        {
            let declarator = declarator.get();
            for pointer in declarator.pointers.iter() {
                if pointer.kind == TokenKind::OP_COLON2 {
                    crate::compat::cpp_try!(
                        self.name(pointer.class_name.get().expect("class_name"), true)
                    );
                    crate::compat::cpp_try!(self.text(b"::*"));
                } else {
                    crate::compat::cpp_try!(self.text(
                        TokenKindSpelling_alternative(pointer.kind, pointer.alternative).to_bytes(),
                    ));
                }
                for cv in pointer.cv.iter() {
                    crate::compat::cpp_try!(self.text(TokenKindSpelling(*cv).to_bytes()));
                    crate::compat::cpp_try!(self.text(b" "));
                }
                if pointer.atomic {
                    crate::compat::cpp_try!(self.text(b"_Atomic "));
                }
            }
            if declarator.pack.get() == PackPosition::BeforeName {
                crate::compat::cpp_try!(self.text(b"..."));
            }
            if let Some(name) = declarator.name.get() {
                crate::compat::cpp_try!(self.name(name, true));
            }
            if let Some(nested) = declarator.nested.get() {
                crate::compat::cpp_try!(self.text(b"("));
                crate::compat::cpp_try!(self.declarator(nested));
                crate::compat::cpp_try!(self.text(b")"));
            }
            for suffix in declarator.suffixes.iter() {
                if suffix.kind == DeclaratorSuffixKind::Array {
                    crate::compat::cpp_try!(self.text(b"["));
                    if suffix.array_static {
                        crate::compat::cpp_try!(self.text(b"static "));
                    }
                    if suffix.array_cv & 1 != 0 {
                        crate::compat::cpp_try!(self.text(b"const "));
                    }
                    if suffix.array_cv & 2 != 0 {
                        crate::compat::cpp_try!(self.text(b"volatile "));
                    }
                    if suffix.array_cv & DeclaratorSuffix::kArrayAtomic != 0 {
                        crate::compat::cpp_try!(self.text(b"_Atomic "));
                    }
                    if suffix.array_cv & DeclaratorSuffix::kArrayRestrict != 0 {
                        crate::compat::cpp_try!(self.text(b"restrict "));
                    }
                    if suffix.array_star {
                        crate::compat::cpp_try!(self.text(b"*"));
                    }
                    if let Some(bound) = suffix.bound.get() {
                        crate::compat::cpp_try!(self.expression(bound));
                    }
                    crate::compat::cpp_try!(self.text(b"]"));
                    continue;
                }
                crate::compat::cpp_try!(
                    self.parameters(suffix.parameters.get().expect("parameters"))
                );
                for qualifier in suffix.qualifiers.iter() {
                    crate::compat::cpp_try!(self.function_qualifier(qualifier));
                }
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub fn parameters(
        &mut self,
        clause: RefNode<'ast, ParameterClause>,
    ) -> Result<(), StringError> {
        {
            let clause = clause.get();
            crate::compat::cpp_try!(self.text(b"("));
            for (i, parameter) in clause.parameters.iter().enumerate() {
                let parameter = parameter.get().expect("parameter").get();
                if i != 0 {
                    crate::compat::cpp_try!(self.text(b","));
                }
                crate::compat::cpp_try!(self.specifiers(parameter.specifiers.view()));
                if let Some(declarator) = parameter.declarator.get() {
                    crate::compat::cpp_try!(self.declarator(declarator));
                }
                if let Some(default_argument) = parameter.default_argument.get() {
                    crate::compat::cpp_try!(self.text(b"="));
                    crate::compat::cpp_try!(self.initializer(default_argument));
                }
            }
            if clause.ellipsis {
                crate::compat::cpp_try!(self.text(
                    if clause.parameters.empty() || clause.ellipsis_without_comma {
                        b"..."
                    } else {
                        b",..."
                    },
                ));
            }
            crate::compat::cpp_try!(self.text(b")"));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn throw_specification(
        &mut self,
        types: &'ast OptRefList<TypeId>,
    ) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.text(b"throw("));
        for (i, throw_type) in types.iter().enumerate() {
            if i != 0 {
                crate::compat::cpp_try!(self.text(b","));
            }
            crate::compat::cpp_try!(self.type_id(throw_type.get().expect("throw_type")));
        }
        crate::compat::cpp_try!(self.text(b")"));
        Ok(())
    }

    #[inline(never)]
    pub fn function_qualifier(
        &mut self,
        qualifier: &'ast FunctionQualifier,
    ) -> Result<(), StringError> {
        {
            match qualifier.kind {
                FunctionQualifierKind::Cv => {
                    crate::compat::cpp_try!(
                        self.text(TokenKindSpelling(qualifier.token).to_bytes())
                    );
                    crate::compat::cpp_try!(self.text(b" "));
                }
                FunctionQualifierKind::Ref => {
                    crate::compat::cpp_try!(
                        self.text(TokenKindSpelling(qualifier.token).to_bytes())
                    )
                }
                FunctionQualifierKind::Noexcept => {
                    crate::compat::cpp_try!(self.text(b"noexcept"));
                    if qualifier.has_operand {
                        crate::compat::cpp_try!(self.text(b"("));
                        crate::compat::cpp_try!(self.expression(
                            qualifier.noexcept_operand.get().expect("noexcept_operand")
                        ));
                        crate::compat::cpp_try!(self.text(b")"));
                    }
                }
                FunctionQualifierKind::Throw => {
                    crate::compat::cpp_try!(self.throw_specification(&qualifier.throw_types));
                }
                FunctionQualifierKind::Virt => {
                    crate::compat::cpp_try!(self.identifier(qualifier.virt.get()))
                }
                FunctionQualifierKind::TrailingReturn => {
                    crate::compat::cpp_try!(self.text(b"->"));
                    crate::compat::cpp_try!(
                        self.type_id(qualifier.trailing.get().expect("trailing"))
                    );
                }
                FunctionQualifierKind::Requires => {
                    crate::compat::cpp_try!(self.text(b"requires "));
                    crate::compat::cpp_try!(
                        self.expression(
                            qualifier.noexcept_operand.get().expect("noexcept_operand")
                        )
                    );
                }
                _ => {}
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn initializer(
        &mut self,
        initializer: RefNode<'ast, Initializer>,
    ) -> Result<(), StringError> {
        {
            let initializer = initializer.get();
            match initializer.kind {
                InitializerKind::Assign | InitializerKind::Braced => {
                    crate::compat::cpp_try!(
                        self.expression(initializer.expression.get().expect("expression"))
                    )
                }
                InitializerKind::Parenthesized => {
                    crate::compat::cpp_try!(self.text(b"("));
                    crate::compat::cpp_try!(self.expression_list(initializer.arguments.iter()));
                    crate::compat::cpp_try!(self.text(b")"));
                }
                InitializerKind::Default => crate::compat::cpp_try!(self.text(b"default")),
                InitializerKind::Delete => crate::compat::cpp_try!(self.text(b"delete")),
                _ => {}
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub fn expression_list(
        &mut self,
        list: SliceIter<'ast, OptChild<Expr>>,
    ) -> Result<(), StringError> {
        for (i, element) in list.enumerate() {
            if i != 0 {
                crate::compat::cpp_try!(self.text(b","));
            }
            crate::compat::cpp_try!(self.expression(element.get().expect("expression")));
        }
        Ok(())
    }

    #[inline(never)]
    pub fn lambda_introducer(&mut self, lambda: Node<'ast, LambdaExpr>) -> Result<(), StringError> {
        {
            let lambda = lambda.get();
            crate::compat::cpp_try!(self.text(b"["));
            if lambda.has_default() {
                crate::compat::cpp_try!(
                    self.text(TokenKindSpelling(lambda.capture_default).to_bytes())
                );
            }
            for (i, capture) in lambda.captures.iter().enumerate() {
                if i != 0 || lambda.has_default() {
                    crate::compat::cpp_try!(self.text(b","));
                }
                if capture.by_reference {
                    crate::compat::cpp_try!(self.text(b"&"));
                }
                if capture.kind == TokenKind::OP_STAR {
                    crate::compat::cpp_try!(self.text(b"*this"));
                } else if capture.kind == TokenKind::KW_THIS {
                    crate::compat::cpp_try!(self.text(b"this"));
                } else {
                    crate::compat::cpp_try!(self.identifier(capture.name.get()));
                }
                if let Some(initializer) = capture.initializer.get() {
                    crate::compat::cpp_try!(self.initializer(initializer));
                }
                if capture.pack {
                    crate::compat::cpp_try!(self.text(b"..."));
                }
            }
            crate::compat::cpp_try!(self.text(b"]"));
        }
        Ok(())
    }
}

pub fn ChainOperand<'a>(expr: Node<'a, Expr>) -> Option<Node<'a, Expr>> {
    match expr.kind {
        ExprKind::Binary | ExprKind::Assign => expr.cast::<BinaryExpr>().get().left.get(),
        ExprKind::Call => expr.cast::<CallExpr>().get().callee.node(),
        ExprKind::Subscript => expr.cast::<SubscriptExpr>().get().base.get(),
        ExprKind::Member => expr.cast::<MemberExpr>().get().base.node(),
        ExprKind::Postfix => expr.cast::<UnaryExpr>().get().operand.get(),
        _ => None,
    }
}

impl<'out, 'ast> SyntaxRenderer<'out, 'ast> {
    #[inline(never)]
    pub fn expression(&mut self, expr: Node<'ast, Expr>) -> Result<(), StringError> {
        {
            let base = self.spine_.len();
            let mut first = expr;
            let mut left = ChainOperand(expr);
            while let Some(operand) = left {
                crate::compat::cpp_try!(vector::push(&mut self.spine_, first));
                first = operand;
                left = ChainOperand(operand);
            }
            crate::compat::cpp_try!(self.operand(first));
            while self.spine_.len() > base {
                let node = self.spine_.pop().expect("nonempty spine");
                crate::compat::cpp_try!(self.chain_rest(node));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn chain_rest(&mut self, expr: Node<'ast, Expr>) -> Result<(), StringError> {
        {
            match expr.kind {
                ExprKind::Binary | ExprKind::Assign => {
                    let binary = expr.cast::<BinaryExpr>().get();
                    crate::compat::cpp_try!(self.text(
                        TokenKindSpelling_alternative(binary.op, binary.alternative).to_bytes(),
                    ));
                    crate::compat::cpp_try!(self.expression(binary.right.get().expect("right")));
                }
                ExprKind::Call => {
                    crate::compat::cpp_try!(self.text(b"("));
                    crate::compat::cpp_try!(
                        self.expression_list(expr.cast::<CallExpr>().get().arguments.iter())
                    );
                    crate::compat::cpp_try!(self.text(b")"));
                }
                ExprKind::Subscript => {
                    crate::compat::cpp_try!(self.text(b"["));
                    crate::compat::cpp_try!(
                        self.expression(
                            expr.cast::<SubscriptExpr>()
                                .get()
                                .index
                                .get()
                                .expect("index")
                        )
                    );
                    crate::compat::cpp_try!(self.text(b"]"));
                }
                ExprKind::Member => {
                    let member = expr.cast::<MemberExpr>().get();
                    crate::compat::cpp_try!(self.text(TokenKindSpelling(member.op).to_bytes()));
                    crate::compat::cpp_try!(self.name(member.member.get().expect("member"), true));
                }
                ExprKind::Postfix => {
                    let postfix = expr.cast::<UnaryExpr>().get();
                    crate::compat::cpp_try!(self.text(
                        TokenKindSpelling_alternative(postfix.op, postfix.alternative).to_bytes(),
                    ));
                }
                _ => {}
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn call_like(&mut self, expr: Node<'ast, Expr>) -> Result<(), StringError> {
        {
            let cast = expr.cast::<FunctionalCastExpr>().get();
            crate::compat::cpp_try!(self.specifiers(cast.r#type.view()));
            if let Some(braced) = cast.braced.get() {
                crate::compat::cpp_try!(self.expression(braced.upcast()));
                return Ok(());
            }
            crate::compat::cpp_try!(self.text(b"("));
            crate::compat::cpp_try!(self.expression_list(cast.arguments.iter()));
            crate::compat::cpp_try!(self.text(b")"));
        }
        Ok(())
    }

    fn selection(&mut self, expr: Node<'ast, SelectionExpr>) -> Result<(), StringError> {
        {
            let choose = expr.selection == SelectionKind::Choose;
            crate::compat::cpp_try!(self.text(if choose {
                b"__builtin_choose_expr("
            } else {
                b"_Generic("
            }));
            crate::compat::cpp_try!(self.expression(expr.get().control.get().expect("control")));
            if choose {
                let choice = expr.cast::<ChooseExpr>().get();
                crate::compat::cpp_try!(self.text(b","));
                crate::compat::cpp_try!(
                    self.expression(choice.then_expr.get().expect("then_expr"))
                );
                crate::compat::cpp_try!(self.text(b","));
                crate::compat::cpp_try!(
                    self.expression(choice.else_expr.get().expect("else_expr"))
                );
            } else {
                let generic = expr.cast::<GenericExpr>().get();
                for association in generic.associations.iter() {
                    crate::compat::cpp_try!(self.text(b","));
                    if let Some(ty) = association.r#type.get() {
                        crate::compat::cpp_try!(self.type_id(ty));
                    } else {
                        crate::compat::cpp_try!(self.text(b"default"));
                    }
                    crate::compat::cpp_try!(self.text(b":"));
                    crate::compat::cpp_try!(
                        self.expression(association.expression.get().expect("expression"))
                    );
                }
            }
            self.text(b")")
        }
    }

    #[inline(never)]
    pub(super) fn operand(&mut self, expr: Node<'ast, Expr>) -> Result<(), StringError> {
        {
            match expr.kind {
                ExprKind::Concept | ExprKind::Id => {
                    crate::compat::cpp_try!(
                        self.name(expr.cast::<IdExpr>().get().name.get().expect("name"), true)
                    )
                }
                ExprKind::Literal => {
                    crate::compat::cpp_try!(
                        self.text_spelling(&expr.cast::<LiteralExpr>().get().spelling)
                    )
                }
                ExprKind::KeywordLiteral => {
                    crate::compat::cpp_try!(self.text(
                        TokenKindSpelling(expr.cast::<KeywordLiteralExpr>().keyword).to_bytes(),
                    ))
                }
                ExprKind::LabelAddress => {
                    crate::compat::cpp_try!(self.text(b"&&"));
                    crate::compat::cpp_try!(
                        self.identifier(expr.cast::<LabelAddressExpr>().get().label.get())
                    );
                }
                ExprKind::Requires => {
                    let required = expr.cast::<RequiresExpr>().get();
                    crate::compat::cpp_try!(self.text(b"requires"));
                    if let Some(parameters) = required.parameters.get() {
                        crate::compat::cpp_try!(self.parameters(parameters));
                    }
                    crate::compat::cpp_try!(self.text(b"{"));
                    for requirement in required.requirements.iter() {
                        if let Some(ty) = requirement.r#type.get() {
                            let name = ty.get().specifiers.as_slice()[0].name().expect("name");
                            if !name.typename_keyword.get() {
                                crate::compat::cpp_try!(self.text(b"typename "));
                            }
                            crate::compat::cpp_try!(self.type_id(ty));
                        } else {
                            if requirement.kind == RequirementKind::Nested {
                                crate::compat::cpp_try!(self.text(b"requires "));
                            }
                            if requirement.kind == RequirementKind::Compound {
                                crate::compat::cpp_try!(self.text(b"{"));
                            }
                            crate::compat::cpp_try!(
                                self.expression(requirement.expression.get().expect("expression"))
                            );
                            if requirement.kind == RequirementKind::Compound {
                                crate::compat::cpp_try!(self.text(b"}"));
                            }
                            if requirement.is_noexcept {
                                crate::compat::cpp_try!(self.text(b"noexcept"));
                            }
                            if let Some(return_constraint) = requirement.return_constraint.get() {
                                crate::compat::cpp_try!(self.text(b"->"));
                                crate::compat::cpp_try!(self.name(return_constraint, true));
                            }
                        }
                        crate::compat::cpp_try!(self.text(b";"));
                    }
                    crate::compat::cpp_try!(self.text(b"}"));
                }
                ExprKind::Selection => crate::compat::cpp_try!(self.selection(expr.cast())),
                ExprKind::Paren => {
                    crate::compat::cpp_try!(self.text(b"("));
                    crate::compat::cpp_try!(
                        self.expression(expr.cast::<ParenExpr>().get().inner.get())
                    );
                    crate::compat::cpp_try!(self.text(b")"));
                }
                ExprKind::Conditional => {
                    let conditional = expr.cast::<ConditionalExpr>().get();
                    crate::compat::cpp_try!(
                        self.expression(conditional.condition.get().expect("condition"))
                    );
                    crate::compat::cpp_try!(self.text(b"?"));
                    if let Some(then_expr) = conditional.then_expr.get() {
                        crate::compat::cpp_try!(self.expression(then_expr));
                    }
                    crate::compat::cpp_try!(self.text(b":"));
                    crate::compat::cpp_try!(
                        self.expression(conditional.else_expr.get().expect("else_expr"))
                    );
                }
                ExprKind::Unary => {
                    let unary = expr.cast::<UnaryExpr>().get();
                    crate::compat::cpp_try!(self.text(
                        TokenKindSpelling_alternative(unary.op, unary.alternative).to_bytes(),
                    ));
                    crate::compat::cpp_try!(self.expression(unary.operand.get().expect("operand")));
                }
                ExprKind::FunctionalCast => crate::compat::cpp_try!(self.call_like(expr)),
                ExprKind::Cast => {
                    let cast = expr.cast::<CastExpr>().get();
                    if cast.cast == TokenKind::OP_LPAREN {
                        crate::compat::cpp_try!(self.text(b"("));
                        crate::compat::cpp_try!(self.type_id(cast.r#type.get().expect("type")));
                        crate::compat::cpp_try!(self.text(b")"));
                        crate::compat::cpp_try!(
                            self.expression(cast.operand.get().expect("operand"))
                        );
                    } else {
                        crate::compat::cpp_try!(self.text(TokenKindSpelling(cast.cast).to_bytes()));
                        crate::compat::cpp_try!(self.text(b"<"));
                        crate::compat::cpp_try!(self.type_id(cast.r#type.get().expect("type")));
                        crate::compat::cpp_try!(self.text(b">("));
                        crate::compat::cpp_try!(
                            self.expression(cast.operand.get().expect("operand"))
                        );
                        crate::compat::cpp_try!(self.text(b")"));
                    }
                }
                ExprKind::Sizeof => {
                    let size = expr.cast::<SizeofExpr>().get();
                    crate::compat::cpp_try!(self.text(b"sizeof"));
                    if !size.r#type.is_null() || size.parenthesized {
                        crate::compat::cpp_try!(self.text(b"("));
                    }
                    if let Some(ty) = size.r#type.get() {
                        crate::compat::cpp_try!(self.type_id(ty));
                    } else {
                        crate::compat::cpp_try!(
                            self.expression(size.operand.get().expect("operand"))
                        );
                    }
                    if !size.r#type.is_null() || size.parenthesized {
                        crate::compat::cpp_try!(self.text(b")"));
                    }
                }
                ExprKind::SizeofPack => {
                    crate::compat::cpp_try!(self.text(b"sizeof...("));
                    crate::compat::cpp_try!(
                        self.identifier(expr.cast::<SizeofPackExpr>().get().pack.get())
                    );
                    crate::compat::cpp_try!(self.text(b")"));
                }
                ExprKind::TypeTrait => {
                    let tr = expr.cast::<TypeTraitExpr>().get();
                    crate::compat::cpp_try!(self.text(TokenKindSpelling(tr.keyword).to_bytes()));
                    crate::compat::cpp_try!(self.text(b"("));
                    if let Some(ty) = tr.r#type.get() {
                        crate::compat::cpp_try!(self.type_id(ty));
                    } else {
                        crate::compat::cpp_try!(
                            self.expression(tr.operand.get().expect("operand"))
                        );
                    }
                    crate::compat::cpp_try!(self.text(b")"));
                }
                ExprKind::New => {
                    let allocation = expr.cast::<NewExpr>().get();
                    if allocation.global {
                        crate::compat::cpp_try!(self.text(b"::"));
                    }
                    crate::compat::cpp_try!(self.text(b"new"));
                    if allocation.has_placement {
                        crate::compat::cpp_try!(self.text(b"("));
                        crate::compat::cpp_try!(self.expression_list(allocation.placement.iter()));
                        crate::compat::cpp_try!(self.text(b")"));
                    }
                    if allocation.parenthesized_type {
                        crate::compat::cpp_try!(self.text(b"("));
                    }
                    crate::compat::cpp_try!(self.type_id(allocation.r#type.get().expect("type")));
                    if allocation.parenthesized_type {
                        crate::compat::cpp_try!(self.text(b")"));
                    }
                    if let Some(initializer) = allocation.initializer.get() {
                        crate::compat::cpp_try!(self.initializer(initializer));
                    }
                }
                ExprKind::Delete => {
                    let deallocation = expr.cast::<DeleteExpr>().get();
                    if deallocation.global {
                        crate::compat::cpp_try!(self.text(b"::"));
                    }
                    crate::compat::cpp_try!(self.text(if deallocation.array {
                        b"delete[]"
                    } else {
                        b"delete"
                    }));
                    crate::compat::cpp_try!(
                        self.expression(deallocation.operand.get().expect("operand"))
                    );
                }
                ExprKind::Lambda => {
                    crate::compat::cpp_try!(self.lambda(expr.cast::<LambdaExpr>()))
                }
                ExprKind::Statement => {
                    crate::compat::cpp_try!(self.text(b"("));
                    crate::compat::cpp_try!(
                        self.statement(
                            expr.cast::<StatementExpr>()
                                .get()
                                .body
                                .get()
                                .expect("body")
                                .upcast()
                        )
                    );
                    crate::compat::cpp_try!(self.text(b")"));
                }
                ExprKind::BuiltinTrait => {
                    let tr = expr.cast::<BuiltinTraitExpr>().get();
                    crate::compat::cpp_try!(self.text(GnuTraitName(tr.r#trait).to_bytes()));
                    crate::compat::cpp_try!(self.text(b"("));
                    for (i, ty) in tr.types.iter().enumerate() {
                        if i != 0 {
                            crate::compat::cpp_try!(self.text(b", "));
                        }
                        crate::compat::cpp_try!(self.type_id(ty.get().expect("type")));
                    }
                    if let Some(operand) = tr.operand.get() {
                        crate::compat::cpp_try!(self.expression(operand));
                    }
                    crate::compat::cpp_try!(self.text(b")"));
                }
                ExprKind::BracedInit => {
                    let list = expr.cast::<BracedInitList>().get();
                    crate::compat::cpp_try!(self.text(b"{"));
                    let designators = list.items.designators_slice();
                    let mut designations = list.c_designators.iter().peekable();
                    for (i, element) in list.elements.iter().enumerate() {
                        if i != 0 {
                            crate::compat::cpp_try!(self.text(b","));
                        }
                        if let Some(designator) = designators.and_then(|ds| ds[i].get()) {
                            crate::compat::cpp_try!(self.text(b"."));
                            crate::compat::cpp_try!(self.identifier(Some(designator)));
                            crate::compat::cpp_try!(self.text(b"="));
                        }
                        if let Some(designation) = designations.next_if(|d| d.element == i as u32) {
                            for step in designation.path.iter() {
                                if let Some(index) = step.target.index() {
                                    crate::compat::cpp_try!(self.text(b"["));
                                    crate::compat::cpp_try!(self.expression(index));
                                    if let Some(range_end) = step.target.range_end() {
                                        crate::compat::cpp_try!(self.text(b" ... "));
                                        crate::compat::cpp_try!(self.expression(range_end));
                                    }
                                    crate::compat::cpp_try!(self.text(b"]"));
                                } else {
                                    crate::compat::cpp_try!(self.text(b"."));
                                    crate::compat::cpp_try!(self.identifier(step.target.member()));
                                }
                            }
                            crate::compat::cpp_try!(self.text(b"="));
                        }
                        crate::compat::cpp_try!(self.expression(element.get().expect("element")));
                    }
                    if list.trailing_comma.get() {
                        crate::compat::cpp_try!(self.text(b","));
                    }
                    crate::compat::cpp_try!(self.text(b"}"));
                }
                ExprKind::PackExpansion => {
                    crate::compat::cpp_try!(
                        self.expression(
                            expr.cast::<PackExpansionExpr>()
                                .get()
                                .pattern
                                .get()
                                .expect("pattern")
                        )
                    );
                    crate::compat::cpp_try!(self.text(b"..."));
                }
                ExprKind::Fold => {
                    let fold = expr.cast::<FoldExpr>().get();
                    crate::compat::cpp_try!(self.text(b"("));
                    if !fold.right {
                        crate::compat::cpp_try!(self.text(b"..."));
                        crate::compat::cpp_try!(self.text(TokenKindSpelling(fold.op).to_bytes()));
                    }
                    crate::compat::cpp_try!(self.expression(fold.pattern.get().expect("pattern")));
                    if fold.right {
                        crate::compat::cpp_try!(self.text(TokenKindSpelling(fold.op).to_bytes()));
                        crate::compat::cpp_try!(self.text(b"..."));
                    }
                    if let Some(init) = fold.init.get() {
                        crate::compat::cpp_try!(self.text(TokenKindSpelling(fold.op).to_bytes()));
                        crate::compat::cpp_try!(self.expression(init));
                    }
                    crate::compat::cpp_try!(self.text(b")"));
                }
                ExprKind::Coroutine => {
                    let operation = expr.cast::<CoroutineExpr>().get();
                    crate::compat::cpp_try!(
                        self.text(TokenKindSpelling(operation.operation).to_bytes())
                    );
                    if let Some(operand) = operation.operand.get() {
                        crate::compat::cpp_try!(self.text(b" "));
                        crate::compat::cpp_try!(self.expression(operand));
                    }
                }
                ExprKind::Throw => {
                    crate::compat::cpp_try!(self.text(b"throw"));
                    if let Some(operand) = expr.cast::<ThrowExpr>().get().operand.get() {
                        crate::compat::cpp_try!(self.expression(operand));
                    }
                }
                ExprKind::Binary
                | ExprKind::Assign
                | ExprKind::Call
                | ExprKind::Subscript
                | ExprKind::Member
                | ExprKind::Postfix => {}
                _ => {}
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn lambda(&mut self, lambda: Node<'ast, LambdaExpr>) -> Result<(), StringError> {
        {
            crate::compat::cpp_try!(self.lambda_introducer(lambda));
            let lambda = lambda.get();
            if lambda.explicit_template_parameter_count != 0 {
                let template_parameters = lambda
                    .template_parameters
                    .get()
                    .expect("template_parameters")
                    .get();
                crate::compat::cpp_try!(self.template_parameters_prefix(
                    template_parameters,
                    lambda.explicit_template_parameter_count as usize,
                    true,
                ));
            }
            if let Some(constraints) = lambda.constraints.get()
                && let Some(head) = constraints.get().head.get()
            {
                crate::compat::cpp_try!(self.text(b" requires "));
                crate::compat::cpp_try!(self.expression(head));
            }
            if lambda.has_declarator() {
                crate::compat::cpp_try!(
                    self.parameters(lambda.parameters.get().expect("parameters"))
                );
                if lambda.is_mutable() {
                    crate::compat::cpp_try!(self.text(b"mutable"));
                }
                if lambda.is_constexpr() || lambda.is_consteval() {
                    if lambda.is_mutable() {
                        crate::compat::cpp_try!(self.text(b" "));
                    }
                    crate::compat::cpp_try!(self.text(if lambda.is_consteval() {
                        b"consteval"
                    } else {
                        b"constexpr"
                    }));
                    if lambda.has_noexcept() || lambda.has_throw() {
                        crate::compat::cpp_try!(self.text(b" "));
                    }
                }
                if lambda.has_noexcept() {
                    crate::compat::cpp_try!(self.text(b"noexcept"));
                    if let Some(noexcept_operand) = lambda.noexcept_operand.get() {
                        crate::compat::cpp_try!(self.text(b"("));
                        crate::compat::cpp_try!(self.expression(noexcept_operand));
                        crate::compat::cpp_try!(self.text(b")"));
                    }
                }
                if lambda.has_throw() {
                    crate::compat::cpp_try!(self.throw_specification(&lambda.throw_types));
                }
                if let Some(trailing) = lambda.trailing.get() {
                    crate::compat::cpp_try!(self.text(b"->"));
                    crate::compat::cpp_try!(self.type_id(trailing));
                }
            }
            if let Some(constraints) = lambda.constraints.get()
                && let Some(trailing) = constraints.get().trailing.get()
            {
                crate::compat::cpp_try!(self.text(b" requires "));
                crate::compat::cpp_try!(self.expression(trailing));
            }
            crate::compat::cpp_try!(self.statement(lambda.body.get().expect("body").upcast()));
        }
        Ok(())
    }

    #[inline(never)]
    pub fn statement(&mut self, stmt: Node<'ast, Stmt>) -> Result<(), StringError> {
        {
            match stmt.kind {
                StmtKind::Ambiguous => {
                    let reading = AmbiguousStmt::reading_at(stmt.cast(), 0);
                    crate::compat::cpp_try!(self.statement(reading))
                }
                StmtKind::Compound => {
                    crate::compat::cpp_try!(self.text(b"{"));
                    for item in compound_statements(stmt.cast::<CompoundStmt>()) {
                        crate::compat::cpp_try!(self.statement(item));
                    }
                    crate::compat::cpp_try!(self.text(b"}"));
                }
                StmtKind::Expression => {
                    if let Some(expression) = stmt.cast::<ExpressionStmt>().get().expression.get() {
                        crate::compat::cpp_try!(self.expression(expression));
                    }
                    crate::compat::cpp_try!(self.text(b";"));
                }
                StmtKind::Declaration => {
                    crate::compat::cpp_try!(
                        self.declaration(
                            stmt.cast::<DeclarationStmt>()
                                .get()
                                .declaration
                                .get()
                                .expect("declaration")
                        )
                    )
                }
                StmtKind::If => {
                    let branch = stmt.cast::<IfStmt>().get();
                    crate::compat::cpp_try!(self.text(b"if("));
                    crate::compat::cpp_try!(self.condition(&branch.condition));
                    crate::compat::cpp_try!(self.text(b")"));
                    crate::compat::cpp_try!(
                        self.statement(branch.then_branch.get().expect("then_branch"))
                    );
                    if let Some(else_branch) = branch.else_branch.get() {
                        crate::compat::cpp_try!(self.text(b"else"));
                        crate::compat::cpp_try!(self.statement(else_branch));
                    }
                }
                StmtKind::Switch | StmtKind::While => {
                    let lp = stmt.cast::<ConditionalLoopStmt>().get();
                    crate::compat::cpp_try!(self.text(if stmt.kind == StmtKind::Switch {
                        b"switch("
                    } else {
                        b"while("
                    },));
                    crate::compat::cpp_try!(self.condition(&lp.condition));
                    crate::compat::cpp_try!(self.text(b")"));
                    crate::compat::cpp_try!(self.statement(lp.body.get().expect("body")));
                }
                StmtKind::Do => {
                    let lp = stmt.cast::<DoStmt>().get();
                    crate::compat::cpp_try!(self.text(b"do"));
                    crate::compat::cpp_try!(self.statement(lp.body.get().expect("body")));
                    crate::compat::cpp_try!(self.text(b"while("));
                    crate::compat::cpp_try!(
                        self.expression(lp.condition.get().expect("condition"))
                    );
                    crate::compat::cpp_try!(self.text(b");"));
                }
                StmtKind::For => {
                    let lp = stmt.cast::<ForStmt>().get();
                    crate::compat::cpp_try!(self.text(b"for("));
                    if let Some(init_declaration) = lp.init_declaration.get() {
                        crate::compat::cpp_try!(self.declaration(init_declaration));
                    } else {
                        if let Some(init_expression) = lp.init_expression.get() {
                            crate::compat::cpp_try!(self.expression(init_expression));
                        }
                        crate::compat::cpp_try!(self.text(b";"));
                    }
                    if let Some(condition) = lp.condition.get() {
                        crate::compat::cpp_try!(self.condition(condition.get()));
                    }
                    crate::compat::cpp_try!(self.text(b";"));
                    if let Some(iteration) = lp.iteration.get() {
                        crate::compat::cpp_try!(self.expression(iteration));
                    }
                    crate::compat::cpp_try!(self.text(b")"));
                    crate::compat::cpp_try!(self.statement(lp.body.get().expect("body")));
                }
                StmtKind::RangeFor => {
                    let lp = stmt.cast::<RangeForStmt>().get();
                    crate::compat::cpp_try!(self.text(b"for("));
                    crate::compat::cpp_try!(self.specifiers(lp.specifiers.view()));
                    crate::compat::cpp_try!(
                        self.declarator(lp.declarator.get().expect("declarator"))
                    );
                    crate::compat::cpp_try!(self.text(b":"));
                    crate::compat::cpp_try!(self.expression(lp.range.get().expect("range")));
                    crate::compat::cpp_try!(self.text(b")"));
                    crate::compat::cpp_try!(self.statement(lp.body.get().expect("body")));
                }
                StmtKind::Case => {
                    let label = stmt.cast::<CaseStmt>().get();
                    crate::compat::cpp_try!(self.text(b"case"));
                    crate::compat::cpp_try!(self.expression(label.value.get().expect("value")));
                    if let Some(range_end) = label.range_end.get() {
                        self.text(b"...")?;
                        self.expression(range_end.get().expression.get().expect("expression"))?;
                    }
                    crate::compat::cpp_try!(self.text(b":"));
                    crate::compat::cpp_try!(self.statement(label.body.get().expect("body")));
                }
                StmtKind::Default | StmtKind::Labeled => {
                    let label = stmt.cast::<LabeledStmt>().get();
                    if stmt.kind == StmtKind::Default {
                        crate::compat::cpp_try!(self.text(b"default"));
                    } else {
                        crate::compat::cpp_try!(self.identifier(label.label.get()));
                    }
                    crate::compat::cpp_try!(self.text(b":"));
                    crate::compat::cpp_try!(self.statement(label.body.get().expect("body")));
                }
                StmtKind::Asm => crate::compat::cpp_try!(self.text(b"asm(...);")),
                StmtKind::Break => crate::compat::cpp_try!(self.text(b"break;")),
                StmtKind::Continue => crate::compat::cpp_try!(self.text(b"continue;")),
                StmtKind::Goto => {
                    let goto = stmt.cast::<GotoStmt>().get();
                    crate::compat::cpp_try!(self.text(b"goto"));
                    if let Some(target) = goto.target.get() {
                        crate::compat::cpp_try!(self.text(b"*"));
                        crate::compat::cpp_try!(self.expression(target));
                    } else {
                        crate::compat::cpp_try!(self.identifier(goto.label.get()));
                    }
                    crate::compat::cpp_try!(self.text(b";"));
                }
                StmtKind::Return | StmtKind::Throw => {
                    let jump = stmt.cast::<ValueStmt>().get();
                    crate::compat::cpp_try!(self.text(if stmt.kind == StmtKind::Return {
                        b"return"
                    } else {
                        b"throw"
                    },));
                    if let Some(value) = jump.value.get() {
                        crate::compat::cpp_try!(self.expression(value));
                    }
                    crate::compat::cpp_try!(self.text(b";"));
                }
                StmtKind::Try => {
                    let attempt = stmt.cast::<TryStmt>().get();
                    crate::compat::cpp_try!(self.text(b"try"));
                    crate::compat::cpp_try!(
                        self.statement(attempt.body.get().expect("body").upcast())
                    );
                    crate::compat::cpp_try!(self.handlers(&attempt.handlers));
                }
                _ => {}
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn handlers(
        &mut self,
        handlers: &'ast ListLink<Handler>,
    ) -> Result<(), StringError> {
        {
            for handler in handlers.iter() {
                crate::compat::cpp_try!(self.text(b"catch("));
                if handler.exception.ellipsis {
                    crate::compat::cpp_try!(self.text(b"..."));
                } else {
                    crate::compat::cpp_try!(self.specifiers(handler.exception.specifiers.view()));
                    if let Some(declarator) = handler.exception.declarator.get() {
                        crate::compat::cpp_try!(self.declarator(declarator));
                    }
                }
                crate::compat::cpp_try!(self.text(b")"));
                crate::compat::cpp_try!(self.statement(handler.body.get().expect("body").upcast()));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn condition(&mut self, condition: &'ast Condition) -> Result<(), StringError> {
        {
            if condition.declaration.is_null() {
                crate::compat::cpp_try!(
                    self.expression(condition.expression.get().expect("expression"))
                );
                return Ok(());
            }
            let declaration = condition.declaration.get().expect("declaration").get();
            crate::compat::cpp_try!(self.specifiers(declaration.specifiers.view()));
            crate::compat::cpp_try!(
                self.declarator(declaration.declarator.get().expect("declarator"))
            );
            let initializer = declaration.initializer.get().expect("initializer");
            if initializer.kind == InitializerKind::Assign {
                crate::compat::cpp_try!(self.text(b"="));
            }
            crate::compat::cpp_try!(self.initializer(initializer));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn init_declarators(
        &mut self,
        declarators: &'ast [InitDeclarator],
    ) -> Result<(), StringError> {
        {
            for (i, init) in declarators.iter().enumerate() {
                if i != 0 {
                    crate::compat::cpp_try!(self.text(b","));
                }
                crate::compat::cpp_try!(
                    self.declarator(init.declarator.get().expect("declarator"))
                );
                let Some(initializer) = init.initializer.get() else {
                    continue;
                };
                let kind = initializer.kind;
                if kind == InitializerKind::Assign
                    || kind == InitializerKind::Default
                    || kind == InitializerKind::Delete
                {
                    crate::compat::cpp_try!(self.text(b"="));
                }
                crate::compat::cpp_try!(self.initializer(initializer));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn function_body(&mut self, body: &'ast FunctionBody) -> Result<(), StringError> {
        {
            if !body.try_block.is_null() {
                crate::compat::cpp_try!(self.text(b"try"));
            }
            if let Some(ctor_initializer) = body.ctor_initializer.get() {
                crate::compat::cpp_try!(self.text(b":"));
                for (i, member) in ctor_initializer.get().initializers.iter().enumerate() {
                    if i != 0 {
                        crate::compat::cpp_try!(self.text(b","));
                    }
                    crate::compat::cpp_try!(self.name(member.name.get().expect("name"), true));
                    if member.braced {
                        crate::compat::cpp_try!(
                            self.expression(member.list.get().expect("list").upcast())
                        );
                    } else {
                        crate::compat::cpp_try!(self.text(b"("));
                        crate::compat::cpp_try!(self.expression_list(member.arguments.iter()));
                        crate::compat::cpp_try!(self.text(b")"));
                    }
                    if member.pack {
                        crate::compat::cpp_try!(self.text(b"..."));
                    }
                }
            }
            crate::compat::cpp_try!(self.statement(body.body.get().expect("body").upcast()));
            if let Some(try_block) = body.try_block.get() {
                crate::compat::cpp_try!(self.handlers(&try_block.get().handlers));
            }
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn template_parameters(
        &mut self,
        list: &'ast TemplateParameterList,
        lambda: bool,
    ) -> Result<(), StringError> {
        self.template_parameters_prefix(list, list.parameters.len() as usize, lambda)
    }

    #[inline(never)]
    pub(super) fn template_parameters_prefix(
        &mut self,
        list: &'ast TemplateParameterList,
        limit: usize,
        lambda: bool,
    ) -> Result<(), StringError> {
        {
            crate::compat::cpp_try!(self.text(if lambda { b"<" } else { b"template<" }));
            for (i, parameter) in list.parameters.iter().take(limit).enumerate() {
                let parameter = parameter.get().expect("parameter");
                if i != 0 {
                    crate::compat::cpp_try!(self.text(b","));
                }
                if parameter.kind == TemplateParameterKind::NonType {
                    let parameter = parameter.get();
                    crate::compat::cpp_try!(self.specifiers(parameter.specifiers.view()));
                    if parameter.pack {
                        crate::compat::cpp_try!(self.text(b"..."));
                    }
                    if let Some(declarator) = parameter.declarator.get() {
                        crate::compat::cpp_try!(self.declarator(declarator));
                    }
                    if let Some(default_value) = parameter.default_value.get() {
                        crate::compat::cpp_try!(self.text(b"="));
                        crate::compat::cpp_try!(self.expression(default_value));
                    }
                    continue;
                }
                if parameter.kind == TemplateParameterKind::Template {
                    crate::compat::cpp_try!(self.template_parameters(
                        parameter.get().parameters.get().expect("parameters").get(),
                        false
                    ));
                }
                if let Some(constraint) = TypeParameterConstraintNode(parameter) {
                    crate::compat::cpp_try!(self.name(constraint, false));
                } else {
                    crate::compat::cpp_try!(self.text(TokenKindSpelling(parameter.key).to_bytes()));
                }
                crate::compat::cpp_try!(self.text(b" "));
                if parameter.pack {
                    crate::compat::cpp_try!(self.text(b"..."));
                }
                crate::compat::cpp_try!(self.identifier(parameter.name.get()));
                if let Some(default_type) = parameter.get().default_type.get() {
                    crate::compat::cpp_try!(self.text(b"="));
                    crate::compat::cpp_try!(self.type_id(default_type));
                }
            }
            crate::compat::cpp_try!(self.text(b">"));
        }
        Ok(())
    }

    #[inline(never)]
    pub fn declaration(&mut self, decl: Node<'ast, Decl>) -> Result<(), StringError> {
        {
            match decl.kind {
                DeclKind::Empty => crate::compat::cpp_try!(self.text(b";")),
                DeclKind::Namespace => {
                    let ns = decl.cast::<NamespaceDecl>().get();
                    crate::compat::cpp_try!(self.text(if ns.is_inline {
                        b"inlinenamespace"
                    } else {
                        b"namespace"
                    }));
                    crate::compat::cpp_try!(self.identifier(ns.name.get()));
                    crate::compat::cpp_try!(self.text(b"{"));
                    for declaration in ns.declarations.iter() {
                        crate::compat::cpp_try!(
                            self.declaration(declaration.get().expect("declaration"))
                        );
                    }
                    crate::compat::cpp_try!(self.text(b"}"));
                }
                DeclKind::NamespaceAlias => {
                    let alias = decl.cast::<NamespaceAliasDecl>().get();
                    crate::compat::cpp_try!(self.text(b"namespace"));
                    crate::compat::cpp_try!(self.identifier(alias.name.get()));
                    crate::compat::cpp_try!(self.text(b"="));
                    crate::compat::cpp_try!(self.name(alias.target.get().expect("target"), true));
                    crate::compat::cpp_try!(self.text(b";"));
                }
                DeclKind::UsingDirective => {
                    crate::compat::cpp_try!(self.text(b"usingnamespace"));
                    crate::compat::cpp_try!(self.name(
                        decl.cast::<UsingDecl>().get().target.get().expect("target"),
                        true
                    ));
                    crate::compat::cpp_try!(self.text(b";"));
                }
                DeclKind::UsingDeclaration => {
                    let declaration = decl.cast::<UsingDecl>();
                    crate::compat::cpp_try!(self.text(b"using"));
                    let mut part = Some(declaration);
                    while let Some(current) = part {
                        if current != declaration {
                            crate::compat::cpp_try!(self.text(b","));
                        }
                        if current.using_enum || current.typename_keyword {
                            crate::compat::cpp_try!(self.text(if current.using_enum {
                                b"enum "
                            } else {
                                b"typename "
                            }));
                        }
                        crate::compat::cpp_try!(
                            self.name(current.get().target.get().expect("target"), true)
                        );
                        if current.pack {
                            crate::compat::cpp_try!(self.text(b"..."));
                        }
                        part = current.get().following.get();
                    }
                    crate::compat::cpp_try!(self.text(b";"));
                }
                DeclKind::Concept => {
                    let definition = decl.cast::<ConceptDecl>().get();
                    crate::compat::cpp_try!(self.text(b"concept "));
                    crate::compat::cpp_try!(self.identifier(definition.name.get()));
                    crate::compat::cpp_try!(self.text(b"="));
                    crate::compat::cpp_try!(
                        self.expression(definition.constraint.get().expect("constraint"))
                    );
                    crate::compat::cpp_try!(self.text(b";"));
                }
                DeclKind::Alias => {
                    let alias = decl.cast::<AliasDecl>().get();
                    crate::compat::cpp_try!(self.text(b"using"));
                    crate::compat::cpp_try!(self.identifier(alias.name.get()));
                    crate::compat::cpp_try!(self.text(b"="));
                    crate::compat::cpp_try!(self.type_id(alias.r#type.get().expect("type")));
                    crate::compat::cpp_try!(self.text(b";"));
                }
                DeclKind::ExplicitInstantiation => {
                    let instantiation = decl.cast::<ExplicitInstantiationDecl>().get();
                    crate::compat::cpp_try!(self.text(if instantiation.is_extern {
                        b"extern"
                    } else {
                        b""
                    }));
                    crate::compat::cpp_try!(self.text(b"template "));
                    crate::compat::cpp_try!(
                        self.declaration(instantiation.declaration.get().expect("declaration"))
                    );
                }
                DeclKind::ConstrainedTemplate | DeclKind::Template => {
                    let templated = decl.cast::<TemplateDecl>();
                    crate::compat::cpp_try!(self.template_parameters(
                        templated.get().parameters.get().expect("parameters").get(),
                        false
                    ));
                    if let Some(constraint) = TemplateConstraintNode(templated) {
                        crate::compat::cpp_try!(self.text(b"requires "));
                        crate::compat::cpp_try!(self.expression(constraint));
                        crate::compat::cpp_try!(self.text(b" "));
                    }
                    crate::compat::cpp_try!(
                        self.declaration(templated.get().declaration.get().expect("declaration"))
                    );
                }
                DeclKind::Class => {
                    crate::compat::cpp_try!(
                        self.specifier(&decl.cast::<ClassDecl>().get().specifier)
                    );
                    crate::compat::cpp_try!(self.text(b";"));
                }
                DeclKind::Enum => {
                    crate::compat::cpp_try!(
                        self.enum_specifier(
                            decl.cast::<EnumDecl>()
                                .get()
                                .enum_specifier
                                .get()
                                .expect("enum_specifier")
                        )
                    );
                    crate::compat::cpp_try!(self.text(b";"));
                }
                DeclKind::StaticAssert => {
                    let assertion = decl.cast::<StaticAssertDecl>().get();
                    crate::compat::cpp_try!(self.text(b"static_assert("));
                    crate::compat::cpp_try!(
                        self.expression(assertion.condition.get().expect("condition"))
                    );
                    if assertion.has_message {
                        crate::compat::cpp_try!(self.text(b","));
                        crate::compat::cpp_try!(self.text_spelling(&assertion.message));
                    }
                    crate::compat::cpp_try!(self.text(b");"));
                }
                DeclKind::SpecialMember => {
                    let member = decl.cast::<SpecialMemberDecl>().get();
                    crate::compat::cpp_try!(self.specifiers(member.specifiers.view()));
                    crate::compat::cpp_try!(
                        self.declarator(member.declarator.get().expect("declarator"))
                    );
                    if member.definition {
                        crate::compat::cpp_try!(self.function_body(&member.body));
                    } else {
                        if let Some(initializer) = member.initializer.get() {
                            crate::compat::cpp_try!(self.text(b"="));
                            crate::compat::cpp_try!(self.initializer(initializer));
                        }
                        crate::compat::cpp_try!(self.text(b";"));
                    }
                }
                DeclKind::Function => {
                    let function = decl.cast::<FunctionDecl>().get();
                    crate::compat::cpp_try!(self.specifiers(function.specifiers.view()));
                    crate::compat::cpp_try!(
                        self.declarator(function.declarator.get().expect("declarator"))
                    );
                    crate::compat::cpp_try!(self.function_body(&function.body));
                }
                DeclKind::DeductionGuide => {
                    let guide = decl.cast::<DeductionGuideDecl>().get();
                    if guide.is_explicit {
                        crate::compat::cpp_try!(self.text(b"explicit "));
                    }
                    crate::compat::cpp_try!(self.identifier(guide.name.get()));
                    crate::compat::cpp_try!(self.parameters(RefNode::from_ref(
                        guide.parameters.get().expect("parameters").get()
                    )));
                    crate::compat::cpp_try!(self.text(b"->"));
                    crate::compat::cpp_try!(
                        self.type_id(RefNode::from_ref(guide.result.get().expect("result").get()))
                    );
                    crate::compat::cpp_try!(self.text(b";"));
                }
                DeclKind::Simple => {
                    let simple = decl.cast::<SimpleDecl>().get();
                    crate::compat::cpp_try!(self.specifiers(simple.specifiers.view()));
                    crate::compat::cpp_try!(self.init_declarators(simple.declarators.as_slice()));
                    crate::compat::cpp_try!(self.text(b";"));
                }
                DeclKind::Asm => {
                    crate::compat::cpp_try!(self.text(b"asm("));
                    crate::compat::cpp_try!(self.text_spelling(&decl.cast::<AsmDecl>().get().text));
                    crate::compat::cpp_try!(self.text(b");"));
                }
                DeclKind::Linkage => {
                    let linkage = decl.cast::<LinkageDecl>().get();
                    crate::compat::cpp_try!(self.text(b"extern\""));
                    crate::compat::cpp_try!(self.text_spelling(&linkage.language));
                    crate::compat::cpp_try!(self.text(b"\"{"));
                    for declaration in linkage.declarations.iter() {
                        crate::compat::cpp_try!(
                            self.declaration(declaration.get().expect("declaration"))
                        );
                    }
                    crate::compat::cpp_try!(self.text(b"}"));
                }
                DeclKind::BitField => {
                    let field = decl.cast::<SimpleDecl>().cast::<BitFieldDecl>();
                    crate::compat::cpp_try!(self.specifiers(field.get().base_.specifiers.view()));
                    let mut next = 0;
                    for (i, member) in field.get().base_.declarators.iter().enumerate() {
                        let width = BitFieldDecl::take_width_node(field, i as u32, &mut next);
                        if i != 0 {
                            crate::compat::cpp_try!(self.text(b","));
                        }
                        let Some(width) = width else {
                            crate::compat::cpp_try!(
                                self.init_declarators(std::slice::from_ref(member))
                            );
                            continue;
                        };
                        if let Some(declarator) = member.declarator.get() {
                            crate::compat::cpp_try!(self.declarator(declarator));
                        }
                        crate::compat::cpp_try!(self.text(b":"));
                        crate::compat::cpp_try!(self.expression(width));
                        if let Some(initializer) = member.initializer.get() {
                            crate::compat::cpp_try!(self.initializer(initializer));
                        }
                    }
                    crate::compat::cpp_try!(self.text(b";"));
                }
                DeclKind::Access => {
                    crate::compat::cpp_try!(
                        self.text(TokenKindSpelling(decl.cast::<AccessDecl>().access).to_bytes(),)
                    );
                    crate::compat::cpp_try!(self.text(b":"));
                }
                _ => {}
            }
        }
        Ok(())
    }
}

pub fn RenderName(name: RefNode<'_, Name>) -> Result<ByteString, StringError> {
    let mut out = ByteString::new();
    crate::compat::cpp_try!(SyntaxRenderer::new(&mut out).name(name, false));
    Ok(out)
}

pub fn RenderNameParts(
    global: bool,
    typename_keyword: bool,
    typename_implied: bool,
    components: &[NameComponent],
) -> Result<ByteString, StringError> {
    let mut out = ByteString::new();
    crate::compat::cpp_try!(SyntaxRenderer::new(&mut out).name_parts(
        global,
        typename_keyword,
        typename_implied,
        components,
    ));
    Ok(out)
}

pub fn RenderTypeId(ty: RefNode<'_, TypeId>) -> Result<ByteString, StringError> {
    let mut out = ByteString::new();
    crate::compat::cpp_try!(SyntaxRenderer::new(&mut out).type_id(ty));
    Ok(out)
}

pub fn RenderExpression(expr: Node<'_, Expr>) -> Result<ByteString, StringError> {
    let mut out = ByteString::new();
    crate::compat::cpp_try!(SyntaxRenderer::new(&mut out).expression(expr));
    Ok(out)
}
