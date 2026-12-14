//! compat::node over the real expression records: the walks the analyzer
//! makes (strip parentheses, test a keyword literal, visit operands) in safe
//! code, on nodes built the way the analyzer builds them (a zeroed draft of
//! the record, its members set, published as the record its kind names).
//! Run under Miri with Stacked Borrows and Tree Borrows.
use urc_common::compat::arena_h::DiscardArena;
use urc_common::compat::node::Node;
use urc_frontend_cpp::ast_expressions_h::{
    BinaryExpr, Expr, ExprKind, KeywordLiteralExpr, ParenExpr, UnaryExpr,
};
use urc_frontend_cpp::token_kind_h::TokenKind;
use urc_memory::arena_h::Arena;

const LOCATION: u32 = 7;

fn keyword<'a>(arena: &mut DiscardArena<'a>, keyword: TokenKind) -> Node<'a, Expr> {
    let mut node = arena.alloc_zeroed::<KeywordLiteralExpr>().unwrap();
    node.set(|e| &e.base_.kind, ExprKind::KeywordLiteral);
    node.set(|e| &e.base_.location, LOCATION);
    node.set(|e| &e.keyword, keyword);
    node.publish_derived().upcast()
}

fn paren<'a>(arena: &mut DiscardArena<'a>, inner: Node<'a, Expr>) -> Node<'a, Expr> {
    let mut node = arena
        .alloc_derived_with_child::<ParenExpr, _>(|p| &p.inner, inner)
        .unwrap();
    node.sub_mut(|p| &p.base_).set(|e| &e.kind, ExprKind::Paren);
    node.sub_mut(|p| &p.base_).set(|e| &e.location, LOCATION);
    node.publish_derived().upcast()
}

fn unary<'a>(
    arena: &mut DiscardArena<'a>,
    op: TokenKind,
    operand: Option<Node<'a, Expr>>,
) -> Node<'a, Expr> {
    let mut node = arena.alloc_zeroed::<UnaryExpr>().unwrap();
    node.set(|e| &e.base_.kind, ExprKind::Unary);
    node.set(|e| &e.base_.location, LOCATION);
    node.set(|e| &e.op, op);
    node.set_child(|e| &e.operand, operand);
    node.publish_derived().upcast()
}

fn binary<'a>(
    arena: &mut DiscardArena<'a>,
    kind: ExprKind,
    op: TokenKind,
    left: Node<'a, Expr>,
    right: Node<'a, Expr>,
) -> Node<'a, Expr> {
    let mut node = arena.alloc_zeroed::<BinaryExpr>().unwrap();
    node.set(|e| &e.base_.kind, kind);
    node.set(|e| &e.base_.location, LOCATION);
    node.set(|e| &e.op, op);
    node.set_child(|e| &e.left, Some(left));
    node.set_child(|e| &e.right, Some(right));
    node.publish_derived().upcast()
}

// The analyzer's WithoutParentheses, as the pilot writes it.
fn without_parentheses<'a>(mut expr: Node<'a, Expr>) -> Node<'a, Expr> {
    while let Some(paren) = expr.downcast::<ParenExpr>() {
        expr = paren.get().inner.get();
    }
    expr
}

fn is_true(expr: Node<'_, Expr>) -> bool {
    without_parentheses(expr)
        .downcast::<KeywordLiteralExpr>()
        .is_some_and(|literal| literal.keyword == TokenKind::KW_TRUE)
}

fn count(expr: Option<Node<'_, Expr>>) -> u32 {
    let Some(expr) = expr else {
        return 0;
    };
    match expr.kind {
        ExprKind::Paren => 1 + count(Some(expr.cast::<ParenExpr>().inner.get())),
        ExprKind::Unary | ExprKind::Postfix => 1 + count(expr.cast::<UnaryExpr>().operand.get()),
        ExprKind::Binary | ExprKind::Assign => {
            let binary = expr.cast::<BinaryExpr>();
            1 + count(binary.left.get()) + count(binary.right.get())
        }
        _ => 1,
    }
}

#[test]
fn expression_records_walk_through_handles() {
    let mut owner = Arena::new();
    let mut arena = DiscardArena::from_mut(&mut owner);
    let truth = keyword(&mut arena, TokenKind::KW_TRUE);
    let inner = paren(&mut arena, truth);
    let wrapped = paren(&mut arena, inner);
    let falsity = keyword(&mut arena, TokenKind::KW_FALSE);
    let negated = unary(&mut arena, TokenKind::OP_AMP, Some(falsity));
    let lone = unary(&mut arena, TokenKind::OP_STAR, None);
    let assign = binary(
        &mut arena,
        ExprKind::Assign,
        TokenKind::OP_ASS,
        negated,
        lone,
    );
    let top = binary(
        &mut arena,
        ExprKind::Binary,
        TokenKind::OP_COMMA,
        wrapped,
        assign,
    );
    let root = paren(&mut arena, top);

    assert!(is_true(wrapped));
    assert_eq!(without_parentheses(wrapped).as_ptr(), truth.as_ptr());
    assert!(!is_true(root));
    assert_eq!(count(Some(root)), 9);

    let top = without_parentheses(root).cast::<BinaryExpr>();
    assert!(top.op == TokenKind::OP_COMMA && top.base_.location == LOCATION);
    let assign = top.right.get().unwrap().downcast::<BinaryExpr>().unwrap();
    assert!(assign.upcast().kind == ExprKind::Assign);
    assert!(assign.upcast().downcast::<UnaryExpr>().is_none());
    let lone = assign.right.get().unwrap().cast::<UnaryExpr>();
    assert!(lone.operand.is_null() && lone.operand.get().is_none());
    // A cell of the base changes under live handles.
    root.adl_only.set(true);
    assert!(without_parentheses(root).facts.get().is_none() && root.adl_only.get());
}

#[test]
#[should_panic(expected = "another kind")]
fn cast_to_another_kind_panics() {
    let mut owner = Arena::new();
    let mut arena = DiscardArena::from_mut(&mut owner);
    let node = keyword(&mut arena, TokenKind::KW_TRUE);
    let _ = node.cast::<ParenExpr>();
}

#[test]
#[should_panic(expected = "another kind")]
fn publication_under_another_records_kind_panics() {
    let mut owner = Arena::new();
    let mut arena = DiscardArena::from_mut(&mut owner);
    let mut node = arena.alloc_zeroed::<UnaryExpr>().unwrap();
    node.set(|e| &e.base_.kind, ExprKind::Binary);
    let _ = node.publish_derived();
}
