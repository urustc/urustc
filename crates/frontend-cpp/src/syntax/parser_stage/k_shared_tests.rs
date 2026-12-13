// The shared-bodies list of a statement's readings (step K, item B.5):
// with_shared_bodies, reading, and the undo of a body that a commit
// below a speculation boundary shared inside a reading. The lambda hook
// is the staged form of parse_deferred_lambdas' use of the queue and the
// list (item E: lambda_take, with_lambda_window, the window's search and
// share, lambda_truncate) with a made body in place of the parsed one.
// Run under Miri in both borrow models.
use super::super::ast_expressions_h::LambdaExpr;
use super::super::ast_h::{CompoundStmt, ExprKind, StmtKind};
use super::super::parser_h::Parser;
use super::super::parser_regions_h::SpeculationBoundary;
use super::super::parser_state_h::ParserFailure;
use super::k3_scope_attack_tests::with_parser;
use super::{
    CommitDeps, LambdaMarks, LambdaQueue, Ps, QueueMark, ReadingLambdas, Staged, StagedParser,
};
use crate::compat::node::RefNode;
use crate::compat::stage::{LiftRefNode, Spec, Speculated};

struct Sharing;
type S<'a> = Staged<'a, (), Sharing>;

fn parse_lambdas<'s, Q: LambdaMarks>(
    mut this: Ps<'_, 's, '_, ()>,
    from: QueueMark<'s, Q>,
) -> Result<(), ParserFailure<()>> {
    let last = this.queue_len(|f| &f.4);
    S::with_lambda_window(&mut this, &from, |this, window| {
        for i in from.len()..last {
            let deferred = S::lambda_take(&this, &from, i);
            if let Some(body) = window.shared_body(deferred.begin) {
                deferred.lambda.fill_child(|l| &l.body, body);
                continue;
            }
            let body = S::node::<CompoundStmt>(&this, StmtKind::Compound, 7)?.publish();
            deferred.lambda.fill_child(|l| &l.body, Some(body));
            window.share(&this, deferred.begin, body)?;
        }
        Ok::<(), ParserFailure<()>>(())
    })?;
    S::lambda_truncate(&this, from);
    Ok(())
}

impl<'a> CommitDeps<'a, ()> for Sharing {
    fn parse_deferred_lambdas<'s>(
        this: Ps<'_, 's, 'a, ()>,
        from: QueueMark<'s, LambdaQueue>,
    ) -> Result<(), ParserFailure<()>> {
        parse_lambdas(this, from)
    }
    fn parse_deferred_reading_lambdas<'s>(
        this: Ps<'_, 's, 'a, ()>,
        from: QueueMark<'s, ReadingLambdas>,
    ) -> Result<(), ParserFailure<()>> {
        parse_lambdas(this, from)
    }
}

/// Defers a lambda (at token 0, as every lambda of the test parser).
fn defer<'s>(r: &mut Ps<'_, 's, '_, ()>) -> RefNode<'s, LambdaExpr> {
    let start = S::lambda_start(r);
    let (lambda, late) = S::node::<LambdaExpr>(r, ExprKind::Lambda, 5)
        .unwrap()
        .publish_late(|l| l);
    let scope = r.st().scopes().current();
    S::defer_lambda(r, start, late, scope).unwrap();
    RefNode::from_ref(lambda.get())
}

fn stopped(attempt: impl FnOnce()) -> bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(attempt)).is_err()
}

/// A reading's own commit shares its bodies without undo entries, and
/// the next reading takes them; a commit below a speculation boundary
/// (a class body inside the reading) shares with an undo entry, and the
/// reading's rewind takes the body back out (it lies in a block the
/// rewind frees), so the next reading that meets the same lambda gets
/// no body rather than the freed one.
#[test]
fn shared_bodies_follow_their_regions_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        S::with_shared_bodies(&mut p, |mut p, readings| {
            let mut taken = Vec::new();
            for round in 0..2 {
                let out =
                    S::reading::<LiftRefNode<LambdaExpr>, ()>(p.rb(), readings, |mut q, _| {
                        Ok(Speculated::Kept(defer(&mut q)))
                    });
                let Ok(Speculated::Kept(lambda)) = out else {
                    panic!("kept")
                };
                taken.push(lambda.get().body.ptr());
                assert!(!taken[round].is_null());
                assert_eq!(super::table_lens(&p).2, 0);
            }
            assert_eq!(taken[0], taken[1]);
        });
        assert!(super::table_lens(&p).3);
    });
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        S::with_shared_bodies(&mut p, |mut p, readings| {
            for keep in [false, true] {
                let out =
                    S::reading::<LiftRefNode<LambdaExpr>, ()>(p.rb(), readings, |mut q, _| {
                        for _ in 0..1000 {
                            S::node::<CompoundStmt>(&q, StmtKind::Compound, 1)?.publish();
                        }
                        let boundary = SpeculationBoundary::new(q.cells());
                        let inner =
                            S::tentative::<LiftRefNode<LambdaExpr>, ()>(q.rb(), |mut r, _| {
                                Ok(Speculated::Kept(defer(&mut r)))
                            })?;
                        drop(boundary);
                        let Speculated::Kept(lambda) = inner else {
                            panic!("kept")
                        };
                        assert_eq!(lambda.get().body.is_null(), keep);
                        assert_eq!(super::table_lens(&q).2, usize::from(!keep));
                        Ok(if keep {
                            Speculated::Kept(lambda)
                        } else {
                            Speculated::Rewound(())
                        })
                    });
                assert!(out.is_ok());
                assert_eq!(super::table_lens(&p).2, 0);
            }
        });
    });
}

/// The cell is put back when a reading's body or the list's body
/// panics, and a panic in a nested region leaves no entry behind.
#[test]
fn shared_bodies_guards_on_unwind_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        assert!(stopped(|| {
            S::with_shared_bodies(&mut p, |_, _| panic!("in the list's body"))
        }));
        assert!(super::table_lens(&p).3);
        assert!(stopped(|| {
            S::with_shared_bodies(&mut p, |mut p, readings| {
                let _ = S::reading::<(), ()>(p.rb(), readings, |mut q, _| {
                    let boundary = SpeculationBoundary::new(q.cells());
                    let _ = S::tentative::<LiftRefNode<LambdaExpr>, ()>(q.rb(), |mut r, _| {
                        Ok(Speculated::Kept(defer(&mut r)))
                    })?;
                    drop(boundary);
                    panic!("in the reading")
                });
            })
        }));
        assert_eq!(super::table_lens(&p), (0, 0, 0, true));
    });
}
