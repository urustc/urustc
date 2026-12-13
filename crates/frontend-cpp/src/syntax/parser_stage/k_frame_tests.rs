// Staged::tentative_with_frame (step K, item A) over a real parser: a
// kept region's records stay in the caller's frame, after the commit; a
// rewound, failed or panicking region's go with its storage. Run under
// Miri in both borrow models.
use super::super::ast_h::Attribute;
use super::super::parser_h::Parser;
use super::super::parser_state_h::ParserFailure;
use super::k3_scope_attack_tests::with_parser;
use super::{CommitDeps, LambdaQueue, Ps, QueueMark, ReadingLambdas, Staged};
use crate::compat::BadAlloc;
use crate::compat::node::{DraftVal, OptRef, RefNode};
use crate::compat::scratch_list_h::ScratchStack;
use crate::compat::stage::{LiftRefNode, Spec, Speculated};
use crate::compat::zeroed::Zeroed;

struct NoLambdas;
impl<'a> CommitDeps<'a, ()> for NoLambdas {
    fn parse_deferred_lambdas<'s>(
        _: Ps<'_, 's, 'a, ()>,
        _: QueueMark<'s, LambdaQueue>,
    ) -> Result<(), ParserFailure<()>> {
        unreachable!("no lambda is deferred")
    }
    fn parse_deferred_reading_lambdas<'s>(
        _: Ps<'_, 's, 'a, ()>,
        _: QueueMark<'s, ReadingLambdas>,
    ) -> Result<(), ParserFailure<()>> {
        unreachable!("no lambda is deferred")
    }
}
type S<'a> = Staged<'a, (), NoLambdas>;

struct Rec {
    attribute: OptRef<Attribute>,
    tag: u32,
}
impl Zeroed for Rec {
    const ZEROED: Self = Self {
        attribute: OptRef::null(),
        tag: 0,
    };
}

fn rec<'s>(tag: u32, attribute: RefNode<'s, Attribute>) -> DraftVal<'s, Rec> {
    let mut draft = DraftVal::<Rec>::zeroed();
    draft.set(|r| &r.tag, tag);
    draft.set_ref(|r| &r.attribute, Some(attribute));
    draft
}

fn attribute<'s>(p: &Ps<'_, 's, '_, ()>, location: u32) -> RefNode<'s, Attribute> {
    let mut draft = S::draft::<Attribute>(p).unwrap();
    draft.set(|a| &a.location, location);
    draft.publish_ref()
}

#[test]
fn frame_keeps_a_kept_regions_records_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let stack = ScratchStack::<Rec>::new();
        let first = attribute(&p, 1);
        let taken = stack.with_records(|frame| {
            frame.push(rec(1, first)).unwrap();
            for outcome in 0..4u32 {
                let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    S::tentative_with_frame::<Rec, LiftRefNode<Attribute>, (), ()>(
                        p.rb(),
                        frame,
                        first,
                        |q, region, carried, _| {
                            for i in 0..400 {
                                attribute(&q, 1000 + i);
                            }
                            let mine = attribute(&q, 10 + outcome);
                            region.push(rec(10 + outcome, mine)).unwrap();
                            region.push(rec(20 + outcome, carried)).unwrap();
                            region.update_at(0, |d| d.set(|r| &r.tag, 30 + outcome));
                            match outcome {
                                0 => Ok(Speculated::Kept(())),
                                1 => Ok(Speculated::Rewound(())),
                                2 => Err(ParserFailure::from(BadAlloc)),
                                _ => panic!("in the region"),
                            }
                        },
                    )
                }));
                match caught {
                    Ok(Ok(Speculated::Kept(()))) => assert_eq!(outcome, 0),
                    Ok(_) => assert!(outcome == 1 || outcome == 2),
                    Err(_) => assert_eq!(outcome, 3),
                }
            }
            frame.take(&mut p.arena()).unwrap()
        });
        let read: Vec<_> = taken
            .as_slice()
            .iter()
            .map(|r| (r.tag, r.attribute.get().map(|a| a.location)))
            .collect();
        assert_eq!(read, [(1, Some(1)), (30, Some(10)), (20, Some(1))]);
        assert_eq!(stack.len(), 0);
    });
}
