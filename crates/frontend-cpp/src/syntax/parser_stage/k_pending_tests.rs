// Request S-5: the pending list's forms over a real parser: the two
// prepends; appends at the pending link (at the cell itself for an
// empty list, where a store of the cell between two appends wins, as
// the C++ by-reference store does; behind the last attribute
// otherwise); in-place removal through the link; and the brand check:
// no chain at a tail allocated before the innermost open region, one
// at a tail of the region or of a region it kept. Run under Miri in
// both borrow models.
use super::super::ast_h::Attribute;
use super::super::parser_h::Parser;
use super::k_lift_tests::NoLambdas;
use super::k3_scope_attack_tests::with_parser;
use super::{AttributeChain, Ps, Staged, StagedParser};
use crate::compat::node::{DraftNode, RefNode};
use crate::compat::stage::{LiftRefNode, Spec, Speculated};

type S<'a> = Staged<'a, (), NoLambdas>;

/// A `take` error for `link_remove` (whose errors include the core's
/// `BadAlloc`).
#[derive(Debug, PartialEq)]
enum Stop {
    At(u32),
    Alloc,
}
impl From<crate::compat::BadAlloc> for Stop {
    fn from(_: crate::compat::BadAlloc) -> Self {
        Stop::Alloc
    }
}

fn attribute<'s>(p: &Ps<'_, 's, '_, ()>, location: u32) -> DraftNode<'s, Attribute> {
    let mut draft = S::draft::<Attribute>(p).unwrap();
    draft.set(|a| &a.location, location);
    draft
}

fn locations(mut at: Option<RefNode<'_, Attribute>>) -> Vec<u32> {
    let mut out = Vec::new();
    while let Some(attribute) = at {
        out.push(attribute.get().location);
        at = attribute.get().next.get();
    }
    out
}

fn pending(p: &Ps<'_, '_, '_, ()>) -> Vec<u32> {
    locations(S::pending_attributes(p))
}

#[test]
fn pending_prepends_pass_miri() {
    with_parser(|parser, _| {
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        S::prepend_pending(&p, attribute(&p, 1));
        S::prepend_pending(&p, attribute(&p, 2));
        assert_eq!(pending(&p), [2, 1]);
        let mut tags = AttributeChain::new();
        tags.append(attribute(&p, 3));
        tags.append(attribute(&p, 4));
        S::prepend_pending_chain(&p, tags);
        assert_eq!(pending(&p), [3, 4, 2, 1]);
        S::prepend_pending_chain(&p, AttributeChain::new());
        assert_eq!(pending(&p), [3, 4, 2, 1]);
    });
}

#[test]
fn appends_and_removals_at_the_pending_link_pass_miri() {
    with_parser(|parser, _| {
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let mut added = S::pending_link(&p);
        S::link_to_end(&p, &mut added);
        let mut chain = S::link_chain(&p, &added).unwrap();
        chain.append(attribute(&p, 1));
        assert_eq!(pending(&p), [1]);
        // A declaration nested in the next attribute's operand takes
        // the pending list; the next append goes behind the first.
        S::set_pending_attributes(&p, None);
        chain.append(attribute(&p, 2));
        assert_eq!(pending(&p), [0u32; 0]);
        assert_eq!(locations(chain.head()), [1, 2]);
        S::prepend_pending(&p, attribute(&p, 3));
        let mut added = S::pending_link(&p);
        S::link_to_end(&p, &mut added);
        let mut chain = S::link_chain(&p, &added).unwrap();
        for location in [4, 5, 6] {
            chain.append(attribute(&p, location));
        }
        assert_eq!(pending(&p), [3, 4, 5, 6]);
        assert_eq!(locations(S::link_value(&p, &added)), [4, 5, 6]);
        S::link_remove::<Stop>(&p, &added, |a| Ok(a.get().location != 5)).unwrap();
        assert_eq!(pending(&p), [3, 5]);
        let head = S::pending_link(&p);
        S::link_remove::<Stop>(&p, &head, |a| Ok(a.get().location == 3)).unwrap();
        assert_eq!(pending(&p), [5]);
        let stopped = S::link_remove(&p, &head, |_| Err(Stop::At(7)));
        assert_eq!(stopped, Err(Stop::At(7)));
        assert_eq!(pending(&p), [5]);
        let end = S::link_end_of(&p, S::pending_attributes(&p).unwrap());
        assert!(S::link_value(&p, &end).is_none());
        S::link_chain(&p, &end).unwrap().append(attribute(&p, 8));
        assert_eq!(pending(&p), [5, 8]);
    });
}

/// The builder's probe of `fff7c1ab7` (S-5 builder's notes): at a root
/// handle, a holder that the parse did not allocate (a local here) got a
/// `LateFill`, and the parser's node outlived its arena in the local's
/// `next` (a use after free under Miri). Now `link_chain` gives no
/// chain there, and `tail_chain` a deferred one that the root never
/// stores: the local keeps its `next`.
#[test]
fn a_holder_the_parse_did_not_allocate_is_never_linked_pass_miri() {
    use crate::compat::zeroed::Zeroed;
    let local = Attribute::ZEROED;
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let link = S::link_end_of(&p, RefNode::from_ref(&local));
        assert!(S::link_chain(&p, &link).is_none());
        let mut chain = S::tail_chain(&p, &link).unwrap();
        chain.append(attribute(&p, 1));
        assert_eq!(
            locations(S::attribute_next(&p, RefNode::from_ref(&local))),
            [1]
        );
        // Nor does the close of a kept region store it.
        let kept = S::tentative_with::<LiftRefNode<Attribute>, (), ()>(
            p.rb(),
            RefNode::from_ref(&local),
            |q, local, _| {
                let mut chain = S::tail_chain(&q, &S::link_end_of(&q, local))?;
                chain.append(attribute(&q, 2));
                Ok(Speculated::Kept(()))
            },
        );
        assert!(kept.is_ok());
        assert_eq!(
            locations(S::attribute_next(&p, RefNode::from_ref(&local))),
            [1, 2]
        );
        assert!(local.next.get().is_none());
    });
    assert!(local.next.get().is_none());
}

#[test]
fn a_tail_from_before_the_region_gets_no_chain_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        S::prepend_pending(&p, attribute(&p, 1));
        let out = p.rb().speculate::<(), (), ()>(
            |mut q, _| {
                assert!(S::link_chain(&q, &S::pending_link(&q)).is_none());
                S::set_pending_attributes(&q, None);
                S::prepend_pending(&q, attribute(&q, 2));
                let mut chain = S::link_chain(&q, &S::pending_link(&q)).unwrap();
                chain.append(attribute(&q, 3));
                assert_eq!(pending(&q), [2, 3]);
                // A region inside: the enclosing region's tail is older;
                // the inner region's attributes, once kept, are not.
                let inner = S::tentative::<(), ()>(q.rb(), |r, _| {
                    assert!(S::link_chain(&r, &S::pending_link(&r)).is_none());
                    let mut tags = AttributeChain::new();
                    tags.append(attribute(&r, 4));
                    S::prepend_pending_chain(&r, tags);
                    Ok(Speculated::Kept(()))
                });
                assert!(inner.is_ok());
                assert_eq!(pending(&q), [4, 2, 3]);
                let mut chain = S::link_chain(&q, &S::pending_link(&q)).unwrap();
                chain.append(attribute(&q, 5));
                assert_eq!(pending(&q), [4, 2, 3, 5]);
                Ok(Speculated::Rewound(()))
            },
            |_, _| Ok(()),
        );
        assert!(out.is_ok());
        // The restore dropped the region's head.
        assert_eq!(pending(&p), [0u32; 0]);
        let mut chain = S::link_chain(&p, &S::pending_link(&p)).unwrap();
        chain.append(attribute(&p, 6));
        assert_eq!(pending(&p), [6]);
    });
}
