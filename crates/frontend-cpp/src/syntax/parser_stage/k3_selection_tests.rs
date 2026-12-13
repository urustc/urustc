// E2-4 over a real parser: the C selections are requested first, filled
// as parsed and published with their selection kind; a generic
// selection's associations come from a frame on the state's stack,
// also when a nested selection opens its own frame meanwhile, and a
// failed selection is dropped. Run under Miri in both borrow models.
use super::super::ast_expressions_h::{
    ChooseExpr, GenericAssociation, GenericExpr, KeywordLiteralExpr, SelectionExpr, SelectionKind,
};
use super::super::ast_h::{Expr, ExprKind};
use super::super::parser_h::Parser;
use super::super::token_kind_h::TokenKind;
use super::k3_scope_attack_tests::with_parser;
use super::{Ps, Staged, StagedParser};
use crate::compat::node::{DraftVal, Node};
use crate::compat::stage::Spec;
use crate::compat::zeroed::Zeroed;

type S<'a> = Staged<'a, (), ()>;

fn keyword<'s>(p: &Ps<'_, 's, '_, ()>, location: u32) -> Node<'s, Expr> {
    let mut literal = S::node::<KeywordLiteralExpr>(p, ExprKind::KeywordLiteral, location).unwrap();
    literal.set(|l| &l.keyword, TokenKind::KW_TRUE);
    literal.publish().upcast()
}

fn association<'s>(value: Node<'s, Expr>) -> DraftVal<'s, GenericAssociation> {
    let mut row = DraftVal::<GenericAssociation>::zeroed();
    row.set_opt_child(|a| &a.expression, Some(value));
    row
}

#[test]
fn selections_are_filled_as_parsed_pass_miri() {
    with_parser(|parser, _| {
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        // A selection that fails is dropped unpublished.
        let _ = S::generic_selection(&p, 1).unwrap();

        let mut outer = S::generic_selection(&p, 2).unwrap();
        let control = keyword(&p, 3);
        outer
            .sub_mut(|g| &g.base_)
            .set_opt_child(|s| &s.control, Some(control));
        let complete = p.cells().generic_associations_.with_records(|rows| {
            rows.push(association(keyword(&p, 4))).unwrap();
            // A nested selection inside the next association's value.
            let mut inner = S::generic_selection(&p, 5).unwrap();
            inner
                .sub_mut(|g| &g.base_)
                .set_opt_child(|s| &s.control, Some(keyword(&p, 6)));
            let nested = p.cells().generic_associations_.with_records(|inner_rows| {
                inner_rows.push(association(keyword(&p, 7))).unwrap();
                inner_rows.take(&mut p.arena()).unwrap()
            });
            inner.set_list(|g| &g.associations, nested);
            let inner: Node<'_, Expr> = inner.publish().upcast().upcast();
            rows.push(association(inner)).unwrap();
            let list = rows.take(&mut p.arena()).unwrap();
            outer.set_list(|g| &g.associations, list);
            true
        });
        assert!(complete);
        let outer = outer.publish();
        assert!(outer.base_.selection == SelectionKind::Generic);
        assert_eq!(outer.base_.control.get(), Some(control));
        let rows = outer.associations.as_slice();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].expression.get().unwrap().location, 4);
        assert!(rows[0].r#type.get().is_none());
        let inner = rows[1].expression.get().unwrap();
        let inner = inner.downcast::<SelectionExpr>().unwrap();
        let inner = inner.downcast::<GenericExpr>().unwrap();
        assert_eq!(
            inner.associations.as_slice()[0]
                .expression
                .get()
                .unwrap()
                .location,
            7
        );
        assert!(inner.upcast().downcast::<ChooseExpr>().is_none());

        let mut choose = S::choose_selection(&p, 8).unwrap();
        choose
            .sub_mut(|c| &c.base_)
            .set_opt_child(|s| &s.control, Some(keyword(&p, 9)));
        choose.set_opt_child(|c| &c.then_expr, Some(keyword(&p, 10)));
        choose.set_opt_child(|c| &c.else_expr, Some(keyword(&p, 11)));
        let choose = choose.publish();
        assert!(choose.base_.selection == SelectionKind::Choose);
        assert_eq!(choose.else_expr.get().unwrap().location, 11);
        let expr: Node<'_, Expr> = choose.upcast().upcast();
        assert!(expr.kind == ExprKind::Selection);
        let selection = expr.downcast::<SelectionExpr>().unwrap();
        assert!(selection.downcast::<ChooseExpr>().is_some());
        assert!(selection.downcast::<GenericExpr>().is_none());
    });
}
