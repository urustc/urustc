// Attacks on the state's pointer cells (step K, item 1), safe code over a
// real parser; run under Miri in both borrow models. The pending
// attributes outlive a handle (and a root borrow), so a stored node must
// be a node of the syntax arena, and a restore drops one its rewind
// frees; the scoped cells put back what they found.
#![allow(dead_code)]
use super::super::ast_h::{Attribute, TemplateParameterList};
use super::super::ast_names_h::Name;
use super::super::name_scopes_h::NameCategory;
use super::super::parser_h::Parser;
use super::k3_scope_attack_tests::with_parser;
use super::{Ps, Staged};
use crate::compat::node::RefNode;
use crate::compat::stage::{Spec, Speculated};
use crate::compat::zeroed::Zeroed;

type S<'a> = Staged<'a, (), ()>;

fn attribute<'s>(p: &Ps<'_, 's, '_, ()>, location: u32) -> RefNode<'s, Attribute> {
    let mut draft = S::draft::<Attribute>(p).unwrap();
    draft.set(|a| &a.location, location);
    draft.publish_ref()
}

fn stopped(attempt: impl FnOnce()) -> bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(attempt)).is_err()
}

/// Attributes a region makes before the one it keeps in the cell: enough
/// (40 B each) to leave the arena's first block, so the kept one sits in
/// a block the rewind frees.
const FILLER: u32 = 500;

#[test]
fn pending_of_a_rewound_region_is_dropped_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let outer = attribute(&p, 1);
        S::set_pending_attributes(&p, Some(outer));
        let rewound = p.rb().speculate::<(), (), ()>(
            |q, _| {
                for i in 0..FILLER {
                    attribute(&q, i);
                }
                let inner = attribute(&q, 2);
                S::set_pending_attributes(&q, Some(inner));
                Ok(Speculated::Rewound(()))
            },
            |_, _| Ok(()),
        );
        assert_eq!(rewound, Ok(Speculated::Rewound(())));
        // C++ keeps the dangling node; the cell is empty.
        assert!(S::pending_attributes(&p).is_none());
        // A value from before the region that the region left in place
        // stays.
        S::set_pending_attributes(&p, Some(outer));
        let _ = p.rb().speculate::<(), (), ()>(
            |q, _| {
                for i in 0..FILLER {
                    attribute(&q, i);
                }
                Ok(Speculated::Rewound(()))
            },
            |_, _| Ok(()),
        );
        assert_eq!(S::pending_attributes(&p).map(|a| a.location), Some(1));
        // A kept region's value stays, at the enclosing brand.
        let kept = p.rb().speculate::<(), (), ()>(
            |q, _| {
                for i in 0..FILLER {
                    attribute(&q, i);
                }
                let inner = attribute(&q, 3);
                S::set_pending_attributes(&q, Some(inner));
                Ok(Speculated::Kept(()))
            },
            |_, _| Ok(()),
        );
        assert_eq!(kept, Ok(Speculated::Kept(())));
        assert_eq!(S::take_pending_attributes(&p).map(|a| a.location), Some(3));
        assert!(S::pending_attributes(&p).is_none());
    });
}

#[test]
fn pending_does_not_outlive_its_root_pass_miri() {
    with_parser(|parser, _| {
        let local = Attribute::ZEROED;
        {
            let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
            // A local that outlives the root borrow: valid in it.
            S::set_pending_attributes(&p, Some(RefNode::from_ref(&local)));
            assert!(S::pending_attributes(&p).is_some());
            let own = attribute(&p, 9);
            S::set_pending_attributes(&p, Some(own));
            assert_eq!(S::pending_attributes(&p).map(|a| a.location), Some(9));
        }
        // A new root borrow starts without it.
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        assert!(S::take_pending_attributes(&p).is_none());
    });
}

/// Two roots unified to one brand (as `run(Spec::root(&mut a.0), Spec::root(&mut b.0))`
/// does): parser A keeps its own node, which links a node of parser B;
/// B dies with the borrow. A's next root must not read the link.
#[test]
fn pending_linking_another_parser_dies_with_the_root_pass_miri() {
    fn link<'p>(pa: &Ps<'_, 'p, '_, ()>, pb: &Ps<'_, 'p, '_, ()>) {
        let foreign = attribute(pb, 7);
        let mut draft = S::draft::<Attribute>(pa).unwrap();
        draft.set(|a| &a.location, 8);
        draft.set_ref_cell(|a| &a.next, Some(foreign));
        S::set_pending_attributes(pa, Some(draft.publish_ref()));
        let read = S::pending_attributes(pa).and_then(|a| a.get().next.get());
        assert_eq!(read.map(|a| a.location), Some(7));
    }
    with_parser(|a, _| {
        with_parser(|b, _| {
            link(&Spec::root(&mut a.0), &Spec::root(&mut b.0));
        });
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut a.0);
        let linked = S::pending_attributes(&p).and_then(|a| a.get().next.get());
        assert_eq!(linked.map(|n| n.location), None);
    });
}

#[test]
fn statement_conflict_does_not_outlive_its_root_pass_miri() {
    with_parser(|parser, _| {
        {
            let local = Name::ZEROED;
            let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
            S::set_statement_conflict(&p, RefNode::from_ref(&local), 0, NameCategory::Type, 1);
        }
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        assert!(S::statement_conflict_identifier(&p).is_null());
    });
}

#[test]
fn scoped_cells_put_back_what_they_found_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let outer = attribute(&p, 1);
        let head = S::draft::<TemplateParameterList>(&p).unwrap().publish_ref();
        S::with_template_head(&mut p, Some(head), |mut p| {
            S::with_leading_attributes(&mut p, Some(outer), |mut p| {
                let rewound = p.rb().speculate::<(), (), ()>(
                    |mut q, _| {
                        for i in 0..FILLER {
                            attribute(&q, i);
                        }
                        let inner = attribute(&q, 2);
                        let inner_head =
                            S::draft::<TemplateParameterList>(&q).unwrap().publish_ref();
                        S::with_leading_attributes(&mut q, Some(inner), |q| {
                            assert_eq!(S::leading_attributes(&q).map(|a| a.location), Some(2));
                        });
                        S::with_template_head(&mut q, Some(inner_head), |_| {
                            // A panic inside a scope puts back too.
                            assert!(stopped(|| panic!("inside")));
                        });
                        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            S::with_leading_attributes(&mut q, Some(inner), |_| {
                                panic!("unwind through the scope")
                            })
                        }));
                        assert!(caught.is_err());
                        assert_eq!(S::leading_attributes(&q).map(|a| a.location), Some(1));
                        Ok(Speculated::Rewound(()))
                    },
                    |_, _| Ok(()),
                );
                assert_eq!(rewound, Ok(Speculated::Rewound(())));
                assert_eq!(S::leading_attributes(&p).map(|a| a.location), Some(1));
                assert!(S::template_head(&p).is_some());
            });
            assert!(S::leading_attributes(&p).is_none());
        });
        assert!(S::template_head(&p).is_none());
    });
}
