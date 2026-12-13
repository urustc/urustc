// The staged functions of parser.cpp (parser_unit.rs, item E) over a real
// parser, with a test grammar for their callees: the deferred bodies of a
// queue suffix, the deferred lambdas a kept region's commit parses, a
// body deferred over real tokens and replayed, a handler sequence, and
// declaration sequences and the translation unit over real tokens.
// Run under Miri in both borrow models.
use super::super::ast_declarations_h::{FunctionBody, FunctionDecl};
use super::super::ast_expressions_h::LambdaExpr;
use super::super::ast_h::{
    Attribute, BracedInitList, CompoundStmt, Decl, DeclKind, Expr, ExprKind, Handler, IdExpr, Name,
    NameComponentKind, ParameterClause, StmtKind, TypeId,
};
use super::super::ast_names_h::NameComponent;
use super::super::identifier_table_h::Identifier;
use super::super::name_scopes_h::ScopeRef;
use super::super::parser_constraints::ConstraintDeps;
use super::super::parser_h::{
    DeclContext, DeclaratorMode, NameInfo, NameMode, Parser, TypeIdContext,
};
use super::super::parser_names::NameDeps;
use super::super::parser_state_h::{AngleFence, ParserFailure, TemplateListKey};
use super::super::parser_unit::UnitDeps;
use super::super::pp_token_h::{PPTokenHead, PPTokenKind, StablePPToken};
use super::super::token_kind_h::TokenKind;
use super::k3_scope_attack_tests::{with_parser, with_parser_tokens};
use super::{
    CommitDeps, LambdaQueue, Ps, QueueMark, QueuedBody, ReadingLambdas, Staged, StagedParser,
};
use crate::compat::node::{DraftVal, LateRecord, Node, RefNode};
use crate::compat::scratch_list_h::NodeFrame;
use crate::compat::stage::{LiftNode, Spec, Speculated};
use std::cell::RefCell;
use std::ptr;

/// The grammar the staged functions call: a function body that notes
/// what it was given, a lambda body that parses nothing, nothing else.
struct TestGrammar;
type S<'a> = Staged<'a, (), TestGrammar>;
type Failure = ParserFailure<()>;

thread_local! {
    /// Each compound statement read: its new_scope argument, the angle
    /// and pending-template cells inside.
    static BODIES: RefCell<Vec<(bool, bool, bool)>> = const { RefCell::new(Vec::new()) };
}

impl<'a> CommitDeps<'a, ()> for TestGrammar {
    fn parse_deferred_lambdas<'s>(
        this: Ps<'_, 's, 'a, ()>,
        from: QueueMark<'s, LambdaQueue>,
    ) -> Result<(), Failure> {
        S::parse_deferred_lambdas(this, from)
    }
    fn parse_deferred_reading_lambdas<'s>(
        this: Ps<'_, 's, 'a, ()>,
        from: QueueMark<'s, ReadingLambdas>,
    ) -> Result<(), Failure> {
        S::parse_deferred_reading_lambdas(this, from)
    }
}

impl<'a> NameDeps<'a, ()> for TestGrammar {
    fn parse_gnu_decltype_operand<'s>(
        _: Ps<'_, 's, 'a, ()>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        unreachable!()
    }
    fn parse_type_id<'s>(
        _: Ps<'_, 's, 'a, ()>,
        _: DeclaratorMode,
        _: bool,
        _: TypeIdContext,
    ) -> Result<Option<RefNode<'s, TypeId>>, Failure> {
        unreachable!()
    }
    fn parse_type_id_from_name<'s>(
        _: Ps<'_, 's, 'a, ()>,
        _: RefNode<'s, Name>,
        _: &NameInfo<'a>,
        _: u32,
    ) -> Result<Option<RefNode<'s, TypeId>>, Failure> {
        unreachable!()
    }
    fn primary_from_name<'s>(
        _: Ps<'_, 's, 'a, ()>,
        _: RefNode<'s, Name>,
        _: &mut NameInfo<'a>,
        _: u32,
        _: bool,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        unreachable!()
    }
    fn continue_assignment_expression<'s>(
        _: Ps<'_, 's, 'a, ()>,
        _: Node<'s, Expr>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        unreachable!()
    }
    fn parse_assignment_expression<'s>(
        _: Ps<'_, 's, 'a, ()>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        unreachable!()
    }
    /// `*` is an expression located at its token position.
    fn parse_expression<'s>(
        mut this: Ps<'_, 's, 'a, ()>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        let location = this.st().tokens().position();
        if !this.st().accept(TokenKind::OP_STAR)? {
            return Ok(None);
        }
        Ok(Some(
            S::node::<IdExpr>(&this, ExprKind::Id, location)?
                .publish()
                .upcast(),
        ))
    }
}

impl<'a> ConstraintDeps<'a, ()> for TestGrammar {
    /// `&` is a type name located at its token position; each name
    /// read counts one pack mention.
    fn parse_name<'s>(
        mut this: Ps<'_, 's, 'a, ()>,
        mode: NameMode,
        _: &mut NameInfo<'a>,
    ) -> Result<Option<RefNode<'s, Name>>, Failure> {
        assert!(mode == NameMode::Type);
        let mentions = this.st().pack_mentions_.get();
        this.st().pack_mentions_.set(mentions + 1);
        let location = this.st().tokens().position();
        if !this.st().accept(TokenKind::OP_AMP)? {
            return Ok(None);
        }
        let mut name = S::draft::<Name>(&this)?;
        name.set(|n| &n.location, location);
        Ok(Some(name.publish_ref()))
    }
    fn parse_primary_expression<'s>(
        _: Ps<'_, 's, 'a, ()>,
    ) -> Result<Option<Node<'s, Expr>>, Failure> {
        unreachable!()
    }
    fn parse_binary<'s>(_: Ps<'_, 's, 'a, ()>, _: i32) -> Result<Option<Node<'s, Expr>>, Failure> {
        unreachable!()
    }
    fn parse_parameter_clause<'s>(
        _: Ps<'_, 's, 'a, ()>,
        _: Option<ScopeRef<'a>>,
        _: bool,
    ) -> Result<Option<RefNode<'s, ParameterClause>>, Failure> {
        unreachable!()
    }
}

impl<'a> UnitDeps<'a, ()> for TestGrammar {
    fn parse_lambda_body<'s>(
        this: Ps<'_, 's, 'a, ()>,
    ) -> Result<Option<Node<'s, CompoundStmt>>, Failure> {
        Ok(Some(
            S::node::<CompoundStmt>(&this, StmtKind::Compound, 77)?.publish(),
        ))
    }
    /// A compound statement: a balanced `{ ... }`, or nothing at the end
    /// of a run (a replayed body that was skipped); anything else is
    /// none. Located at 999 plus the count of statements recorded; sets
    /// the body-syntax cell to 3 and reserves `__builtin_r`, as a body
    /// that calls an unknown builtin does.
    fn parse_compound_statement<'s>(
        mut this: Ps<'_, 's, 'a, ()>,
        new_scope: bool,
    ) -> Result<Option<Node<'s, CompoundStmt>>, Failure> {
        if this.st().tokens().at(TokenKind::OP_LBRACE, 0)? {
            if !this.st().skip_balanced()? {
                return Ok(None);
            }
        } else if !this.st().tok(0)?.is_end() {
            this.st().fail()?;
            return Ok(None);
        }
        let record = (
            new_scope,
            this.st().angle_.get(),
            this.st().pending_template_.get(),
        );
        let count = BODIES.with(|b| {
            let mut b = b.borrow_mut();
            b.push(record);
            b.len() as u32
        });
        this.st().function_body_syntax_.set(3);
        let reserved = this.st().intern_bytes(b"__builtin_r")?;
        this.host().reserved_call_.set(Some(reserved));
        Ok(Some(
            S::node::<CompoundStmt>(&this, StmtKind::Compound, 999 + count)?.publish(),
        ))
    }
    /// `catch ;` is a handler (its body a compound statement at 77);
    /// `catch` and anything else is not.
    fn parse_handler<'s>(
        mut this: Ps<'_, 's, 'a, ()>,
        handler: &mut DraftVal<'s, Handler>,
    ) -> Result<bool, Failure> {
        this.st().next();
        if !this.st().accept(TokenKind::OP_SEMICOLON)? {
            return Ok(false);
        }
        let body = S::node::<CompoundStmt>(&this, StmtKind::Compound, 77)?.publish();
        handler.set_child(|h| &h.body, Some(body));
        Ok(true)
    }
    /// `;` is an empty declaration located at its token position plus
    /// the context's value times 100; anything else is no declaration.
    fn parse_declaration<'s>(
        mut this: Ps<'_, 's, 'a, ()>,
        context: DeclContext,
        leading: Option<RefNode<'s, Attribute>>,
    ) -> Result<Option<Node<'s, Decl>>, Failure> {
        assert!(leading.is_none());
        if !this.st().at(TokenKind::OP_SEMICOLON, 0)? {
            return Ok(None);
        }
        let location = this.st().tokens().position() + u32::from(context.0) * 100;
        this.st().next();
        Ok(Some(
            S::node::<Decl>(&this, DeclKind::Empty, location)?.publish_bare(),
        ))
    }
    /// `{ }` is a braced list located at its `{`.
    fn parse_braced_init_list<'s>(
        mut this: Ps<'_, 's, 'a, ()>,
    ) -> Result<Option<Node<'s, BracedInitList>>, Failure> {
        let location = this.st().tokens().position();
        if !this.st().accept(TokenKind::OP_LBRACE)? || !this.st().accept(TokenKind::OP_RBRACE)? {
            return Ok(None);
        }
        Ok(Some(
            S::node::<BracedInitList>(&this, ExprKind::BracedInit, location)?.publish(),
        ))
    }
    /// Expressions separated by commas up to `close`.
    fn parse_expression_list<'s>(
        mut this: Ps<'_, 's, 'a, ()>,
        list: &mut NodeFrame<'_, 's, Expr>,
        close: TokenKind,
    ) -> Result<bool, Failure> {
        if this.st().accept(close)? {
            return Ok(true);
        }
        loop {
            let Some(expression) = Self::parse_expression(this.rb())? else {
                return Ok(false);
            };
            list.push(Some(expression))?;
            if !this.st().accept(TokenKind::OP_COMMA)? {
                return this.st().expect(close);
            }
        }
    }
}

/// An operator token (the lexer's punctuator code is the kind plus one).
fn op(kind: TokenKind, text: &'static [u8]) -> StablePPToken<'static> {
    token(PPTokenKind::PreprocessingOpOrPunc, kind.0 + 1, text)
}

fn token(kind: PPTokenKind, punctuator: u8, text: &'static [u8]) -> StablePPToken<'static> {
    StablePPToken::new(
        PPTokenHead {
            kind,
            flags: 0,
            punctuator,
            spelling_flags: 0,
            begin: 0,
            end: 0,
        },
        text,
        None,
        0,
        0,
    )
}

/// A keyword: an identifier token without a table entry, classified by
/// its spelling.
fn keyword(text: &'static [u8]) -> StablePPToken<'static> {
    token(PPTokenKind::Identifier, 0, text)
}

/// A declaration whose body is queued with an empty run (C++ make,
/// defer_function_body).
fn defer<'s>(p: &mut Ps<'_, 's, '_, ()>, location: u32) -> Node<'s, FunctionDecl> {
    let (decl, body) = S::node::<FunctionDecl>(p, DeclKind::Function, location)
        .unwrap()
        .publish_late(|d| &d.body);
    let run = S::capture_run(p, |_| Ok(true)).unwrap().unwrap();
    let scope = p.st().scopes().current();
    S::defer_body(
        p,
        QueuedBody::new(body, run, scope, location.is_multiple_of(2)),
    )
    .unwrap();
    decl
}

/// The location of the compound statement a function body holds.
fn body_location(decl: Node<'_, FunctionDecl>) -> Option<u32> {
    decl.get().body.body.get().map(|b| b.base_.location)
}

#[test]
fn staged_deferred_bodies_parse_their_suffix_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let outer = S::deferred_mark(&p);
        let a = defer(&mut p, 10);
        let first = S::deferred_mark(&p);
        let b = defer(&mut p, 11);
        let c = defer(&mut p, 12);
        p.st().angle_.set(true);
        #[cfg(not(feature = "telemetry-off"))]
        let count = p.st().deferred_count_.get();
        BODIES.with(|bodies| bodies.borrow_mut().clear());
        assert!(S::parse_deferred_bodies(p.rb(), first).unwrap());
        let parsed = BODIES.with(|bodies| bodies.borrow_mut().split_off(0));
        assert_eq!(parsed, [(true, false, false), (true, false, false)]);
        assert_eq!(
            [body_location(a), body_location(b), body_location(c)],
            [None, Some(1000), Some(1001)]
        );
        assert!(p.st().angle_.get());
        assert_eq!(S::deferred_len(&p), 1);
        #[cfg(not(feature = "telemetry-off"))]
        assert_eq!(p.st().deferred_count_.get(), count + 2);
        assert!(S::parse_deferred_bodies(p.rb(), outer).unwrap());
        let parsed = BODIES.with(|bodies| bodies.borrow_mut().split_off(0));
        assert_eq!(parsed, [(true, false, false)]);
        assert_eq!(body_location(a), Some(1000));
        assert_eq!(S::deferred_len(&p), 0);
    });
}

#[test]
fn staged_deferred_lambdas_fill_at_commit_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        #[cfg(not(feature = "telemetry-off"))]
        let count = p.st().deferred_lambdas_.get();
        let kept = S::tentative::<LiftNode<LambdaExpr>, ()>(p.rb(), |mut q, _| {
            let start = S::lambda_start(&q);
            let (lambda, late) =
                S::node::<LambdaExpr>(&q, ExprKind::Lambda, 5)?.publish_late(|l| l);
            let scope = q.st().scopes().current();
            S::defer_lambda(&q, start, late, scope)?;
            assert!(lambda.body.is_null());
            Ok(Speculated::Kept(lambda))
        })
        .unwrap();
        let lambda = kept.kept().unwrap();
        assert_eq!(lambda.body.get().unwrap().base_.location, 77);
        assert_eq!(p.queue_len(|f| &f.4), 0);
        #[cfg(not(feature = "telemetry-off"))]
        assert_eq!(p.st().deferred_lambdas_.get(), count + 1);
    });
}

#[test]
fn staged_deferred_function_body_is_captured_and_replayed_pass_miri() {
    let tokens = [
        op(TokenKind::OP_LBRACE, b"{"),
        op(TokenKind::OP_SEMICOLON, b";"),
        op(TokenKind::OP_RBRACE, b"}"),
        op(TokenKind::OP_SEMICOLON, b";"),
    ];
    with_parser_tokens(&tokens, |parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        #[cfg(not(feature = "telemetry-off"))]
        let deferred_tokens = p.st().deferred_tokens_.get();
        let first = S::deferred_mark(&p);
        assert!(S::at_function_body_start(p.rb(), false).unwrap());
        let (decl, body) = S::node::<FunctionDecl>(&p, DeclKind::Function, 9)
            .unwrap()
            .publish_late(|d| &d.body);
        let stale = S::node::<CompoundStmt>(&p, StmtKind::Compound, 1)
            .unwrap()
            .publish();
        body.fill_child(|b| &b.body, Some(stale));
        let scope = p.st().scopes().current();
        assert!(S::defer_function_body(p.rb(), body, true, scope).unwrap());
        // Queued with its late members cleared; the stream is past the body.
        assert!(decl.get().body.body.is_null());
        assert_eq!(S::deferred_len(&p), 1);
        #[cfg(not(feature = "telemetry-off"))]
        assert_eq!(p.st().deferred_tokens_.get(), deferred_tokens + 3);
        assert!(p.st().at(TokenKind::OP_SEMICOLON, 0).unwrap());
        BODIES.with(|bodies| bodies.borrow_mut().clear());
        assert!(S::parse_deferred_bodies(p.rb(), first).unwrap());
        let parsed = BODIES.with(|bodies| bodies.borrow_mut().split_off(0));
        assert_eq!(parsed, [(true, false, false)]);
        assert_eq!(body_location(decl), Some(1000));
        assert_eq!(S::deferred_len(&p), 0);
        assert!(p.st().at(TokenKind::OP_SEMICOLON, 0).unwrap());
    });
}

#[test]
fn staged_function_body_that_does_not_skip_is_not_queued_pass_miri() {
    let tokens = [
        op(TokenKind::OP_LBRACE, b"{"),
        op(TokenKind::OP_SEMICOLON, b";"),
    ];
    with_parser_tokens(&tokens, |parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        #[cfg(not(feature = "telemetry-off"))]
        let deferred_tokens = p.st().deferred_tokens_.get();
        let (decl, body) = S::node::<FunctionDecl>(&p, DeclKind::Function, 9)
            .unwrap()
            .publish_late(|d| &d.body);
        let stale = S::node::<CompoundStmt>(&p, StmtKind::Compound, 1)
            .unwrap()
            .publish();
        body.fill_child(|b| &b.body, Some(stale));
        let scope = p.st().scopes().current();
        assert!(!S::defer_function_body(p.rb(), body, false, scope).unwrap());
        // Nothing queued or counted, and the record is untouched.
        assert_eq!(S::deferred_len(&p), 0);
        #[cfg(not(feature = "telemetry-off"))]
        assert_eq!(p.st().deferred_tokens_.get(), deferred_tokens);
        assert_eq!(decl.get().body.body.get().unwrap().base_.location, 1);
    });
}

#[test]
fn staged_handlers_push_each_handler_pass_miri() {
    let tokens = [
        keyword(b"catch"),
        op(TokenKind::OP_SEMICOLON, b";"),
        keyword(b"catch"),
        op(TokenKind::OP_SEMICOLON, b";"),
        op(TokenKind::OP_SEMICOLON, b";"),
        keyword(b"catch"),
        keyword(b"catch"),
    ];
    with_parser_tokens(&tokens, |parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let handlers = p.cells().handlers_.with_records(|frame| {
            assert!(S::parse_handlers(p.rb(), frame).unwrap());
            frame.take(&mut p.arena()).unwrap()
        });
        assert_eq!(handlers.len(), 2);
        for handler in handlers.as_slice() {
            assert_eq!(handler.body.get().unwrap().base_.location, 77);
        }
        // Not at `catch`: no handler-seq.
        let none = p.cells().handlers_.with_records(|frame| {
            assert!(!S::parse_handlers(p.rb(), frame).unwrap());
            frame.size()
        });
        assert_eq!(none, 0);
        p.st().next();
        // A handler that does not parse ends the sequence, unpushed.
        let failed = p.cells().handlers_.with_records(|frame| {
            assert!(!S::parse_handlers(p.rb(), frame).unwrap());
            frame.size()
        });
        assert_eq!(failed, 0);
    });
}

/// The template-list and angle caches, one entry each.
fn fill_caches(p: &mut Ps<'_, '_, '_, ()>) {
    let key = TemplateListKey {
        position: 1,
        environment: 2,
        scope: 3,
        context: 4,
    };
    p.st().failed_template_lists_.push(key).unwrap();
    let fence = AngleFence {
        begin: 1,
        end: 2,
        found: true,
    };
    p.st().angle_fences_.push(fence).unwrap();
}

fn locations(list: &NodeFrame<'_, '_, Decl>) -> Vec<u32> {
    (0..list.size())
        .map(|i| list.get(i).unwrap().location)
        .collect()
}

#[test]
fn staged_declaration_seq_stops_at_brace_end_or_no_declaration_pass_miri() {
    let tokens = [
        op(TokenKind::OP_SEMICOLON, b";"),
        op(TokenKind::OP_SEMICOLON, b";"),
        op(TokenKind::OP_RBRACE, b"}"),
        op(TokenKind::OP_SEMICOLON, b";"),
        keyword(b"x"),
        op(TokenKind::OP_SEMICOLON, b";"),
    ];
    with_parser_tokens(&tokens, |parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        fill_caches(&mut p);
        // To the closing brace, which stays; the caches are cleared.
        let seq = p.cells().decls_.with_nodes(|list| {
            assert!(S::parse_declaration_seq(p.rb(), list, true, DeclContext::Class).unwrap());
            locations(list)
        });
        assert_eq!(seq, [100, 101]);
        assert!(p.st().failed_template_lists_.is_empty());
        assert!(p.st().angle_fences_.is_empty());
        assert!(p.st().at(TokenKind::OP_RBRACE, 0).unwrap());
        p.st().next();
        // A token that is no declaration ends the sequence, unpushed.
        let seq = p.cells().decls_.with_nodes(|list| {
            let parsed = S::parse_declaration_seq(p.rb(), list, false, DeclContext::Namespace);
            assert!(!parsed.unwrap());
            locations(list)
        });
        assert_eq!(seq, [3]);
        p.st().next();
        // The end of file before a closing brace fails at the end.
        let seq = p.cells().decls_.with_nodes(|list| {
            assert!(!S::parse_declaration_seq(p.rb(), list, true, DeclContext::Class).unwrap());
            locations(list)
        });
        assert_eq!(seq, [105]);
        assert!(p.st().tok(0).unwrap().is_end());
    });
}

#[test]
fn staged_translation_unit_takes_the_sequence_to_the_end_pass_miri() {
    let tokens = [
        op(TokenKind::OP_SEMICOLON, b";"),
        op(TokenKind::OP_SEMICOLON, b";"),
        op(TokenKind::OP_SEMICOLON, b";"),
    ];
    with_parser_tokens(&tokens, |parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        fill_caches(&mut p);
        p.st().assembly_environment_.set(5);
        p.st().has_inline_assembly_.set(true);
        p.st().stack_base_.set(0);
        let unit = S::parse_translation_unit(p.rb()).unwrap().unwrap();
        assert_ne!(p.st().stack_base_.get(), 0);
        assert_eq!(unit.assembly_declarations, 5);
        assert!(unit.has_inline_assembly);
        let declarations: Vec<u32> = unit
            .declarations
            .as_slice()
            .iter()
            .map(|d| d.get().unwrap().location)
            .collect();
        assert_eq!(declarations, [0, 1, 2]);
        assert!(p.st().failed_template_lists_.is_empty());
        assert_eq!(p.cells().decls_.len(), 0);
    });
}

#[test]
fn table_identifier_is_the_tables_own_entry_pass_miri() {
    with_parser(|parser, name| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        assert!(std::ptr::eq(p.st().table_identifier(name), name));
        let mut named = DraftVal::<NameComponent>::zeroed();
        named.set_tagged_a(|c| &c.head, Some(name));
        let components = p
            .arena()
            .copy_drafts([named, DraftVal::<NameComponent>::zeroed()])
            .unwrap();
        let components = components.as_slice();
        let found = p.st().component_identifier(&components[0]).unwrap();
        assert!(std::ptr::eq(found, name));
        assert!(p.st().component_identifier(&components[1]).is_none());
    });
}

#[test]
#[should_panic(expected = "required value absent")]
fn table_identifier_stops_for_an_identifier_from_elsewhere_pass_miri() {
    let foreign = Identifier::from_static(c"k3name", 6, 0, 0, 0);
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        p.st().table_identifier(&foreign);
    });
}

#[test]
fn staged_ctor_initializer_reads_each_member_form_pass_miri() {
    let tokens = [
        op(TokenKind::OP_COLON, b":"),
        op(TokenKind::OP_AMP, b"&"),
        op(TokenKind::OP_LPAREN, b"("),
        op(TokenKind::OP_STAR, b"*"),
        op(TokenKind::OP_COMMA, b","),
        op(TokenKind::OP_STAR, b"*"),
        op(TokenKind::OP_RPAREN, b")"),
        op(TokenKind::OP_COMMA, b","),
        keyword(b"decltype"),
        op(TokenKind::OP_LPAREN, b"("),
        op(TokenKind::OP_STAR, b"*"),
        op(TokenKind::OP_RPAREN, b")"),
        op(TokenKind::OP_LBRACE, b"{"),
        op(TokenKind::OP_RBRACE, b"}"),
        op(TokenKind::OP_COMMA, b","),
        op(TokenKind::OP_AMP, b"&"),
        op(TokenKind::OP_LPAREN, b"("),
        op(TokenKind::OP_RPAREN, b")"),
        op(TokenKind::OP_DOTS, b"..."),
        op(TokenKind::OP_SEMICOLON, b";"),
    ];
    with_parser_tokens(&tokens, |parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        p.st().pack_mentions_.set(7);
        let initializer = S::parse_ctor_initializer(p.rb()).unwrap().unwrap();
        let members = initializer.initializers.as_slice();
        assert_eq!(members.len(), 3);
        // `& (*, *)`: a name and two arguments.
        assert_eq!(members[0].name.get().unwrap().location, 1);
        assert!(!members[0].braced && !members[0].pack);
        let arguments: Vec<u32> = members[0]
            .arguments
            .as_slice()
            .iter()
            .map(|a| a.get().unwrap().location)
            .collect();
        assert_eq!(arguments, [3, 5]);
        // `decltype (*) {}`: one decltype component, a braced list.
        let name = members[1].name.get().unwrap();
        assert_eq!(name.components.as_slice().len(), 1);
        let component = &name.components.as_slice()[0];
        assert!(component.kind == NameComponentKind::Decltype);
        assert_eq!(component.decltype_operand().unwrap().location, 10);
        assert!(members[1].braced);
        assert_eq!(members[1].list.get().unwrap().base_.location, 12);
        // `& () ...`: no arguments, a pack, its name's mention undone.
        assert_eq!(members[2].name.get().unwrap().location, 15);
        assert!(members[2].pack && members[2].arguments.as_slice().is_empty());
        assert_eq!(p.st().pack_mentions_.get(), 8);
        assert!(p.st().at(TokenKind::OP_SEMICOLON, 0).unwrap());
        assert_eq!(p.cells().mem_inits_.len(), 0);
        assert_eq!(p.cells().exprs_.len(), 0);
    });
}

#[test]
fn staged_function_body_fills_initializer_body_and_try_block_pass_miri() {
    // `try : & () { } catch ;`, then a body that ends at a `:` it may not
    // read as a ctor-initializer.
    let tokens = [
        keyword(b"try"),
        op(TokenKind::OP_COLON, b":"),
        op(TokenKind::OP_AMP, b"&"),
        op(TokenKind::OP_LPAREN, b"("),
        op(TokenKind::OP_RPAREN, b")"),
        op(TokenKind::OP_LBRACE, b"{"),
        op(TokenKind::OP_RBRACE, b"}"),
        keyword(b"catch"),
        op(TokenKind::OP_SEMICOLON, b";"),
        op(TokenKind::OP_COLON, b":"),
    ];
    with_parser_tokens(&tokens, |parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let outer = p.st().intern_bytes(b"__builtin_outer").unwrap();
        p.host().reserved_call_.set(Some(outer));
        p.st().pending_template_.set(true);
        p.st().function_body_syntax_.set(9);
        let (decl, body) = S::node::<FunctionDecl>(&p, DeclKind::Function, 4)
            .unwrap()
            .publish_late(|d| &d.body);
        BODIES.with(|bodies| bodies.borrow_mut().clear());
        assert!(S::parse_function_body(p.rb(), &body, true).unwrap());
        let parsed = BODIES.with(|bodies| bodies.borrow_mut().split_off(0));
        assert_eq!(parsed, [(true, false, false)]);
        let record = &decl.get().body;
        let initializer = record.ctor_initializer.get().unwrap();
        assert_eq!(initializer.initializers.as_slice().len(), 1);
        let compound = record.body.get().unwrap();
        assert_eq!(compound.base_.location, 1000);
        assert_eq!(compound.base_.function_body_syntax.get(), 3);
        let statement = record.try_block.get().unwrap();
        assert!(statement.base_.kind == StmtKind::Try);
        assert_eq!(statement.base_.location, 1000);
        assert_eq!(statement.body.get().unwrap().base_.location, 1000);
        assert_eq!(statement.handlers.as_slice().len(), 1);
        assert_eq!(
            record.reserved_call.get().map(|i| i.spelling_bytes()),
            Some(&b"__builtin_r"[..])
        );
        assert!(std::ptr::eq(p.host().reserved_call_.get().unwrap(), outer));
        assert!(p.st().pending_template_.get());
        assert_eq!(p.st().function_body_syntax_.get(), 9);
        assert_eq!(p.cells().handlers_.len(), 0);
        // A `:` without a ctor-initializer allowed is no compound
        // statement: the body fails, still recording the (cleared) slot.
        let (decl, body) = S::node::<FunctionDecl>(&p, DeclKind::Function, 5)
            .unwrap()
            .publish_late(|d| &d.body);
        assert!(!S::parse_function_body(p.rb(), &body, false).unwrap());
        let record = &decl.get().body;
        assert!(record.ctor_initializer.is_null() && record.body.is_null());
        assert!(record.try_block.is_null() && record.reserved_call.is_null());
        assert!(std::ptr::eq(p.host().reserved_call_.get().unwrap(), outer));
        assert!(p.st().pending_template_.get());
    });
}

#[test]
fn staged_function_try_block_without_a_handler_fails_pass_miri() {
    let tokens = [
        keyword(b"try"),
        op(TokenKind::OP_LBRACE, b"{"),
        op(TokenKind::OP_RBRACE, b"}"),
        op(TokenKind::OP_SEMICOLON, b";"),
    ];
    with_parser_tokens(&tokens, |parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let (decl, body) = S::node::<FunctionDecl>(&p, DeclKind::Function, 4)
            .unwrap()
            .publish_late(|d| &d.body);
        BODIES.with(|bodies| bodies.borrow_mut().clear());
        assert!(!S::parse_function_body(p.rb(), &body, true).unwrap());
        let record = &decl.get().body;
        // The compound statement is filled before the handlers fail.
        assert_eq!(record.body.get().unwrap().base_.location, 1000);
        assert!(record.try_block.is_null());
        assert!(record.reserved_call.get().is_some());
        assert!(p.host().reserved_call_.get().is_none());
        assert_eq!(p.cells().handlers_.len(), 0);
    });
}

#[test]
fn staged_ctor_initializer_fails_without_its_parts_pass_miri() {
    // No `:`; then a braced list that does not parse.
    let tokens = [
        op(TokenKind::OP_AMP, b"&"),
        op(TokenKind::OP_COLON, b":"),
        op(TokenKind::OP_AMP, b"&"),
        op(TokenKind::OP_LBRACE, b"{"),
        op(TokenKind::OP_SEMICOLON, b";"),
    ];
    with_parser_tokens(&tokens, |parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        assert!(S::parse_ctor_initializer(p.rb()).unwrap().is_none());
        p.st().next();
        assert!(S::parse_ctor_initializer(p.rb()).unwrap().is_none());
        assert_eq!(p.cells().mem_inits_.len(), 0);
    });
}

#[test]
fn staged_translation_unit_without_a_declaration_is_none_pass_miri() {
    let tokens = [op(TokenKind::OP_SEMICOLON, b";"), keyword(b"x")];
    with_parser_tokens(&tokens, |parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        assert!(S::parse_translation_unit(p.rb()).unwrap().is_none());
        assert_eq!(p.cells().decls_.len(), 0);
    });
}
