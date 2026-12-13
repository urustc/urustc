//! Translation of dev/src/syntax/ast_printer.cpp.
#![forbid(unsafe_code)]
use super::ast_h::*;
use super::ast_names_h::SliceIter;
use super::ast_render_cpp::{
    ChainOperand, RenderExpression, RenderName, RenderNameParts, RenderTypeId,
};
use super::ast_render_h::SyntaxRenderer;
use super::ast_statements_h::compound_statements;
use super::gnu_builtins_cpp::GnuTraitName;
use super::identifier_table_h::Identifier;
use super::token_kind_cpp::{TokenKindName, TokenKindSpelling, TokenKindSpelling_alternative};
use super::token_kind_h::TokenKind;
use crate::compat::node::{Node, OptChild, SpellingLink};
use crate::compat::{
    byte_string::{ByteString, StringError},
    output_stream::OutputStream,
    vector,
};

fn IsCvKeyword(kind: TokenKind) -> bool {
    kind == TokenKind::KW_CONST || kind == TokenKind::KW_VOLATILE || kind == TokenKind::KW_RESTRICT
}
fn Spelling_identifier(identifier: Option<&Identifier>) -> Result<ByteString, StringError> {
    let Some(identifier) = identifier else {
        return Ok(ByteString::new());
    };
    ByteString::from_bytes(identifier.spelling_bytes())
}
fn Spelling_token(spelling: &SpellingLink) -> Result<ByteString, StringError> {
    ByteString::from_bytes(spelling.bytes())
}
fn TokenText_spelling(kind: TokenKind, spelling: &[u8]) -> Result<ByteString, StringError> {
    let mut text = crate::compat::cpp_try!(ByteString::from_bytes(TokenKindName(kind).to_bytes()));
    crate::compat::cpp_try!(text.append(b":"));
    crate::compat::cpp_try!(text.append(spelling));
    Ok(text)
}
fn TokenText(kind: TokenKind) -> Result<ByteString, StringError> {
    let spelling =
        crate::compat::cpp_try!(ByteString::from_bytes(TokenKindSpelling(kind).to_bytes(),));
    TokenText_spelling(kind, spelling.as_bytes())
}
fn HasDeclaratorId(mut declarator: Option<RefNode<'_, Declarator>>) -> bool {
    while let Some(current) = declarator {
        if !current.name.is_null() {
            return true;
        }
        declarator = current.get().nested.get();
    }
    false
}
fn TrailingDeclaratorPack(clause: RefNode<'_, ParameterClause>) -> bool {
    if !clause.ellipsis || !clause.ellipsis_without_comma || clause.parameters.empty() {
        return false;
    }
    let last = clause.get().parameters.as_slice()[clause.parameters.len() as usize - 1]
        .get()
        .expect("parameter");
    last.default_argument.is_null() && !HasDeclaratorId(last.get().declarator.get())
}
const kFlushThreshold: usize = 1 << 16;

// Reverse physical fields so Rust's forward field drop matches C++ reverse
// member destruction after the destructor's final flush (spine before output).
pub(super) struct AstDumper<'out, 'ast> {
    pub(super) spine_: Vec<Node<'ast, Expr>>,
    pub(super) depth_: u32,
    pub(super) out_: ByteString,
    pub(super) stream_: &'out mut dyn OutputStream,
}
impl<'out, 'ast> AstDumper<'out, 'ast> {
    pub(super) fn new(stream: &'out mut dyn OutputStream) -> Self {
        Self {
            stream_: stream,
            out_: ByteString::new(),
            depth_: 0,
            spine_: Vec::new(),
        }
    }
}
impl Drop for AstDumper<'_, '_> {
    fn drop(&mut self) {
        self.flush();
    }
}
impl<'out, 'ast> AstDumper<'out, 'ast> {
    fn open(&mut self, label: &[u8], text: &[u8]) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.line(label, text));
        self.depth_ = self.depth_.wrapping_add(1);
        Ok(())
    }
    fn close(&mut self) {
        self.depth_ = self.depth_.wrapping_sub(1);
    }
    pub(super) fn flush(&mut self) {
        self.stream_.write(self.out_.as_bytes());
        self.out_.erase_suffix(0);
    }
    fn line(&mut self, label: &[u8], text: &[u8]) -> Result<(), StringError> {
        // 2 * unsigned depth is computed at C++ unsigned width before size_t conversion.
        crate::compat::cpp_try!(
            self.out_
                .resize(self.out_.len() + self.depth_.wrapping_mul(2) as usize, b' ')
        );
        crate::compat::cpp_try!(self.out_.append(label));
        if !text.is_empty() {
            crate::compat::cpp_try!(self.out_.push_back(b' '));
            crate::compat::cpp_try!(self.out_.append(text));
        }
        crate::compat::cpp_try!(self.out_.push_back(b'\n'));
        if self.out_.len() >= kFlushThreshold {
            self.flush();
        }
        Ok(())
    }
    pub(super) fn unit(&mut self, unit: RefNode<'ast, TranslationUnit>) -> Result<(), StringError> {
        {
            crate::compat::cpp_try!(self.open(b"translation-unit", b""));
            crate::compat::cpp_try!(self.declarations(&unit.get().declarations));
            self.close();
        }
        Ok(())
    }
    fn declarations(&mut self, declarations: &'ast OptChildList<Decl>) -> Result<(), StringError> {
        for declaration in declarations.iter() {
            crate::compat::cpp_try!(self.declaration(declaration.get().expect("declaration")));
        }
        Ok(())
    }
    #[inline(never)]
    pub(super) fn declaration(&mut self, decl: Node<'ast, Decl>) -> Result<(), StringError> {
        {
            match decl.kind {
                DeclKind::Empty => {
                    crate::compat::cpp_try!(self.line(b"empty-declaration", b""))
                }
                DeclKind::Asm => {
                    crate::compat::cpp_try!(self.line(b"asm-definition", b""))
                }
                DeclKind::Namespace => {
                    let ns = decl.cast::<NamespaceDecl>().get();
                    {
                        let text = if ns.name.is_null() {
                            crate::compat::cpp_try!(ByteString::from_bytes(b"<unnamed>"))
                        } else {
                            crate::compat::cpp_try!(Spelling_identifier(ns.name.get()))
                        };
                        crate::compat::cpp_try!(
                            self.open(b"namespace-definition", text.as_bytes())
                        );
                    }
                    if ns.is_inline {
                        crate::compat::cpp_try!(self.line(b"inline", b""));
                    }
                    crate::compat::cpp_try!(self.declarations(&ns.declarations));
                    self.close();
                }
                DeclKind::NamespaceAlias => {
                    let alias = decl.cast::<NamespaceAliasDecl>().get();
                    crate::compat::cpp_try!(self.open(
                        b"namespace-alias-definition",
                        crate::compat::cpp_try!(Spelling_identifier(alias.name.get())).as_bytes()
                    ));
                    let target = RenderName(alias.target.get().expect("target"));
                    crate::compat::cpp_try!(
                        self.line(b"target", crate::compat::cpp_try!(target).as_bytes(),)
                    );
                    self.close();
                }
                DeclKind::UsingDirective | DeclKind::UsingDeclaration => {
                    let using_decl = decl.cast::<UsingDecl>();
                    crate::compat::cpp_try!(self.open(
                        if decl.kind == DeclKind::UsingDirective {
                            b"using-directive"
                        } else if using_decl.using_enum {
                            b"using-enum-declaration"
                        } else {
                            b"using-declaration"
                        },
                        b"",
                    ));
                    let mut part = Some(using_decl);
                    while let Some(using) = part {
                        let target = RenderName(using.target.get().expect("target"));
                        crate::compat::cpp_try!(
                            self.line(b"target", crate::compat::cpp_try!(target).as_bytes(),)
                        );
                        part = using.get().following.get();
                    }
                    self.close();
                }
                DeclKind::Concept => {
                    let definition = decl.cast::<ConceptDecl>().get();
                    crate::compat::cpp_try!(
                        self.open(
                            b"concept-definition",
                            crate::compat::cpp_try!(Spelling_identifier(definition.name.get()))
                                .as_bytes()
                        )
                    );
                    crate::compat::cpp_try!(
                        self.expression(definition.constraint.get().expect("constraint"))
                    );
                    self.close();
                }
                DeclKind::Alias => {
                    let alias = decl.cast::<AliasDecl>().get();
                    crate::compat::cpp_try!(self.open(
                        b"alias-declaration",
                        crate::compat::cpp_try!(Spelling_identifier(alias.name.get())).as_bytes()
                    ));
                    crate::compat::cpp_try!(self.type_id(alias.r#type.get()));
                    self.close();
                }
                DeclKind::ExplicitInstantiation => {
                    let instantiation = decl.cast::<ExplicitInstantiationDecl>().get();
                    crate::compat::cpp_try!(self.open(
                        if instantiation.is_extern {
                            b"explicit-instantiation-declaration"
                        } else {
                            b"explicit-instantiation-definition"
                        },
                        b"",
                    ));
                    crate::compat::cpp_try!(
                        self.declaration(instantiation.declaration.get().expect("declaration"))
                    );
                    self.close();
                }
                DeclKind::ConstrainedTemplate | DeclKind::Template => {
                    crate::compat::cpp_try!(self.template_declaration(decl.cast()))
                }
                DeclKind::Class => {
                    crate::compat::cpp_try!(
                        self.owned_specifier(&decl.cast::<ClassDecl>().get().specifier)
                    )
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
                    )
                }
                DeclKind::StaticAssert => {
                    let assertion = decl.cast::<StaticAssertDecl>().get();
                    crate::compat::cpp_try!(self.open(b"static-assert-declaration", b""));
                    crate::compat::cpp_try!(
                        self.expression(assertion.condition.get().expect("condition"))
                    );
                    if assertion.has_message {
                        let message = Spelling_token(&assertion.message);
                        crate::compat::cpp_try!(
                            self.line(b"message", crate::compat::cpp_try!(message).as_bytes(),)
                        );
                    }
                    self.close();
                }
                DeclKind::SpecialMember => {
                    crate::compat::cpp_try!(self.special_member(decl.cast()))
                }
                DeclKind::Function => {
                    let function = decl.cast::<FunctionDecl>().get();
                    crate::compat::cpp_try!(self.open(b"function-definition", b""));
                    crate::compat::cpp_try!(self.decl_specifier_seq(function.specifiers.view()));
                    crate::compat::cpp_try!(
                        self.declarator(function.declarator.get().expect("declarator"), false)
                    );
                    crate::compat::cpp_try!(self.function_body(&function.body));
                    self.close();
                }
                DeclKind::DeductionGuide => {
                    let guide = decl.cast::<DeductionGuideDecl>().get();
                    crate::compat::cpp_try!(self.open(b"deduction-guide", b""));
                    // C++'s spelling overload scans the identifier's NUL-terminated bytes.
                    let name = guide.name.get().expect("name").spelling_cstr();
                    crate::compat::cpp_try!(self.line(
                        b"name",
                        crate::compat::cpp_try!(ByteString::from_bytes(name.to_bytes())).as_bytes()
                    ));
                    if guide.is_explicit {
                        crate::compat::cpp_try!(self.line(b"explicit", b""));
                    }
                    crate::compat::cpp_try!(self.parameter_clause(
                        guide.parameters.get().map(|n| RefNode::from_ref(n.get()))
                    ));
                    crate::compat::cpp_try!(
                        self.type_id(guide.result.get().map(|n| RefNode::from_ref(n.get())))
                    );
                    self.close();
                }
                DeclKind::Simple => {
                    let simple = decl.cast::<SimpleDecl>().get();
                    crate::compat::cpp_try!(self.open(b"simple-declaration", b""));
                    crate::compat::cpp_try!(self.decl_specifier_seq(simple.specifiers.view()));
                    if !simple.declarators.empty() {
                        crate::compat::cpp_try!(self.open(b"init-declarator-list", b""));
                        for init in simple.declarators.iter() {
                            crate::compat::cpp_try!(self.open(b"init-declarator", b""));
                            crate::compat::cpp_try!(
                                self.declarator(init.declarator.get().expect("declarator"), false)
                            );
                            if !init.initializer.is_null() {
                                crate::compat::cpp_try!(self.initializer(init.initializer.get()));
                            }
                            self.close();
                        }
                        self.close();
                    }
                    self.close();
                }
                DeclKind::Linkage => {
                    let linkage = decl.cast::<LinkageDecl>().get();
                    let language = Spelling_token(&linkage.language);
                    crate::compat::cpp_try!(self.open(
                        b"linkage-specification",
                        crate::compat::cpp_try!(language).as_bytes(),
                    ));
                    crate::compat::cpp_try!(self.declarations(&linkage.declarations));
                    self.close();
                }
                DeclKind::BitField => {
                    let bit_field = decl.cast::<SimpleDecl>().cast::<BitFieldDecl>();
                    crate::compat::cpp_try!(self.open(b"bit-field-declaration", b""));
                    crate::compat::cpp_try!(
                        self.decl_specifier_seq(bit_field.get().base_.specifiers.view())
                    );
                    let mut next = 0;
                    for i in 0..bit_field.base_.declarators.len() {
                        let member = bit_field
                            .get()
                            .base_
                            .declarators
                            .get(i)
                            .expect("declarator index");
                        let width = BitFieldDecl::take_width_node(bit_field, i, &mut next);
                        let label: &[u8] = if width.is_none() {
                            b"init-declarator"
                        } else {
                            b"bit-field-declarator"
                        };
                        crate::compat::cpp_try!(self.open(label, b""));
                        if let Some(declarator) = member.declarator.get() {
                            crate::compat::cpp_try!(self.declarator(declarator, false));
                        }
                        if let Some(width) = width {
                            crate::compat::cpp_try!(self.expression(width));
                        }
                        if !member.initializer.is_null() {
                            crate::compat::cpp_try!(self.initializer(member.initializer.get()));
                        }
                        self.close();
                    }
                    self.close();
                }
                DeclKind::Access => crate::compat::cpp_try!(
                    self.line(
                        b"access-specifier",
                        crate::compat::cpp_try!(TokenText(decl.cast::<AccessDecl>().access,))
                            .as_bytes(),
                    )
                ),
                _ => {}
            }
        }
        Ok(())
    }
    fn template_declaration(&mut self, decl: Node<'ast, TemplateDecl>) -> Result<(), StringError> {
        {
            crate::compat::cpp_try!(self.open(b"template-declaration", b""));
            crate::compat::cpp_try!(
                self.template_parameter_clause(decl.get().parameters.get().map(RefNode::get))
            );
            if let Some(constraint) = TemplateConstraintNode(decl) {
                crate::compat::cpp_try!(self.open(b"requires-clause", b""));
                crate::compat::cpp_try!(self.expression(constraint));
                self.close();
            }
            crate::compat::cpp_try!(
                self.declaration(decl.get().declaration.get().expect("declaration"))
            );
            self.close();
        }
        Ok(())
    }
    fn special_member(&mut self, decl: Node<'ast, SpecialMemberDecl>) -> Result<(), StringError> {
        {
            let decl = decl.get();
            let name = RenderName(decl.name.get().expect("name"));
            crate::compat::cpp_try!(self.open(
                if decl.definition {
                    b"special-member-definition"
                } else {
                    b"special-member-declaration"
                },
                crate::compat::cpp_try!(name).as_bytes(),
            ));
            if !decl.specifiers.empty() {
                crate::compat::cpp_try!(self.open(b"member-specifiers", b""));
                for specifier in decl.specifiers.iter() {
                    if specifier.keyword == TokenKind::KW_EXPLICIT {
                        crate::compat::cpp_try!(self.open(b"specifier", b"explicit"));
                        if let Some(operand) = specifier.operand() {
                            crate::compat::cpp_try!(self.expression(operand));
                        }
                        self.close();
                    } else {
                        crate::compat::cpp_try!(self.line(
                            b"specifier",
                            crate::compat::cpp_try!(TokenText(specifier.keyword)).as_bytes(),
                        ));
                    }
                }
                self.close();
            }
            crate::compat::cpp_try!(
                self.declarator(decl.declarator.get().expect("declarator"), false)
            );
            if !decl.initializer.is_null() {
                crate::compat::cpp_try!(self.initializer(decl.initializer.get()));
            }
            if decl.definition {
                crate::compat::cpp_try!(self.function_body(&decl.body));
            }
            self.close();
        }
        Ok(())
    }
    fn function_body(&mut self, body: &'ast FunctionBody) -> Result<(), StringError> {
        {
            if !body.try_block.is_null() {
                crate::compat::cpp_try!(self.open(b"function-try-block", b""));
            }
            if let Some(ctor_initializer) = body.ctor_initializer.get() {
                crate::compat::cpp_try!(self.ctor_initializer(ctor_initializer));
            }
            crate::compat::cpp_try!(self.statement(body.body.get().expect("body").upcast()));
            if let Some(try_block) = body.try_block.get() {
                for handler in try_block.get().handlers.iter() {
                    crate::compat::cpp_try!(self.handler(handler));
                }
                self.close();
            }
        }
        Ok(())
    }
    fn ctor_initializer(
        &mut self,
        initializer: RefNode<'ast, CtorInitializer>,
    ) -> Result<(), StringError> {
        {
            let initializer = initializer.get();
            crate::compat::cpp_try!(self.open(b"ctor-initializer", b""));
            for member in initializer.initializers.iter() {
                crate::compat::cpp_try!(self.open(b"mem-initializer", b""));
                let name = RenderName(member.name.get().expect("name"));
                crate::compat::cpp_try!(self.line(
                    b"mem-initializer-id",
                    crate::compat::cpp_try!(name).as_bytes(),
                ));
                if member.braced {
                    crate::compat::cpp_try!(
                        self.expression(member.list.get().expect("list").upcast())
                    );
                } else {
                    crate::compat::cpp_try!(
                        self.expression_list(b"paren-argument-list", member.arguments.iter())
                    );
                }
                if member.pack {
                    crate::compat::cpp_try!(self.line(
                        b"pack-expansion",
                        crate::compat::cpp_try!(TokenText(TokenKind::OP_DOTS)).as_bytes(),
                    ));
                }
                self.close();
            }
            self.close();
        }
        Ok(())
    }
    fn decl_specifier_seq(
        &mut self,
        specifiers: ArenaSlice<'ast, DeclSpecifier>,
    ) -> Result<(), StringError> {
        if specifiers.is_empty() {
            return Ok(());
        }
        crate::compat::cpp_try!(self.open(b"decl-specifier-seq", b""));
        for specifier in specifiers.iter() {
            match specifier.kind {
                DeclSpecKind::Keyword => crate::compat::cpp_try!(self.line(
                    b"decl-specifier",
                    crate::compat::cpp_try!(TokenText(specifier.keyword)).as_bytes(),
                )),
                DeclSpecKind::Name => {
                    let name = specifier.name().expect("name");
                    let lone = !name.qualified()
                        && !name.typename_keyword.get()
                        && name.get().last_component().kind == NameComponentKind::Identifier
                        && !name.get().last_component().has_arguments;
                    if lone {
                        let identifier = name.get().last_component().identifier();
                        let mut text = crate::compat::cpp_try!(Spelling_identifier(identifier));
                        crate::compat::cpp_try!(text.insert_prefix(b"TT_IDENTIFIER:"));
                        crate::compat::cpp_try!(self.line(b"decl-specifier", text.as_bytes()));
                    } else if !crate::compat::cpp_try!(
                        self.decltype_qualified_name(b"decl-specifier", name)
                    ) {
                        let text = RenderName(name);
                        crate::compat::cpp_try!(
                            self.line(b"decl-specifier", crate::compat::cpp_try!(text).as_bytes(),)
                        );
                    }
                }
                DeclSpecKind::Decltype => {
                    let operand = specifier.operand().expect("operand");
                    {
                        let mut text = crate::compat::cpp_try!(RenderExpression(operand));
                        crate::compat::cpp_try!(text.insert_prefix(b"decltype("));
                        crate::compat::cpp_try!(text.append(b")"));
                        crate::compat::cpp_try!(self.open(b"decl-specifier", text.as_bytes()));
                    }
                    crate::compat::cpp_try!(self.expression(operand));
                    self.close();
                }
                DeclSpecKind::DecltypeAuto => {
                    crate::compat::cpp_try!(self.line(b"decl-specifier", b"decltype(auto)"));
                }
                _ => {
                    crate::compat::cpp_try!(self.owned_specifier(specifier))
                }
            }
        }
        self.close();
        Ok(())
    }
    fn decltype_qualified_name(
        &mut self,
        label: &[u8],
        name: RefNode<'ast, Name>,
    ) -> Result<bool, StringError> {
        if name.global
            || name.components.len() < 2
            || name.components.as_slice()[0].kind != NameComponentKind::Decltype
        {
            return Ok(false);
        }
        let text = RenderName(name);
        crate::compat::cpp_try!(self.open(label, crate::compat::cpp_try!(text).as_bytes(),));
        let operand = name.get().components.as_slice()[0]
            .decltype_operand()
            .expect("decltype_operand");
        crate::compat::cpp_try!(self.expression(operand));
        let text = RenderNameParts(
            name.global,
            false,
            false,
            &name.get().components.as_slice()[1..],
        );
        crate::compat::cpp_try!(self.line(
            b"qualified-type-name",
            crate::compat::cpp_try!(text).as_bytes(),
        ));
        self.close();
        Ok(true)
    }
    fn type_specifier_seq(
        &mut self,
        specifiers: ArenaSlice<'ast, DeclSpecifier>,
    ) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.open(b"type-specifier-seq", b""));
        for specifier in specifiers.iter() {
            match specifier.kind {
                DeclSpecKind::Keyword => crate::compat::cpp_try!(self.line(
                    if IsCvKeyword(specifier.keyword) {
                        b"cv-qualifier"
                    } else {
                        b"type-specifier"
                    },
                    crate::compat::cpp_try!(TokenText(specifier.keyword)).as_bytes(),
                )),
                DeclSpecKind::Name => {
                    let name = specifier.name().expect("name");
                    if !crate::compat::cpp_try!(
                        self.decltype_qualified_name(b"decltype-specifier", name)
                    ) {
                        let text = RenderName(name);
                        crate::compat::cpp_try!(
                            self.line(b"type-name", crate::compat::cpp_try!(text).as_bytes(),)
                        );
                    }
                }
                DeclSpecKind::Decltype => {
                    let operand = specifier.operand().expect("operand");
                    {
                        let mut text = crate::compat::cpp_try!(RenderExpression(operand));
                        crate::compat::cpp_try!(text.insert_prefix(b"decltype("));
                        crate::compat::cpp_try!(text.append(b")"));
                        crate::compat::cpp_try!(self.open(b"decltype-specifier", text.as_bytes()));
                    }
                    crate::compat::cpp_try!(self.expression(operand));
                    self.close();
                }
                DeclSpecKind::DecltypeAuto => {
                    crate::compat::cpp_try!(self.line(b"decltype-specifier", b"decltype(auto)"));
                }
                _ => {
                    crate::compat::cpp_try!(self.owned_specifier(specifier))
                }
            }
        }
        self.close();
        Ok(())
    }
    fn owned_specifier(&mut self, specifier: &'ast DeclSpecifier) -> Result<(), StringError> {
        match specifier.kind {
            DeclSpecKind::ConstrainedAuto => {
                let mut text = crate::compat::cpp_try!(RenderName(specifier.name().expect("name")));
                crate::compat::cpp_try!(text.append(if specifier.keyword == TokenKind::KW_AUTO {
                    b" auto"
                } else {
                    b" decltype(auto)"
                }));
                crate::compat::cpp_try!(
                    self.line(b"constrained-placeholder-type", text.as_bytes())
                );
            }
            DeclSpecKind::Constinit => {
                crate::compat::cpp_try!(self.line(
                    b"decl-specifier",
                    if specifier.keyword == TokenKind::KW_CONSTINIT {
                        b"constinit"
                    } else {
                        b"__constinit"
                    }
                ));
            }
            DeclSpecKind::AtomicQualifier => {
                crate::compat::cpp_try!(self.line(b"cv-qualifier", b"_Atomic"));
            }
            DeclSpecKind::CAutoType => {
                crate::compat::cpp_try!(self.line(
                    b"decl-specifier",
                    if specifier.keyword == TokenKind::KW_AUTO {
                        b"auto"
                    } else {
                        b"__auto_type"
                    },
                ));
            }
            DeclSpecKind::Class => {
                let class = specifier.class_specifier().expect("class_specifier");
                crate::compat::cpp_try!(self.class_specifier(class))
            }
            DeclSpecKind::Elaborated => {
                let text = RenderName(specifier.name().expect("name"));
                crate::compat::cpp_try!(self.open(
                    b"class-forward-declaration",
                    crate::compat::cpp_try!(text).as_bytes(),
                ));
                crate::compat::cpp_try!(self.line(
                    b"class-key",
                    crate::compat::cpp_try!(TokenText(specifier.keyword)).as_bytes(),
                ));
                self.close();
            }
            DeclSpecKind::Enum => {
                let specifier = specifier.enum_specifier().expect("enum_specifier");
                crate::compat::cpp_try!(self.enum_specifier(specifier))
            }
            DeclSpecKind::Mode => {
                // C++ std::string(const char*) scans the identifier's NUL-terminated bytes.
                let mode = specifier.mode().expect("mode").spelling_cstr();
                crate::compat::cpp_try!(self.line(
                    b"mode-attribute",
                    crate::compat::cpp_try!(ByteString::from_bytes(mode.to_bytes())).as_bytes(),
                ))
            }
            DeclSpecKind::Vector => {
                let operand = specifier.operand().expect("operand");
                crate::compat::cpp_try!(self.open(
                    b"vector-attribute",
                    crate::compat::cpp_try!(RenderExpression(operand)).as_bytes(),
                ));
                crate::compat::cpp_try!(self.expression(operand));
                self.close();
            }
            _ => {}
        }
        Ok(())
    }
    fn class_specifier(
        &mut self,
        specifier: RefNode<'ast, ClassSpecifier>,
    ) -> Result<(), StringError> {
        {
            let specifier = specifier.get();
            {
                let text = match specifier.name.get() {
                    None => ByteString::new(),
                    Some(name) => crate::compat::cpp_try!(RenderName(name)),
                };
                crate::compat::cpp_try!(self.open(b"class-specifier", text.as_bytes()));
            }
            crate::compat::cpp_try!(self.line(
                b"class-key",
                crate::compat::cpp_try!(TokenText(specifier.key)).as_bytes(),
            ));
            if specifier.r#final {
                crate::compat::cpp_try!(
                    self.line(
                        b"class-virt-specifier",
                        crate::compat::cpp_try!(ByteString::from_bytes(b"TT_IDENTIFIER:final",))
                            .as_bytes(),
                    )
                );
            }
            if specifier.has_base_clause {
                crate::compat::cpp_try!(self.open(b"base-clause", b""));
                for base in specifier.bases.iter() {
                    crate::compat::cpp_try!(self.open(b"base-specifier", b""));
                    if base.is_virtual && base.virtual_first {
                        crate::compat::cpp_try!(self.line(
                            b"virtual",
                            crate::compat::cpp_try!(TokenText(TokenKind::KW_VIRTUAL)).as_bytes(),
                        ));
                    }
                    if base.has_access {
                        crate::compat::cpp_try!(self.line(
                            b"access-specifier",
                            crate::compat::cpp_try!(TokenText(base.access)).as_bytes(),
                        ));
                    }
                    if base.is_virtual && !base.virtual_first {
                        crate::compat::cpp_try!(self.line(
                            b"virtual",
                            crate::compat::cpp_try!(TokenText(TokenKind::KW_VIRTUAL)).as_bytes(),
                        ));
                    }
                    let text = RenderName(base.name.get().expect("name"));
                    crate::compat::cpp_try!(
                        self.line(b"base-name", crate::compat::cpp_try!(text).as_bytes())
                    );
                    if base.pack {
                        crate::compat::cpp_try!(self.line(
                            b"pack-expansion",
                            crate::compat::cpp_try!(TokenText(TokenKind::OP_DOTS)).as_bytes(),
                        ));
                    }
                    self.close();
                }
                self.close();
            }
            crate::compat::cpp_try!(self.declarations(&specifier.members));
            self.close();
        }
        Ok(())
    }
    fn enum_specifier(
        &mut self,
        specifier: RefNode<'ast, EnumSpecifier>,
    ) -> Result<(), StringError> {
        {
            let specifier = specifier.get();
            {
                let text = match specifier.name.get() {
                    None => ByteString::new(),
                    Some(name) => crate::compat::cpp_try!(RenderName(name)),
                };
                crate::compat::cpp_try!(self.open(b"enum-specifier", text.as_bytes()));
            }
            if specifier.scoped {
                crate::compat::cpp_try!(self.line(
                    b"enum-key",
                    crate::compat::cpp_try!(TokenText(specifier.key)).as_bytes(),
                ));
            }
            if !specifier.underlying.is_null() {
                crate::compat::cpp_try!(self.type_id(specifier.underlying.get()));
            }
            for enumerator in specifier.enumerators.iter() {
                crate::compat::cpp_try!(self.open(
                    b"enumerator",
                    crate::compat::cpp_try!(Spelling_identifier(enumerator.name.get())).as_bytes()
                ));
                if let Some(value) = enumerator.value.get() {
                    crate::compat::cpp_try!(self.expression(value));
                }
                self.close();
            }
            self.close();
        }
        Ok(())
    }
    fn type_id(&mut self, ty: Option<RefNode<'ast, TypeId>>) -> Result<(), StringError> {
        {
            crate::compat::cpp_try!(self.open(b"type-id", b""));
            let ty = ty.expect("type-id").get();
            crate::compat::cpp_try!(self.type_specifier_seq(ty.specifiers.view()));
            if let Some(declarator) = ty.declarator.get() {
                crate::compat::cpp_try!(self.declarator(declarator, false));
            }
            self.close();
        }
        Ok(())
    }
    fn declarator(
        &mut self,
        declarator: RefNode<'ast, Declarator>,
        trailing_pack: bool,
    ) -> Result<(), StringError> {
        {
            let declarator = declarator.get();
            crate::compat::cpp_try!(self.open(
                if declarator.r#abstract {
                    b"abstract-declarator"
                } else {
                    b"declarator"
                },
                b"",
            ));
            for pointer in declarator.pointers.iter() {
                if pointer.kind == TokenKind::OP_COLON2 {
                    let mut text = crate::compat::cpp_try!(RenderName(
                        pointer.class_name.get().expect("class_name")
                    ));
                    crate::compat::cpp_try!(text.append(b"::*"));
                    crate::compat::cpp_try!(self.line(b"ptr-operator", text.as_bytes()));
                } else {
                    let spelling = crate::compat::cpp_try!(ByteString::from_bytes(
                        TokenKindSpelling_alternative(pointer.kind, pointer.alternative).to_bytes(),
                    ));
                    crate::compat::cpp_try!(
                        self.line(
                            b"ptr-operator",
                            crate::compat::cpp_try!(TokenText_spelling(
                                pointer.kind,
                                spelling.as_bytes(),
                            ))
                            .as_bytes(),
                        )
                    );
                }
                for cv in pointer.cv.iter() {
                    crate::compat::cpp_try!(self.line(
                        b"cv-qualifier",
                        crate::compat::cpp_try!(TokenText(*cv)).as_bytes(),
                    ));
                }
                if pointer.atomic {
                    crate::compat::cpp_try!(self.line(b"cv-qualifier", b"_Atomic"));
                }
            }
            if declarator.pack.get() == PackPosition::BeforeName {
                crate::compat::cpp_try!(self.line(b"parameter-pack", b"..."));
            }
            if let Some(name) = declarator.name.get() {
                let text = RenderName(name);
                crate::compat::cpp_try!(
                    self.line(b"identifier", crate::compat::cpp_try!(text).as_bytes())
                );
            }
            if let Some(nested) = declarator.nested.get() {
                crate::compat::cpp_try!(self.open(b"nested-declarator", b""));
                crate::compat::cpp_try!(self.declarator(nested, false));
                self.close();
            }
            for suffix in declarator.suffixes.iter() {
                crate::compat::cpp_try!(self.declarator_suffix(suffix));
            }
            if trailing_pack {
                crate::compat::cpp_try!(self.line(b"parameter-pack", b"..."));
            }
            self.close();
        }
        Ok(())
    }
    fn declarator_suffix(&mut self, suffix: &'ast DeclaratorSuffix) -> Result<(), StringError> {
        {
            if suffix.kind == DeclaratorSuffixKind::Array {
                crate::compat::cpp_try!(self.open(b"array-suffix", b""));
                if suffix.array_static {
                    crate::compat::cpp_try!(self.line(b"minimum-bound", b""));
                }
                if suffix.array_cv & DeclaratorSuffix::kArrayConst != 0 {
                    crate::compat::cpp_try!(self.line(b"cv-qualifier", b"const"));
                }
                if suffix.array_cv & DeclaratorSuffix::kArrayVolatile != 0 {
                    crate::compat::cpp_try!(self.line(b"cv-qualifier", b"volatile"));
                }
                if suffix.array_cv & DeclaratorSuffix::kArrayAtomic != 0 {
                    crate::compat::cpp_try!(self.line(b"cv-qualifier", b"_Atomic"));
                }
                if suffix.array_cv & DeclaratorSuffix::kArrayRestrict != 0 {
                    crate::compat::cpp_try!(self.line(b"cv-qualifier", b"restrict"));
                }
                if suffix.array_star {
                    crate::compat::cpp_try!(self.line(b"unspecified-vla-bound", b"*"));
                }
                if let Some(bound) = suffix.bound.get() {
                    crate::compat::cpp_try!(self.expression(bound));
                }
                self.close();
                return Ok(());
            }
            crate::compat::cpp_try!(self.parameter_clause(suffix.parameters.get()));
            for qualifier in suffix.qualifiers.iter() {
                let mut text = ByteString::new();
                let mut renderer = SyntaxRenderer::new(&mut text);
                match qualifier.kind {
                    FunctionQualifierKind::Cv => crate::compat::cpp_try!(self.line(
                        b"cv-qualifier",
                        crate::compat::cpp_try!(TokenText(qualifier.token)).as_bytes(),
                    )),
                    FunctionQualifierKind::Ref => crate::compat::cpp_try!(self.line(
                        b"ref-qualifier",
                        crate::compat::cpp_try!(TokenText(qualifier.token)).as_bytes(),
                    )),
                    FunctionQualifierKind::Noexcept | FunctionQualifierKind::Throw => {
                        crate::compat::cpp_try!(renderer.function_qualifier(qualifier));
                        crate::compat::cpp_try!(
                            self.open(b"function-qualifier", renderer.out_.as_bytes())
                        );
                        if qualifier.kind == FunctionQualifierKind::Noexcept
                            && qualifier.has_operand
                        {
                            crate::compat::cpp_try!(self.expression(
                                qualifier.noexcept_operand.get().expect("noexcept_operand")
                            ));
                        }
                        self.close();
                    }
                    FunctionQualifierKind::Virt => {
                        let mut text =
                            crate::compat::cpp_try!(Spelling_identifier(qualifier.virt.get()));
                        crate::compat::cpp_try!(text.insert_prefix(b"TT_IDENTIFIER:"));
                        crate::compat::cpp_try!(self.line(b"virt-specifier", text.as_bytes()));
                    }
                    FunctionQualifierKind::TrailingReturn => {
                        crate::compat::cpp_try!(
                            self.open(
                                b"trailing-return-type",
                                crate::compat::cpp_try!(RenderTypeId(
                                    qualifier.trailing.get().expect("trailing")
                                ))
                                .as_bytes(),
                            )
                        );
                        crate::compat::cpp_try!(self.type_id(qualifier.trailing.get()));
                        self.close();
                    }
                    FunctionQualifierKind::Requires => {
                        crate::compat::cpp_try!(self.open(b"requires-clause", b""));
                        crate::compat::cpp_try!(self.expression(
                            qualifier.noexcept_operand.get().expect("noexcept_operand")
                        ));
                        self.close();
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
    fn parameter_clause(
        &mut self,
        clause: Option<RefNode<'ast, ParameterClause>>,
    ) -> Result<(), StringError> {
        {
            crate::compat::cpp_try!(self.open(b"parameter-clause", b""));
            let clause = clause.expect("parameter clause");
            let trailing = TrailingDeclaratorPack(clause);
            let clause = clause.get();
            for parameter in clause.parameters.iter() {
                let parameter = parameter.get().expect("parameter");
                crate::compat::cpp_try!(self.open(b"parameter-declaration", b""));
                crate::compat::cpp_try!(self.decl_specifier_seq(parameter.get().specifiers.view()));
                let pack = trailing
                    && parameter.as_ptr()
                        == clause.parameters.as_slice()[clause.parameters.len() as usize - 1].ptr();
                if let Some(declarator) = parameter.get().declarator.get() {
                    crate::compat::cpp_try!(self.declarator(declarator, pack));
                } else if pack {
                    crate::compat::cpp_try!(self.open(b"declarator", b""));
                    crate::compat::cpp_try!(self.line(b"parameter-pack", b"..."));
                    self.close();
                }
                if !parameter.default_argument.is_null() {
                    crate::compat::cpp_try!(self.open(b"default-argument", b""));
                    crate::compat::cpp_try!(
                        self.initializer(parameter.get().default_argument.get())
                    );
                    self.close();
                }
                self.close();
            }
            if clause.ellipsis && !trailing {
                crate::compat::cpp_try!(self.line(b"parameter-pack", b"..."));
            }
            self.close();
        }
        Ok(())
    }
    fn initializer(
        &mut self,
        initializer: Option<RefNode<'ast, Initializer>>,
    ) -> Result<(), StringError> {
        {
            crate::compat::cpp_try!(self.open(b"initializer", b""));
            let initializer = initializer.expect("initializer").get();
            match initializer.kind {
                InitializerKind::Assign | InitializerKind::Braced => {
                    crate::compat::cpp_try!(
                        self.expression(initializer.expression.get().expect("expression"))
                    )
                }
                InitializerKind::Parenthesized => {
                    crate::compat::cpp_try!(
                        self.expression_list(b"paren-initializer", initializer.arguments.iter())
                    )
                }
                InitializerKind::Default => {
                    crate::compat::cpp_try!(self.line(b"special-initializer", b"default"))
                }
                InitializerKind::Delete => {
                    crate::compat::cpp_try!(self.line(b"special-initializer", b"delete"))
                }
                _ => {}
            }
            self.close();
        }
        Ok(())
    }
    fn template_parameter_clause(
        &mut self,
        parameters: Option<&'ast TemplateParameterList>,
    ) -> Result<(), StringError> {
        {
            if let Some(parameters) = parameters {
                crate::compat::cpp_try!(self.template_parameter_clause_prefix(
                    parameters,
                    parameters.parameters.len() as usize,
                ));
            } else {
                crate::compat::cpp_try!(self.open(b"template-parameter-clause", b""));
                self.close();
            }
        }
        Ok(())
    }
    fn template_parameter_clause_prefix(
        &mut self,
        list: &'ast TemplateParameterList,
        limit: usize,
    ) -> Result<(), StringError> {
        {
            crate::compat::cpp_try!(self.open(b"template-parameter-clause", b""));
            let count = limit.min(list.parameters.len() as usize);
            if count != 0 {
                crate::compat::cpp_try!(self.open(b"template-parameter-list", b""));
                for parameter in list.parameters.iter().take(count) {
                    crate::compat::cpp_try!(
                        self.template_parameter(parameter.get().expect("template parameter"))
                    );
                }
                self.close();
            }
            self.close();
        }
        Ok(())
    }
    fn template_parameter(
        &mut self,
        parameter: RefNode<'ast, TemplateParameter>,
    ) -> Result<(), StringError> {
        {
            if parameter.kind == TemplateParameterKind::NonType {
                let parameter = parameter.get();
                crate::compat::cpp_try!(self.open(b"non-type-template-parameter", b""));
                crate::compat::cpp_try!(self.decl_specifier_seq(parameter.specifiers.view()));
                if parameter.pack {
                    crate::compat::cpp_try!(self.line(b"parameter-pack", b"..."));
                }
                if let Some(declarator) = parameter.declarator.get() {
                    crate::compat::cpp_try!(self.declarator(declarator, false));
                }
                if let Some(default_value) = parameter.default_value.get() {
                    crate::compat::cpp_try!(self.open(b"default-template-argument", b""));
                    crate::compat::cpp_try!(self.expression(default_value));
                    self.close();
                }
                self.close();
                return Ok(());
            }
            crate::compat::cpp_try!(self.open(b"type-parameter", b""));
            if parameter.kind == TemplateParameterKind::Template {
                crate::compat::cpp_try!(self.line(b"template-template-parameter", b""));
                crate::compat::cpp_try!(
                    self.template_parameter_clause(
                        parameter.get().parameters.get().map(RefNode::get)
                    )
                );
            }
            if let Some(constraint) = TypeParameterConstraintNode(parameter) {
                crate::compat::cpp_try!(self.open(b"type-constraint", b""));
                let text = RenderName(constraint);
                crate::compat::cpp_try!(
                    self.line(b"name", crate::compat::cpp_try!(text).as_bytes())
                );
                self.close();
            } else {
                crate::compat::cpp_try!(self.line(
                    b"parameter-key",
                    crate::compat::cpp_try!(TokenText(parameter.key)).as_bytes(),
                ));
            }
            if parameter.pack {
                crate::compat::cpp_try!(self.line(b"parameter-pack", b"..."));
            }
            if !parameter.name.is_null() {
                crate::compat::cpp_try!(self.line(
                    b"identifier",
                    crate::compat::cpp_try!(Spelling_identifier(parameter.name.get())).as_bytes()
                ));
            }
            if !parameter.default_type.is_null() {
                crate::compat::cpp_try!(self.open(b"default-template-argument", b""));
                crate::compat::cpp_try!(self.type_id(parameter.get().default_type.get()));
                self.close();
            }
            self.close();
        }
        Ok(())
    }
    fn statement(&mut self, stmt: Node<'ast, Stmt>) -> Result<(), StringError> {
        {
            match stmt.kind {
                StmtKind::Ambiguous => {
                    let reading = AmbiguousStmt::reading_at(stmt.cast(), 0);
                    crate::compat::cpp_try!(self.statement(reading))
                }
                StmtKind::Compound => {
                    crate::compat::cpp_try!(self.open(b"compound-statement", b""));
                    for item in compound_statements(stmt.cast::<CompoundStmt>()) {
                        crate::compat::cpp_try!(self.statement(item));
                    }
                    self.close();
                }
                StmtKind::Expression => {
                    crate::compat::cpp_try!(self.open(b"expression-statement", b""));
                    if let Some(expression) = stmt.cast::<ExpressionStmt>().get().expression.get() {
                        crate::compat::cpp_try!(self.expression(expression));
                    }
                    self.close();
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
                    crate::compat::cpp_try!(self.open(b"if-statement", b""));
                    crate::compat::cpp_try!(self.condition(&branch.condition));
                    crate::compat::cpp_try!(self.open(b"then", b""));
                    crate::compat::cpp_try!(
                        self.statement(branch.then_branch.get().expect("then_branch"))
                    );
                    self.close();
                    if let Some(else_branch) = branch.else_branch.get() {
                        crate::compat::cpp_try!(self.open(b"else", b""));
                        crate::compat::cpp_try!(self.statement(else_branch));
                        self.close();
                    }
                    self.close();
                }
                StmtKind::Switch | StmtKind::While => {
                    let lp = stmt.cast::<ConditionalLoopStmt>().get();
                    crate::compat::cpp_try!(self.open(
                        if stmt.kind == StmtKind::Switch {
                            b"switch-statement"
                        } else {
                            b"while-statement"
                        },
                        b"",
                    ));
                    crate::compat::cpp_try!(self.condition(&lp.condition));
                    crate::compat::cpp_try!(self.statement(lp.body.get().expect("body")));
                    self.close();
                }
                StmtKind::Do => {
                    let lp = stmt.cast::<DoStmt>().get();
                    crate::compat::cpp_try!(self.open(b"do-statement", b""));
                    crate::compat::cpp_try!(self.statement(lp.body.get().expect("body")));
                    crate::compat::cpp_try!(self.open(b"condition", b""));
                    crate::compat::cpp_try!(
                        self.expression(lp.condition.get().expect("condition"))
                    );
                    self.close();
                    self.close();
                }
                StmtKind::For => {
                    let lp = stmt.cast::<ForStmt>().get();
                    crate::compat::cpp_try!(self.open(b"for-statement", b""));
                    crate::compat::cpp_try!(self.open(b"for-init-statement", b""));
                    if let Some(init_declaration) = lp.init_declaration.get() {
                        crate::compat::cpp_try!(self.declaration(init_declaration));
                    } else if !lp.init_expression.is_null() {
                        crate::compat::cpp_try!(
                            self.expression(lp.init_expression.get().expect("init_expression"))
                        );
                    }
                    self.close();
                    if let Some(condition) = lp.condition.get() {
                        crate::compat::cpp_try!(self.condition(condition.get()));
                    }
                    if let Some(iteration) = lp.iteration.get() {
                        crate::compat::cpp_try!(self.open(b"iteration", b""));
                        crate::compat::cpp_try!(self.expression(iteration));
                        self.close();
                    }
                    crate::compat::cpp_try!(self.statement(lp.body.get().expect("body")));
                    self.close();
                }
                StmtKind::RangeFor => {
                    let lp = stmt.cast::<RangeForStmt>().get();
                    crate::compat::cpp_try!(self.open(b"range-for-statement", b""));
                    crate::compat::cpp_try!(self.open(b"range-declaration", b""));
                    crate::compat::cpp_try!(self.decl_specifier_seq(lp.specifiers.view()));
                    crate::compat::cpp_try!(
                        self.declarator(lp.declarator.get().expect("declarator"), false)
                    );
                    self.close();
                    crate::compat::cpp_try!(self.open(b"range-initializer", b""));
                    crate::compat::cpp_try!(self.expression(lp.range.get().expect("range")));
                    self.close();
                    crate::compat::cpp_try!(self.statement(lp.body.get().expect("body")));
                    self.close();
                }
                StmtKind::Case => {
                    let label = stmt.cast::<CaseStmt>().get();
                    crate::compat::cpp_try!(self.open(b"case-statement", b""));
                    crate::compat::cpp_try!(self.expression(label.value.get().expect("value")));
                    if let Some(range_end) = label.range_end.get() {
                        self.expression(range_end.get().expression.get().expect("expression"))?;
                    }
                    crate::compat::cpp_try!(self.statement(label.body.get().expect("body")));
                    self.close();
                }
                StmtKind::Default => {
                    crate::compat::cpp_try!(self.open(b"default-statement", b""));
                    crate::compat::cpp_try!(
                        self.statement(stmt.cast::<LabeledStmt>().get().body.get().expect("body"))
                    );
                    self.close();
                }
                StmtKind::Labeled => {
                    let label = stmt.cast::<LabeledStmt>().get();
                    crate::compat::cpp_try!(self.open(
                        b"labeled-statement",
                        crate::compat::cpp_try!(Spelling_identifier(label.label.get())).as_bytes()
                    ));
                    crate::compat::cpp_try!(self.statement(label.body.get().expect("body")));
                    self.close();
                }
                StmtKind::Asm => crate::compat::cpp_try!(self.line(b"asm-statement", b"")),
                StmtKind::Break => {
                    crate::compat::cpp_try!(self.line(b"break-statement", b""))
                }
                StmtKind::Continue => {
                    crate::compat::cpp_try!(self.line(b"continue-statement", b""))
                }
                StmtKind::Goto => {
                    let goto = stmt.cast::<GotoStmt>().get();
                    if let Some(target) = goto.target.get() {
                        crate::compat::cpp_try!(self.open(b"computed-goto-statement", b""));
                        crate::compat::cpp_try!(self.expression(target));
                        self.close();
                    } else {
                        crate::compat::cpp_try!(
                            self.line(
                                b"goto-statement",
                                crate::compat::cpp_try!(Spelling_identifier(goto.label.get()))
                                    .as_bytes()
                            )
                        );
                    }
                }
                StmtKind::Return | StmtKind::Throw => {
                    crate::compat::cpp_try!(self.open(
                        if stmt.kind == StmtKind::Return {
                            b"return-statement"
                        } else {
                            b"throw-statement"
                        },
                        b"",
                    ));
                    if let Some(value) = stmt.cast::<ValueStmt>().get().value.get() {
                        crate::compat::cpp_try!(self.expression(value));
                    }
                    self.close();
                }
                StmtKind::Try => {
                    let block = stmt.cast::<TryStmt>().get();
                    crate::compat::cpp_try!(self.open(b"try-block", b""));
                    crate::compat::cpp_try!(
                        self.statement(block.body.get().expect("body").upcast())
                    );
                    for handler in block.handlers.iter() {
                        crate::compat::cpp_try!(self.handler(handler));
                    }
                    self.close();
                }
                _ => {}
            }
        }
        Ok(())
    }
    fn condition(&mut self, condition: &'ast Condition) -> Result<(), StringError> {
        {
            crate::compat::cpp_try!(self.open(b"condition", b""));
            if let Some(declaration) = condition.declaration.get() {
                let declaration = declaration.get();
                crate::compat::cpp_try!(self.open(b"condition-declaration", b""));
                crate::compat::cpp_try!(self.decl_specifier_seq(declaration.specifiers.view()));
                crate::compat::cpp_try!(
                    self.declarator(declaration.declarator.get().expect("declarator"), false)
                );
                crate::compat::cpp_try!(self.initializer(declaration.initializer.get()));
                self.close();
            } else {
                crate::compat::cpp_try!(
                    self.expression(condition.expression.get().expect("expression"))
                );
            }
            self.close();
        }
        Ok(())
    }
    fn handler(&mut self, handler: &'ast Handler) -> Result<(), StringError> {
        {
            crate::compat::cpp_try!(self.open(b"handler", b""));
            crate::compat::cpp_try!(self.open(b"exception-declaration", b""));
            if handler.exception.ellipsis {
                crate::compat::cpp_try!(self.line(b"ellipsis", b"..."));
            } else {
                crate::compat::cpp_try!(
                    self.decl_specifier_seq(handler.exception.specifiers.view())
                );
                if let Some(declarator) = handler.exception.declarator.get() {
                    crate::compat::cpp_try!(self.declarator(declarator, false));
                }
            }
            self.close();
            crate::compat::cpp_try!(self.statement(handler.body.get().expect("body").upcast()));
            self.close();
        }
        Ok(())
    }
    fn expression_list(
        &mut self,
        label: &[u8],
        list: SliceIter<'ast, OptChild<Expr>>,
    ) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.open(label, b""));
        for expression in list {
            crate::compat::cpp_try!(self.expression(expression.get().expect("expression")));
        }
        self.close();
        Ok(())
    }
    fn lambda(&mut self, lambda: Node<'ast, LambdaExpr>) -> Result<(), StringError> {
        {
            crate::compat::cpp_try!(self.open(b"lambda-expression", b""));
            let mut introducer = ByteString::new();
            crate::compat::cpp_try!(SyntaxRenderer::new(&mut introducer).lambda_introducer(lambda));
            crate::compat::cpp_try!(self.line(b"lambda-introducer", introducer.as_bytes()));
            let lambda = lambda.get();
            if lambda.explicit_template_parameter_count != 0 {
                let template_parameters = lambda
                    .template_parameters
                    .get()
                    .expect("template_parameters")
                    .get();
                crate::compat::cpp_try!(self.template_parameter_clause_prefix(
                    template_parameters,
                    lambda.explicit_template_parameter_count as usize,
                ));
            }
            if let Some(constraints) = lambda.constraints.get()
                && let Some(head) = constraints.get().head.get()
            {
                crate::compat::cpp_try!(self.open(b"requires-clause", b""));
                crate::compat::cpp_try!(self.expression(head));
                self.close();
            }
            if lambda.has_declarator() {
                crate::compat::cpp_try!(self.open(b"lambda-declarator", b""));
                crate::compat::cpp_try!(self.parameter_clause(lambda.parameters.get()));
                if lambda.is_mutable() {
                    crate::compat::cpp_try!(self.line(
                        b"lambda-specifier",
                        crate::compat::cpp_try!(TokenText(TokenKind::KW_MUTABLE)).as_bytes(),
                    ));
                }
                if lambda.is_constexpr() || lambda.is_consteval() {
                    crate::compat::cpp_try!(
                        self.line(
                            b"lambda-specifier",
                            crate::compat::cpp_try!(TokenText(if lambda.is_consteval() {
                                TokenKind::KW_CONSTEVAL
                            } else {
                                TokenKind::KW_CONSTEXPR
                            }))
                            .as_bytes()
                        )
                    );
                }
                if lambda.has_noexcept() {
                    crate::compat::cpp_try!(self.open(b"noexcept-specification", b""));
                    if let Some(noexcept_operand) = lambda.noexcept_operand.get() {
                        crate::compat::cpp_try!(self.expression(noexcept_operand));
                    }
                    self.close();
                }
                if lambda.has_throw() {
                    let mut text = ByteString::new();
                    let mut renderer = SyntaxRenderer::new(&mut text);
                    crate::compat::cpp_try!(renderer.throw_specification(&lambda.throw_types));
                    crate::compat::cpp_try!(
                        self.open(b"function-qualifier", renderer.out_.as_bytes())
                    );
                    self.close();
                }
                if !lambda.trailing.is_null() {
                    crate::compat::cpp_try!(self.open(b"trailing-return-type", b""));
                    crate::compat::cpp_try!(self.type_id(lambda.trailing.get()));
                    self.close();
                }
                self.close();
            }
            if let Some(constraints) = lambda.constraints.get()
                && let Some(trailing) = constraints.get().trailing.get()
            {
                crate::compat::cpp_try!(self.open(b"requires-clause", b""));
                crate::compat::cpp_try!(self.expression(trailing));
                self.close();
            }
            crate::compat::cpp_try!(self.statement(lambda.body.get().expect("body").upcast()));
            self.close();
        }
        Ok(())
    }
    #[inline(never)]
    pub(super) fn expression(&mut self, expr: Node<'ast, Expr>) -> Result<(), StringError> {
        {
            let base = self.spine_.len();
            let mut first = expr;
            let mut left = ChainOperand(expr);
            while let Some(operand) = left {
                crate::compat::cpp_try!(self.chain_label(first));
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
    fn chain_label(&mut self, expr: Node<'_, Expr>) -> Result<(), StringError> {
        {
            match expr.kind {
                ExprKind::Binary | ExprKind::Assign => {
                    let binary = expr.cast::<BinaryExpr>();
                    let spelling = crate::compat::cpp_try!(ByteString::from_bytes(
                        TokenKindSpelling_alternative(binary.op, binary.alternative).to_bytes(),
                    ));
                    crate::compat::cpp_try!(
                        self.open(
                            if expr.kind == ExprKind::Binary {
                                b"binary-expression"
                            } else {
                                b"assignment-expression"
                            },
                            crate::compat::cpp_try!(TokenText_spelling(
                                binary.op,
                                spelling.as_bytes(),
                            ))
                            .as_bytes(),
                        )
                    );
                }
                ExprKind::Postfix => {
                    let postfix = expr.cast::<UnaryExpr>();
                    let spelling = crate::compat::cpp_try!(ByteString::from_bytes(
                        TokenKindSpelling_alternative(postfix.op, postfix.alternative).to_bytes(),
                    ));
                    crate::compat::cpp_try!(
                        self.open(
                            b"postfix-expression",
                            crate::compat::cpp_try!(TokenText_spelling(
                                postfix.op,
                                spelling.as_bytes(),
                            ))
                            .as_bytes(),
                        )
                    );
                }
                ExprKind::Call => {
                    crate::compat::cpp_try!(self.open(b"call-expression", b""))
                }
                ExprKind::Subscript => {
                    crate::compat::cpp_try!(self.open(b"subscript-expression", b""))
                }
                ExprKind::Member => crate::compat::cpp_try!(self.open(
                    b"member-expression",
                    crate::compat::cpp_try!(TokenText(expr.cast::<MemberExpr>().op,)).as_bytes(),
                )),
                _ => {}
            }
        }
        Ok(())
    }
    fn chain_rest(&mut self, expr: Node<'ast, Expr>) -> Result<(), StringError> {
        {
            match expr.kind {
                ExprKind::Binary | ExprKind::Assign => {
                    crate::compat::cpp_try!(
                        self.expression(
                            expr.cast::<BinaryExpr>().get().right.get().expect("right")
                        )
                    )
                }
                ExprKind::Call => {
                    crate::compat::cpp_try!(self.expression_list(
                        b"argument-list",
                        expr.cast::<CallExpr>().get().arguments.iter()
                    ))
                }
                ExprKind::Subscript => {
                    crate::compat::cpp_try!(
                        self.expression(
                            expr.cast::<SubscriptExpr>()
                                .get()
                                .index
                                .get()
                                .expect("index")
                        )
                    )
                }
                ExprKind::Member => {
                    let mut name = ByteString::new();
                    let member = expr
                        .cast::<MemberExpr>()
                        .get()
                        .member
                        .get()
                        .expect("member");
                    crate::compat::cpp_try!(SyntaxRenderer::new(&mut name).name(member, false));
                    crate::compat::cpp_try!(self.line(b"identifier", name.as_bytes()));
                }
                _ => {}
            }
            self.close();
        }
        Ok(())
    }
    fn operand(&mut self, expr: Node<'ast, Expr>) -> Result<(), StringError> {
        {
            match expr.kind {
                ExprKind::Concept | ExprKind::Id => {
                    let name = expr.cast::<IdExpr>().get().name.get().expect("name");
                    let text = RenderName(name);
                    crate::compat::cpp_try!(
                        self.line(b"id-expression", crate::compat::cpp_try!(text).as_bytes())
                    )
                }
                ExprKind::Literal => {
                    let literal = expr.cast::<LiteralExpr>().get();
                    let prefix: &[u8] = if literal.token_form.get() {
                        b"TT_LITERAL:"
                    } else {
                        b""
                    };
                    let mut text = crate::compat::cpp_try!(Spelling_token(&literal.spelling));
                    crate::compat::cpp_try!(text.insert_prefix(prefix));
                    crate::compat::cpp_try!(self.line(b"literal", text.as_bytes()));
                }
                ExprKind::KeywordLiteral => crate::compat::cpp_try!(
                    self.line(
                        b"keyword-literal",
                        crate::compat::cpp_try!(TokenText(
                            expr.cast::<KeywordLiteralExpr>().keyword,
                        ))
                        .as_bytes(),
                    )
                ),
                ExprKind::LabelAddress => {
                    let identifier = expr.cast::<LabelAddressExpr>().get().label.get();
                    crate::compat::cpp_try!(self.line(
                        b"label-address",
                        crate::compat::cpp_try!(Spelling_identifier(identifier)).as_bytes()
                    ));
                }
                ExprKind::Requires => {
                    crate::compat::cpp_try!(self.print_requires_operand(expr));
                }
                ExprKind::Selection => {
                    crate::compat::cpp_try!(self.print_selection_operand(expr));
                }
                ExprKind::Paren => {
                    crate::compat::cpp_try!(self.open(b"parenthesized-expression", b""));
                    crate::compat::cpp_try!(
                        self.expression(expr.cast::<ParenExpr>().get().inner.get())
                    );
                    self.close();
                }
                ExprKind::Conditional => {
                    let conditional = expr.cast::<ConditionalExpr>().get();
                    crate::compat::cpp_try!(self.open(b"conditional-expression", b""));
                    crate::compat::cpp_try!(
                        self.expression(conditional.condition.get().expect("condition"))
                    );
                    if let Some(then_expr) = conditional.then_expr.get() {
                        crate::compat::cpp_try!(self.expression(then_expr));
                    }
                    crate::compat::cpp_try!(
                        self.expression(conditional.else_expr.get().expect("else_expr"))
                    );
                    self.close();
                }
                ExprKind::Unary => {
                    let unary = expr.cast::<UnaryExpr>().get();
                    {
                        let spelling = crate::compat::cpp_try!(ByteString::from_bytes(
                            TokenKindSpelling_alternative(unary.op, unary.alternative).to_bytes(),
                        ));
                        crate::compat::cpp_try!(
                            self.open(
                                b"unary-expression",
                                crate::compat::cpp_try!(TokenText_spelling(
                                    unary.op,
                                    spelling.as_bytes(),
                                ))
                                .as_bytes(),
                            )
                        );
                    }
                    crate::compat::cpp_try!(self.expression(unary.operand.get().expect("operand")));
                    self.close();
                }
                ExprKind::FunctionalCast => {
                    crate::compat::cpp_try!(self.print_cast_operand(expr));
                }
                ExprKind::Cast => {
                    let cast = expr.cast::<CastExpr>().get();
                    {
                        let text = if cast.cast == TokenKind::OP_LPAREN {
                            crate::compat::cpp_try!(ByteString::from_bytes(b"OP_LPAREN:"))
                        } else {
                            crate::compat::cpp_try!(TokenText(cast.cast))
                        };
                        crate::compat::cpp_try!(self.open(b"cast-expression", text.as_bytes()));
                    }
                    crate::compat::cpp_try!(self.type_id(cast.r#type.get()));
                    crate::compat::cpp_try!(self.expression(cast.operand.get().expect("operand")));
                    self.close();
                }
                ExprKind::Sizeof => {
                    let size = expr.cast::<SizeofExpr>().get();
                    crate::compat::cpp_try!(self.open(b"sizeof-expression", b""));
                    if !size.r#type.is_null() {
                        crate::compat::cpp_try!(self.type_id(size.r#type.get()));
                    } else {
                        crate::compat::cpp_try!(
                            self.expression(size.operand.get().expect("operand"))
                        );
                    }
                    self.close();
                }
                ExprKind::SizeofPack => {
                    let pack = expr.cast::<SizeofPackExpr>().get().pack.get();
                    crate::compat::cpp_try!(self.line(
                        b"sizeof-pack-expression",
                        crate::compat::cpp_try!(Spelling_identifier(pack)).as_bytes(),
                    ));
                }
                ExprKind::TypeTrait => {
                    let tr = expr.cast::<TypeTraitExpr>().get();
                    crate::compat::cpp_try!(self.open(
                        b"type-trait-expression",
                        crate::compat::cpp_try!(TokenText(tr.keyword)).as_bytes(),
                    ));
                    if !tr.r#type.is_null() {
                        crate::compat::cpp_try!(self.type_id(tr.r#type.get()));
                    } else {
                        crate::compat::cpp_try!(
                            self.expression(tr.operand.get().expect("operand"))
                        );
                    }
                    self.close();
                }
                ExprKind::New => {
                    let allocation = expr.cast::<NewExpr>().get();
                    crate::compat::cpp_try!(self.open(b"new-expression", b""));
                    if allocation.global {
                        crate::compat::cpp_try!(self.line(b"global-scope", b""));
                    }
                    if allocation.has_placement {
                        let mut text = crate::compat::cpp_try!(ByteString::from_bytes(b"("));
                        crate::compat::cpp_try!(
                            SyntaxRenderer::new(&mut text)
                                .expression_list(allocation.placement.iter())
                        );
                        crate::compat::cpp_try!(text.append(b")"));
                        crate::compat::cpp_try!(self.open(b"placement", text.as_bytes()));
                        crate::compat::cpp_try!(
                            self.expression_list(
                                b"paren-argument-list",
                                allocation.placement.iter()
                            )
                        );
                        self.close();
                    }
                    crate::compat::cpp_try!(self.type_id(allocation.r#type.get()));
                    if !allocation.initializer.is_null() {
                        crate::compat::cpp_try!(self.initializer(allocation.initializer.get()));
                    }
                    self.close();
                }
                ExprKind::Delete => {
                    let deallocation = expr.cast::<DeleteExpr>().get();
                    crate::compat::cpp_try!(self.open(b"delete-expression", b""));
                    if deallocation.global {
                        crate::compat::cpp_try!(self.line(b"global-scope", b""));
                    }
                    if deallocation.array {
                        crate::compat::cpp_try!(self.line(b"array-delete", b""));
                    }
                    crate::compat::cpp_try!(
                        self.expression(deallocation.operand.get().expect("operand"))
                    );
                    self.close();
                }
                ExprKind::Lambda => crate::compat::cpp_try!(self.lambda(expr.cast())),
                ExprKind::BracedInit => crate::compat::cpp_try!(self.expression_list(
                    b"braced-init-list",
                    expr.cast::<BracedInitList>().get().elements.iter()
                )),
                ExprKind::PackExpansion => {
                    crate::compat::cpp_try!(self.open(b"pack-expansion-expression", b""));
                    crate::compat::cpp_try!(
                        self.expression(
                            expr.cast::<PackExpansionExpr>()
                                .get()
                                .pattern
                                .get()
                                .expect("pattern")
                        )
                    );
                    self.close();
                }
                ExprKind::Fold => {
                    let fold = expr.cast::<FoldExpr>().get();
                    crate::compat::cpp_try!(self.open(b"fold-expression", b""));
                    crate::compat::cpp_try!(self.expression(fold.pattern.get().expect("pattern")));
                    if let Some(init) = fold.init.get() {
                        crate::compat::cpp_try!(self.expression(init));
                    }
                    self.close();
                }
                ExprKind::Coroutine => {
                    let operation = expr.cast::<CoroutineExpr>().get();
                    crate::compat::cpp_try!(self.open(
                        b"coroutine-operation",
                        TokenKindSpelling(operation.operation).to_bytes()
                    ));
                    if let Some(operand) = operation.operand.get() {
                        crate::compat::cpp_try!(self.expression(operand));
                    }
                    self.close();
                }
                ExprKind::Throw => {
                    crate::compat::cpp_try!(self.open(b"throw-expression", b""));
                    if let Some(operand) = expr.cast::<ThrowExpr>().get().operand.get() {
                        crate::compat::cpp_try!(self.expression(operand));
                    }
                    self.close();
                }
                ExprKind::Statement => {
                    crate::compat::cpp_try!(self.open(b"statement-expression", b""));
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
                    self.close();
                }
                ExprKind::BuiltinTrait => {
                    let tr = expr.cast::<BuiltinTraitExpr>().get();
                    {
                        let text = crate::compat::cpp_try!(ByteString::from_bytes(
                            GnuTraitName(tr.r#trait).to_bytes(),
                        ));
                        crate::compat::cpp_try!(
                            self.open(b"builtin-trait-expression", text.as_bytes())
                        );
                    }
                    for ty in tr.types.iter() {
                        crate::compat::cpp_try!(self.type_id(ty.get()));
                    }
                    if let Some(operand) = tr.operand.get() {
                        crate::compat::cpp_try!(self.expression(operand));
                    }
                    self.close();
                }
                ExprKind::Binary
                | ExprKind::Assign
                | ExprKind::Postfix
                | ExprKind::Call
                | ExprKind::Subscript
                | ExprKind::Member => {}
                _ => {}
            }
        }
        Ok(())
    }

    fn print_cast_operand(&mut self, expr: Node<'ast, Expr>) -> Result<(), StringError> {
        let cast = expr.cast::<FunctionalCastExpr>().get();
        let keywords =
            cast.r#type.len() == 1 && cast.r#type.as_slice()[0].kind == DeclSpecKind::Keyword;
        crate::compat::cpp_try!(self.open(b"call-expression", b""));
        let mut ty = ByteString::new();
        let mut renderer = SyntaxRenderer::new(&mut ty);
        for specifier in cast.r#type.iter() {
            if renderer
                .out_
                .as_bytes()
                .last()
                .is_some_and(|last| *last != b' ')
            {
                crate::compat::cpp_try!(renderer.out_.push_back(b' '));
            }
            if specifier.kind == DeclSpecKind::Keyword {
                crate::compat::cpp_try!(
                    renderer
                        .out_
                        .append(TokenKindSpelling(specifier.keyword).to_bytes())
                );
            } else if specifier.kind == DeclSpecKind::Name {
                let name = specifier.name().expect("name");
                crate::compat::cpp_try!(renderer.name(name, false));
            } else {
                crate::compat::cpp_try!(renderer.specifier(specifier));
            }
        }
        if ty.as_bytes().last() == Some(&b' ') {
            ty.erase_suffix(ty.len() - 1);
        }
        crate::compat::cpp_try!(self.line(b"id-expression", ty.as_bytes()));
        if let Some(braced) = cast.braced.get() {
            crate::compat::cpp_try!(self.expression(braced.upcast()));
        } else {
            crate::compat::cpp_try!(self.expression_list(
                if keywords {
                    b"paren-argument-list"
                } else {
                    b"argument-list"
                },
                cast.arguments.iter(),
            ));
        }
        self.close();

        Ok(())
    }

    fn print_selection_operand(&mut self, expr: Node<'ast, Expr>) -> Result<(), StringError> {
        if expr.cast::<SelectionExpr>().selection == SelectionKind::Choose {
            let choice = expr.cast::<SelectionExpr>().cast::<ChooseExpr>().get();
            crate::compat::cpp_try!(self.open(b"choose-expression", b""));
            crate::compat::cpp_try!(self.expression(choice.base_.control.get().expect("control")));
            crate::compat::cpp_try!(self.expression(choice.then_expr.get().expect("then_expr")));
            crate::compat::cpp_try!(self.expression(choice.else_expr.get().expect("else_expr")));
            self.close();
        } else {
            let generic = expr.cast::<SelectionExpr>().cast::<GenericExpr>().get();
            crate::compat::cpp_try!(self.open(b"generic-selection", b""));
            crate::compat::cpp_try!(self.expression(generic.base_.control.get().expect("control")));
            for association in generic.associations.iter() {
                crate::compat::cpp_try!(self.open(b"generic-association", b""));
                if !association.r#type.is_null() {
                    crate::compat::cpp_try!(self.type_id(association.r#type.get()));
                } else {
                    crate::compat::cpp_try!(self.line(b"default", b""));
                }
                crate::compat::cpp_try!(
                    self.expression(association.expression.get().expect("expression"))
                );
                self.close();
            }
            self.close();
        }

        Ok(())
    }

    fn print_requires_operand(&mut self, expr: Node<'ast, Expr>) -> Result<(), StringError> {
        let required = expr.cast::<RequiresExpr>().get();
        crate::compat::cpp_try!(self.open(b"requires-expression", b""));
        if !required.parameters.is_null() {
            crate::compat::cpp_try!(self.parameter_clause(required.parameters.get()));
        }
        for requirement in required.requirements.iter() {
            let kind: &[u8] = if requirement.kind == RequirementKind::Type {
                b"type-requirement"
            } else if requirement.kind == RequirementKind::Nested {
                b"nested-requirement"
            } else if requirement.kind == RequirementKind::Compound {
                b"compound-requirement"
            } else {
                b"simple-requirement"
            };
            crate::compat::cpp_try!(self.open(kind, b""));
            if let Some(ty) = requirement.r#type.get() {
                crate::compat::cpp_try!(self.type_id(Some(ty)));
            }
            if let Some(expression) = requirement.expression.get() {
                crate::compat::cpp_try!(self.expression(expression));
            }
            if requirement.is_noexcept {
                crate::compat::cpp_try!(self.line(b"noexcept", b""));
            }
            if let Some(return_constraint) = requirement.return_constraint.get() {
                let text = RenderName(return_constraint);
                crate::compat::cpp_try!(self.line(
                    b"return-constraint",
                    crate::compat::cpp_try!(text).as_bytes()
                ));
            }
            self.close();
        }
        self.close();

        Ok(())
    }
}
pub fn PrintTranslationUnit(
    unit: super::ast_record_contracts::ParsedTree<'_>,
    out: &mut dyn OutputStream,
) -> Result<(), StringError> {
    // The temporary dumper flushes at scope exit on success and on Result error.
    AstDumper::new(out).unit(unit.as_node())
}
