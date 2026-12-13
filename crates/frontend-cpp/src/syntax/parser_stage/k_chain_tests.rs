// AttributeChain (step K, item 2) over a real parser; run under Miri in
// both borrow models.
use super::super::ast_h::Attribute;
use super::super::parser_h::Parser;
use super::k3_scope_attack_tests::with_parser;
use super::{AttributeChain, FreshAttributes, Ps, Staged};
use crate::compat::node::{DraftNode, RefNode};
use crate::compat::stage::{LiftLateFill, LiftRefNode, Spec, Speculated};

type S<'a> = Staged<'a, (), ()>;
type Parts = (
    Option<LiftRefNode<Attribute>>,
    Option<LiftLateFill<Attribute>>,
);

fn draft<'s>(p: &Ps<'_, 's, '_, ()>, location: u32) -> DraftNode<'s, Attribute> {
    let mut draft = S::draft::<Attribute>(p).unwrap();
    draft.set(|a| &a.location, location);
    draft
}

fn locations(head: Option<RefNode<'_, Attribute>>) -> Vec<u32> {
    let mut out = Vec::new();
    let mut at = head;
    while let Some(attribute) = at {
        out.push(attribute.get().location);
        at = attribute.get().next.get();
    }
    out
}

#[test]
fn chain_appends_in_order_pass_miri() {
    with_parser(|parser, _| {
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let mut chain = AttributeChain::new();
        assert!(chain.is_empty());
        let first = chain.append(draft(&p, 1));
        chain.append(draft(&p, 2));
        let mut rest = AttributeChain::new();
        rest.append(draft(&p, 3));
        rest.append(draft(&p, 4));
        chain.append_chain(rest);
        chain.append_chain(AttributeChain::new());
        chain.append(draft(&p, 5));
        assert_eq!(chain.head(), Some(first));
        assert_eq!(locations(chain.head()), [1, 2, 3, 4, 5]);
    });
}

/// Append to an empty chain, to a tail and to a head without a tail.
#[test]
fn appends_continue_the_chain_pass_miri() {
    with_parser(|parser, _| {
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let mut chain = AttributeChain::new();
        let mut first = AttributeChain::new();
        first.append(draft(&p, 2));
        first.append(draft(&p, 3));
        chain.append_chain(first);
        assert_eq!(locations(chain.head()), [2, 3]);
        chain.append(draft(&p, 4));
        let mut rest = AttributeChain::new();
        rest.append(draft(&p, 5));
        chain.append_chain(rest);
        chain.append_chain(AttributeChain::new());
        chain.append(draft(&p, 6));
        assert_eq!(locations(chain.head()), [2, 3, 4, 5, 6]);
        let (head, _) = chain.into_parts();
        let mut headless = AttributeChain::from_parts(head, None);
        headless.append(draft(&p, 7));
        headless.append(draft(&p, 8));
        assert_eq!(locations(headless.head()), [7, 8]);
    });
}

/// The lane form of the C++ cross-brand append: the region's attributes
/// in their own chain, linked after the region is kept; a rewound
/// region leaves the enclosing chain as it was.
#[test]
fn region_chain_links_after_kept_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let mut chain = AttributeChain::new();
        chain.append(draft(&p, 1));
        for round in 0..2u32 {
            let kept = p.rb().speculate::<Parts, (), ()>(
                |q, _| {
                    let mut inner = AttributeChain::new();
                    for i in 0..400 {
                        draft(&q, 1000 + i);
                    }
                    inner.append(draft(&q, 10 + round));
                    inner.append(draft(&q, 20 + round));
                    Ok(if round == 0 {
                        Speculated::Rewound(())
                    } else {
                        Speculated::Kept(inner.into_parts())
                    })
                },
                |_, _| Ok(()),
            );
            if let Ok(Speculated::Kept((head, tail))) = kept {
                chain.append_chain(AttributeChain::from_parts(head, tail));
            }
            assert_eq!(
                locations(chain.head()),
                if round == 0 { vec![1] } else { vec![1, 11, 21] }
            );
        }
        chain.append(draft(&p, 2));
        assert_eq!(locations(chain.head()), [1, 11, 21, 2]);
    });
}

/// Lanes' request batch 2a (D1): flags set after linking through their
/// cells, visits since a mark, and the pick to the front.
#[test]
fn marks_visits_and_picks_pass_miri() {
    with_parser(|parser, _| {
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let mut chain = AttributeChain::new();
        let all = chain.mark();
        chain.append(draft(&p, 1));
        let since = chain.mark();
        chain.append(draft(&p, 2));
        chain.append(draft(&p, 3));
        let mut seen = Vec::new();
        chain.for_each_since(&since, |a| {
            a.on_type.set(true);
            seen.push(a.location);
        });
        assert_eq!(seen, [2, 3]);
        let mut flagged = Vec::new();
        chain.for_each(|a| flagged.push((a.location, a.on_type.get())));
        assert_eq!(flagged, [(1, false), (2, true), (3, true)]);
        let mut from_start = 0;
        chain.for_each_since(&all, |_| from_start += 1);
        assert_eq!(from_start, 3);
        // The odd locations move to the front, in reverse order; the
        // chain's tail stays its last attribute's.
        let mut fresh = FreshAttributes::new();
        for location in 11..=15 {
            fresh.append(draft(&p, location));
        }
        chain.prepend_picked(&p, fresh, |a| a.location % 2 == 1);
        assert_eq!(locations(chain.head()), [15, 13, 11, 1, 2, 3]);
        chain.append(draft(&p, 4));
        assert_eq!(locations(chain.head()), [15, 13, 11, 1, 2, 3, 4]);
        // Into an empty chain: the tail is the first picked attribute's.
        let mut empty = AttributeChain::new();
        let mut fresh = FreshAttributes::new();
        for location in 21..=24 {
            fresh.append(draft(&p, location));
        }
        empty.prepend_picked(&p, fresh, |a| a.location != 22);
        assert_eq!(locations(empty.head()), [24, 23, 21]);
        empty.append(draft(&p, 25));
        assert_eq!(locations(empty.head()), [24, 23, 21, 25]);
        // Removal after a mark (S-4): the tail moves back when its own
        // attribute goes, and an error stops the walk.
        let mut chain = AttributeChain::new();
        chain.append(draft(&p, 31));
        let mark = chain.mark();
        for location in 32..=35 {
            chain.append(draft(&p, location));
        }
        let odd = chain.remove_since(&p, &mark, |a| Ok::<bool, ()>(a.get().location % 2 == 1));
        assert_eq!(odd, Ok(()));
        assert_eq!(locations(chain.head()), [31, 32, 34]);
        chain.append(draft(&p, 36));
        assert_eq!(locations(chain.head()), [31, 32, 34, 36]);
        let stopped = chain.remove_all(&p, |a| match a.get().location {
            34 => Err(7),
            location => Ok(location == 31),
        });
        assert_eq!(stopped, Err(7));
        assert_eq!(locations(chain.head()), [32, 34, 36]);
    });
}
