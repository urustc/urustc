// Request S-5, the deferred tail link over a real parser: appends behind
// an attribute allocated before the innermost open region go through
// `tail_chain`, are seen through `attribute_next` while the region is
// open, are stored at the close that makes the holder innermost, and
// are dropped by a restore. Each case compares the published list with
// the same appends made at the root (`baseline`), and each region is
// filled past the arena's first block, so a link left into rewound
// storage reads freed memory under Miri (both borrow models).
use super::super::ast_h::Attribute;
use super::super::parser_h::Parser;
use super::k_lift_tests::NoLambdas;
use super::k3_scope_attack_tests::with_parser;
use super::{Ps, Staged};
use crate::compat::node::{DraftNode, RefNode};
use crate::compat::stage::{Spec, Speculated};

type S<'a> = Staged<'a, (), NoLambdas>;

const FILLER: u32 = 500;

fn attribute<'s>(p: &Ps<'_, 's, '_, ()>, location: u32) -> DraftNode<'s, Attribute> {
    let mut draft = S::draft::<Attribute>(p).unwrap();
    draft.set(|a| &a.location, location);
    draft
}

fn fill(p: &Ps<'_, '_, '_, ()>) {
    for i in 0..FILLER {
        let _ = attribute(p, 1000 + i).publish_ref();
    }
}

/// The list from `at` by its stored links.
fn stored(mut at: Option<RefNode<'_, Attribute>>) -> Vec<u32> {
    let mut out = Vec::new();
    while let Some(attribute) = at {
        out.push(attribute.get().location);
        at = attribute.get().next.get();
    }
    out
}

/// The list from `at` through `attribute_next` (what the C++ reads).
fn seen<'s>(p: &Ps<'_, 's, '_, ()>, mut at: Option<RefNode<'s, Attribute>>) -> Vec<u32> {
    let mut out = Vec::new();
    while let Some(attribute) = at {
        out.push(attribute.get().location);
        at = S::attribute_next(p, attribute);
    }
    out
}

fn pending_seen(p: &Ps<'_, '_, '_, ()>) -> Vec<u32> {
    seen(p, S::pending_attributes(p))
}

fn pending_stored(p: &Ps<'_, '_, '_, ()>) -> Vec<u32> {
    stored(S::pending_attributes(p))
}

/// C++ `collect_attributes(&pending_attributes_)` of `locations`: the
/// appends at the end of the pending list.
fn append_pending(p: &Ps<'_, '_, '_, ()>, locations: &[u32]) {
    let mut chain = S::tail_chain(p, &S::pending_link(p)).unwrap();
    for &location in locations {
        chain.append(attribute(p, location));
    }
}

/// `steps` made at a root handle with no region: the expected list.
fn baseline(steps: impl for<'s> FnOnce(&Ps<'_, 's, '_, ()>)) -> Vec<u32> {
    let mut out = Vec::new();
    with_parser(|parser, _| {
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        steps(&p);
        out = pending_stored(&p);
    });
    out
}

/// The control of review K3-6 (`a_tail_from_before_the_region_gets_no_chain`),
/// which `link_chain` refuses, through the segment form: kept, the
/// store is made at the commit.
#[test]
fn kept_pass_miri() {
    let expected = baseline(|p| {
        S::prepend_pending(p, attribute(p, 1));
        append_pending(p, &[2, 3]);
    });
    assert_eq!(expected, [1, 2, 3]);
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        S::prepend_pending(&p, attribute(&p, 1));
        let kept = S::tentative::<(), ()>(p.rb(), |q, _| {
            fill(&q);
            assert!(S::link_chain(&q, &S::pending_link(&q)).is_none());
            append_pending(&q, &[2, 3]);
            assert_eq!(pending_seen(&q), [1, 2, 3]);
            assert_eq!(pending_stored(&q), [1]);
            Ok(Speculated::Kept(()))
        });
        assert!(kept.is_ok());
        assert_eq!(pending_stored(&p), expected);
        assert_eq!(pending_seen(&p), expected);
    });
}

/// The same, rewound: the older attribute keeps its `next`, and an
/// append after the restore goes behind it.
#[test]
fn rewound_pass_miri() {
    let expected = baseline(|p| {
        S::prepend_pending(p, attribute(p, 1));
        append_pending(p, &[4]);
    });
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        S::prepend_pending(&p, attribute(&p, 1));
        let rewound = S::tentative::<(), ()>(p.rb(), |q, _| {
            fill(&q);
            append_pending(&q, &[2, 3]);
            assert_eq!(pending_seen(&q), [1, 2, 3]);
            Ok(Speculated::Rewound(()))
        });
        assert!(rewound.is_ok());
        assert_eq!(pending_seen(&p), [1]);
        fill(&p);
        append_pending(&p, &[4]);
        assert_eq!(pending_stored(&p), expected);
    });
}

/// Two levels: the inner close moves the link out (the holder predates
/// the outer region too); the outer close stores it.
#[test]
fn two_levels_pass_miri() {
    let expected = baseline(|p| {
        S::prepend_pending(p, attribute(p, 1));
        append_pending(p, &[2]);
        append_pending(p, &[3]);
    });
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        S::prepend_pending(&p, attribute(&p, 1));
        let kept = S::tentative::<(), ()>(p.rb(), |mut q, _| {
            fill(&q);
            let inner = S::tentative::<(), ()>(q.rb(), |r, _| {
                fill(&r);
                append_pending(&r, &[2]);
                Ok(Speculated::Kept(()))
            });
            assert!(inner.is_ok());
            assert_eq!(pending_seen(&q), [1, 2]);
            assert_eq!(pending_stored(&q), [1]);
            // The kept segment's last attribute is of this region now: a
            // plain fill.
            assert!(S::link_chain(&q, &S::pending_link(&q)).is_some());
            append_pending(&q, &[3]);
            assert_eq!(pending_seen(&q), [1, 2, 3]);
            Ok(Speculated::Kept(()))
        });
        assert!(kept.is_ok());
        assert_eq!(pending_stored(&p), expected);
    });
}

/// Siblings: a rewound region before and after the one that links
/// neither stores nor drops the link that moved out; a rewind of the
/// enclosing region drops it.
#[test]
fn siblings_pass_miri() {
    let expected = baseline(|p| {
        S::prepend_pending(p, attribute(p, 1));
        append_pending(p, &[3]);
    });
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        S::prepend_pending(&p, attribute(&p, 1));
        for keep in [false, true] {
            let outer = S::tentative::<(), ()>(p.rb(), |mut q, _| {
                fill(&q);
                let before = S::tentative::<(), ()>(q.rb(), |r, _| {
                    fill(&r);
                    append_pending(&r, &[2]);
                    Ok(Speculated::Rewound(()))
                });
                assert!(before.is_ok());
                assert_eq!(pending_seen(&q), [1]);
                let linking = S::tentative::<(), ()>(q.rb(), |r, _| {
                    fill(&r);
                    append_pending(&r, &[3]);
                    Ok(Speculated::Kept(()))
                });
                assert!(linking.is_ok());
                let after = S::tentative::<(), ()>(q.rb(), |r, _| {
                    fill(&r);
                    assert_eq!(pending_seen(&r), [1, 3]);
                    Ok(Speculated::Rewound(()))
                });
                assert!(after.is_ok());
                assert_eq!(pending_seen(&q), [1, 3]);
                Ok(if keep {
                    Speculated::Kept(())
                } else {
                    Speculated::Rewound(())
                })
            });
            assert!(outer.is_ok());
            if keep {
                assert_eq!(pending_stored(&p), expected);
            } else {
                assert_eq!(pending_seen(&p), [1]);
            }
        }
    });
}

/// The segment's head unlinked (type_attributes on `*added`): the
/// deferred link moves to the next attribute.
#[test]
fn removal_of_the_segment_head_pass_miri() {
    let expected = baseline(|p| {
        S::prepend_pending(p, attribute(p, 1));
        let mut added = S::pending_link(p);
        S::link_to_end(p, &mut added);
        let mut chain = S::tail_chain(p, &added).unwrap();
        for location in [2, 3, 4] {
            chain.append(attribute(p, location));
        }
        S::link_remove::<crate::compat::BadAlloc>(p, &added, |a| Ok(a.get().location != 3))
            .unwrap();
    });
    assert_eq!(expected, [1, 3]);
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        S::prepend_pending(&p, attribute(&p, 1));
        let kept = S::tentative::<(), ()>(p.rb(), |q, _| {
            fill(&q);
            let mut added = S::pending_link(&q);
            S::link_to_end(&q, &mut added);
            let mut chain = S::tail_chain(&q, &added)?;
            for location in [2, 3, 4] {
                chain.append(attribute(&q, location));
            }
            assert_eq!(seen(&q, S::link_value(&q, &added)), [2, 3, 4]);
            S::link_remove::<crate::compat::BadAlloc>(&q, &added, |a| Ok(a.get().location != 3))?;
            assert_eq!(seen(&q, S::link_value(&q, &added)), [3]);
            assert_eq!(pending_seen(&q), [1, 3]);
            assert_eq!(pending_stored(&q), [1]);
            Ok(Speculated::Kept(()))
        });
        assert!(kept.is_ok());
        assert_eq!(pending_stored(&p), expected);
    });
}

/// Two rounds at one holder (parse_decl_specifiers' loop): a round that
/// appends nothing leaves a deferred null, the next round's appends win
/// (the latest entry), and a round after them appends behind the
/// segment with a plain fill.
#[test]
fn two_rounds_at_one_holder_pass_miri() {
    let expected = baseline(|p| {
        S::prepend_pending(p, attribute(p, 1));
        append_pending(p, &[]);
        append_pending(p, &[2]);
        append_pending(p, &[3]);
    });
    assert_eq!(expected, [1, 2, 3]);
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        S::prepend_pending(&p, attribute(&p, 1));
        let kept = S::tentative::<(), ()>(p.rb(), |q, _| {
            fill(&q);
            append_pending(&q, &[]);
            assert_eq!(pending_seen(&q), [1]);
            append_pending(&q, &[2]);
            assert_eq!(pending_seen(&q), [1, 2]);
            append_pending(&q, &[3]);
            assert_eq!(pending_seen(&q), [1, 2, 3]);
            Ok(Speculated::Kept(()))
        });
        assert!(kept.is_ok());
        assert_eq!(pending_stored(&p), expected);
    });
}

/// The pending link over an older last attribute, as
/// try_parse_decl_specifiers walks it: `added` is walked to the end of
/// the pending list, the region's attributes are marked and removed
/// through it, and a nested declaration that takes the pending list
/// does not see them.
#[test]
fn the_pending_link_over_an_older_last_attribute_pass_miri() {
    fn steps(p: &Ps<'_, '_, '_, ()>) {
        let mut added = S::pending_link(p);
        S::link_to_end(p, &mut added);
        let mut chain = S::tail_chain(p, &added).unwrap();
        chain.append(attribute(p, 3));
        chain.append(attribute(p, 4));
        let mut at = S::link_value(p, &added);
        while let Some(current) = at {
            current.get().on_type.set(true);
            at = S::attribute_next(p, current);
        }
        S::link_remove::<crate::compat::BadAlloc>(p, &added, |a| Ok(a.get().location == 4))
            .unwrap();
        S::link_to_end(p, &mut added);
        S::tail_chain(p, &added).unwrap().append(attribute(p, 5));
    }
    let expected = baseline(|p| {
        S::prepend_pending(p, attribute(p, 2));
        S::prepend_pending(p, attribute(p, 1));
        steps(p);
    });
    assert_eq!(expected, [1, 2, 3, 5]);
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        S::prepend_pending(&p, attribute(&p, 2));
        S::prepend_pending(&p, attribute(&p, 1));
        let kept = S::tentative::<(), ()>(p.rb(), |q, _| {
            fill(&q);
            steps(&q);
            assert_eq!(pending_seen(&q), [1, 2, 3, 5]);
            assert_eq!(pending_stored(&q), [1, 2]);
            let older = S::pending_attributes(&q).unwrap();
            assert!(!older.get().on_type.get());
            Ok(Speculated::Kept(()))
        });
        assert!(kept.is_ok());
        assert_eq!(pending_stored(&p), expected);
        let marked: Vec<bool> = {
            let mut out = Vec::new();
            let mut at = S::pending_attributes(&p);
            while let Some(a) = at {
                out.push(a.get().on_type.get());
                at = a.get().next.get();
            }
            out
        };
        assert_eq!(marked, [false, false, true, false]);
    });
}

/// The specifier parser's later rounds (try_parse_decl_specifiers checks `link_chain`
/// once, at the start): the end of the pending list is an attribute of
/// the innermost region allocated before a nested region opened and
/// closed (a named type's Tentative, kept or rewound; an
/// `alignas(type-id)` operand's, between the attribute's allocation and
/// its append), and `link_chain` still gives a chain there.
#[test]
fn later_rounds_always_get_a_chain_pass_miri() {
    let expected = baseline(|p| {
        append_pending(p, &[1]);
        append_pending(p, &[2]);
        append_pending(p, &[3]);
    });
    assert_eq!(expected, [1, 2, 3]);
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let kept = S::tentative::<(), ()>(p.rb(), |mut q, _| {
            fill(&q);
            let inner = S::tentative::<(), ()>(q.rb(), |mut r, _| {
                fill(&r);
                // Round 1, the start check: the empty pending list.
                let mut added = S::pending_link(&r);
                S::link_to_end(&r, &mut added);
                S::link_chain(&r, &added).unwrap().append(attribute(&r, 1));
                // A named type's Tentative, kept, then one rewound.
                for keep in [true, false] {
                    let nested = S::tentative::<(), ()>(r.rb(), |s, _| {
                        fill(&s);
                        Ok(if keep {
                            Speculated::Kept(())
                        } else {
                            Speculated::Rewound(())
                        })
                    });
                    assert!(nested.is_ok());
                }
                // Round 2, alignas(type-id): the attribute, then the
                // operand's Tentative, then the append.
                S::link_to_end(&r, &mut added);
                let mut chain = S::link_chain(&r, &added).unwrap();
                let alignas = attribute(&r, 2);
                let operand = S::tentative::<(), ()>(r.rb(), |s, _| {
                    fill(&s);
                    Ok(Speculated::Kept(()))
                });
                assert!(operand.is_ok());
                chain.append(alignas);
                // Round 3.
                S::link_to_end(&r, &mut added);
                S::link_chain(&r, &added).unwrap().append(attribute(&r, 3));
                assert_eq!(pending_stored(&r), [1, 2, 3]);
                Ok(Speculated::Kept(()))
            });
            assert!(inner.is_ok());
            Ok(Speculated::Kept(()))
        });
        assert!(kept.is_ok());
        assert_eq!(pending_stored(&p), expected);
    });
}

/// At the root with no region open the end of the list is a record of
/// the parse: a plain fill, nothing deferred; a caller's leading list
/// (`link_end_of`) is walked through the links.
#[test]
fn root_pass_miri() {
    let expected = baseline(|p| {
        S::prepend_pending(p, attribute(p, 1));
        append_pending(p, &[2]);
        let head = S::pending_attributes(p).unwrap();
        let mut chain = S::tail_chain(p, &S::link_end_of(p, head)).unwrap();
        chain.append(attribute(p, 3));
    });
    assert_eq!(expected, [1, 2, 3]);
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        S::prepend_pending(&p, attribute(&p, 1));
        append_pending(&p, &[2]);
        assert_eq!(pending_stored(&p), [1, 2]);
        // A leading list from before a region, extended inside it and
        // after it.
        let kept = S::tentative::<(), ()>(p.rb(), |q, _| {
            fill(&q);
            let head = S::pending_attributes(&q).unwrap();
            let end = S::link_end_of(&q, head);
            S::tail_chain(&q, &end)?.append(attribute(&q, 3));
            assert_eq!(seen(&q, Some(head)), [1, 2, 3]);
            Ok(Speculated::Kept(()))
        });
        assert!(kept.is_ok());
        assert_eq!(pending_stored(&p), expected);
    });
}
