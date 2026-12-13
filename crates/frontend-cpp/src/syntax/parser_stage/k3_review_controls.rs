// The state never reads a recorded name without the handle that
// establishes the current brand. Check that subsequent roots begin
// with an empty snapshot.
use super::super::ast_h::*;
use super::super::ast_names_h::Name;
use super::super::name_scopes_h::NameCategory;
use super::super::parser_h::Parser;
use super::Staged;
use super::k3_scope_attack_tests::with_parser;
use crate::compat::node::RefNode;
use crate::compat::stage::{Spec, Speculated};
use crate::compat::zeroed::Zeroed;
use std::ptr;

type S<'a> = Staged<'a, (), ()>;

/// kr3_c4: a boxed name noted at one root, freed after it; the next
/// root's handle reads nothing (rooted cleared the name).
#[test]
fn kr3_c4_conflict_after_reroot_control_pass_miri() {
    with_parser(|parser, _| {
        let boxed = Box::new(Name::ZEROED);
        {
            let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
            S::set_statement_conflict(&p, RefNode::from_ref(&*boxed), 0, NameCategory::Type, 1);
        }
        drop(boxed);
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        assert!(S::statement_conflict_identifier(&p).is_null());
    });
}

/// A selection created before a nested region remains live when that
/// region fills another arena block and rewinds.
#[test]
fn kr3_selection_slot_across_inner_region_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let mut slot = S::generic_selection(&p, 1).unwrap();
        let mut choose = S::choose_selection(&p, 2).unwrap();
        p.rb()
            .speculate::<(), (), ()>(
                |q, _| {
                    for _ in 0..1000 {
                        super::Staged::<(), ()>::draft::<Name>(&q).unwrap();
                    }
                    Ok(Speculated::Rewound(()))
                },
                |_, _| Ok(()),
            )
            .unwrap();
        slot.sub_mut(|s| &s.base_)
            .set_opt_child(|s| &s.control, None);
        choose
            .sub_mut(|s| &s.base_)
            .set_opt_child(|s| &s.control, None);
        choose.set_opt_child(|s| &s.then_expr, None);
        choose.set_opt_child(|s| &s.else_expr, None);
        assert!(slot.publish().get().base_.selection == SelectionKind::Generic);
        assert!(choose.publish().get().base_.selection == SelectionKind::Choose);
    });
}
