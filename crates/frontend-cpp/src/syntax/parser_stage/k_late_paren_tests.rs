// The staged ParenExpr reservation (K3, item C) over a real parser: the
// paren is requested before its operand, linked only with it, and a
// reservation dropped in a region or outside abandons its storage. Run
// under Miri in both borrow models.
use super::super::ast_expressions_h::{KeywordLiteralExpr, ParenExpr};
use super::super::ast_h::{Expr, ExprKind};
use super::super::parser_h::Parser;
use super::super::token_kind_h::TokenKind;
use super::k3_scope_attack_tests::with_parser;
use super::{Ps, Staged};
use crate::compat::node::Node;
use crate::compat::stage::{LiftNode, Spec, Speculated};

type S<'a> = Staged<'a, (), ()>;

fn keyword<'s>(p: &Ps<'_, 's, '_, ()>, location: u32) -> Node<'s, Expr> {
    let mut literal = S::node::<KeywordLiteralExpr>(p, ExprKind::KeywordLiteral, location).unwrap();
    literal.set(|l| &l.keyword, TokenKind::KW_TRUE);
    literal.publish().upcast()
}

#[test]
fn paren_reserved_before_its_operand_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        // An operand that failed: the reservation is dropped.
        let _ = S::reserve_with_child::<ParenExpr, Expr>(&p, ExprKind::Paren, 1).unwrap();
        let paren = S::reserve_with_child::<ParenExpr, Expr>(&p, ExprKind::Paren, 2).unwrap();
        let inner = keyword(&p, 3);
        let paren = paren.complete(|e| &e.inner, inner);
        assert!(paren.as_ptr().cast::<u8>() < inner.as_ptr().cast::<u8>());
        assert_eq!(paren.base_.location, 2);
        assert_eq!(paren.inner.get(), inner);
        let expr = paren.upcast();
        assert!(expr.kind == ExprKind::Paren && expr.is::<ParenExpr>());
        assert_eq!(expr.cast::<ParenExpr>().inner.get().location, 3);
        // Reserved and completed in a region: kept once, rewound once.
        for round in 0..2u32 {
            let kept = p.rb().speculate::<LiftNode<ParenExpr>, (), ()>(
                |q, _| {
                    let paren =
                        S::reserve_with_child::<ParenExpr, Expr>(&q, ExprKind::Paren, 4).unwrap();
                    let inner = {
                        let _reservation =
                            S::reserve_with_child::<ParenExpr, Expr>(&q, ExprKind::Paren, 5)
                                .unwrap();
                        keyword(&q, 6)
                    };
                    let paren = paren.complete(|e| &e.inner, inner);
                    Ok(if round == 0 {
                        Speculated::Rewound(())
                    } else {
                        Speculated::Kept(paren)
                    })
                },
                |_, _| Ok(()),
            );
            if let Ok(Speculated::Kept(paren)) = kept {
                assert_eq!(paren.base_.location, 4);
                assert_eq!(paren.inner.get().location, 6);
            }
        }
    });
}
