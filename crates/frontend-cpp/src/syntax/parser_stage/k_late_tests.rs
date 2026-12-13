// Late records (step K, item B.1, C 6.5) over a real parser and the real
// records: a declaration's inline FunctionBody filled after the
// declaration is linked, and a LambdaExpr kept from a region and filled
// at the enclosing brand. Run under Miri in both borrow models.
use super::super::ast_declarations_h::{CtorInitializer, FunctionDecl};
use super::super::ast_expressions_h::LambdaExpr;
use super::super::ast_h::{CompoundStmt, DeclKind, ExprKind, StmtKind};
use super::super::parser_h::Parser;
use super::k3_scope_attack_tests::with_parser;
use super::{Ps, Staged};
use crate::compat::node::Node;
use crate::compat::stage::{LiftLateRecord, LiftNode, Spec, Speculated};

type S<'a> = Staged<'a, (), ()>;

fn compound<'s>(p: &Ps<'_, 's, '_, ()>, location: u32) -> Node<'s, CompoundStmt> {
    S::node::<CompoundStmt>(p, StmtKind::Compound, location)
        .unwrap()
        .publish()
}

#[test]
fn function_body_filled_after_link_pass_miri() {
    with_parser(|parser, _| {
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let (decl, body) = S::node::<FunctionDecl>(&p, DeclKind::Function, 7)
            .unwrap()
            .publish_late(|d| &d.body);
        assert!(decl.get().body.body.is_null());
        let first = compound(&p, 1);
        body.fill_child(|b| &b.body, Some(first));
        let mut initializer = S::draft::<CtorInitializer>(&p).unwrap();
        initializer.set(|i| &i.location, 9);
        body.fill_ref(|b| &b.ctor_initializer, Some(initializer.publish_ref()));
        assert_eq!(decl.get().body.body.get(), Some(first));
        assert_eq!(body.record().body.get(), Some(first));
        assert_eq!(
            decl.get()
                .body
                .ctor_initializer
                .get()
                .unwrap()
                .get()
                .location,
            9
        );
        assert!(decl.get().body.try_block.is_null());
        body.fill_child(|b| &b.body, None);
        assert!(decl.get().body.body.is_null());
        assert_eq!(decl.get().base_.location, 7);
    });
}

#[test]
fn lambda_kept_from_a_region_filled_outside_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        for round in 0..2u32 {
            let kept = p
                .rb()
                .speculate::<(LiftNode<LambdaExpr>, LiftLateRecord<LambdaExpr>), (), ()>(
                    |q, _| {
                        let (lambda, late) = S::node::<LambdaExpr>(&q, ExprKind::Lambda, 3)
                            .unwrap()
                            .publish_late(|l| l);
                        // a region's own body, at the region's brand
                        late.fill_child(|l| &l.body, Some(compound(&q, 4)));
                        for i in 0..300 {
                            compound(&q, 100 + i);
                        }
                        Ok(if round == 0 {
                            Speculated::Rewound(())
                        } else {
                            Speculated::Kept((lambda, late))
                        })
                    },
                    |_, _| Ok(()),
                );
            if let Ok(Speculated::Kept((lambda, late))) = kept {
                assert_eq!(lambda.get().body.get().unwrap().get().base_.location, 4);
                let outer = compound(&p, 5);
                late.fill_child(|l| &l.body, Some(outer));
                assert_eq!(lambda.get().body.get(), Some(outer));
            }
        }
    });
}
