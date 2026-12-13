// The staged queue forms (step K, item B.2, C 6.4) over a real parser:
// marks, takes, truncation, a region's entries, the replayed run's guard
// and the lambda queue. Run under Miri in both borrow models.
use super::super::ast_declarations_h::FunctionDecl;
use super::super::ast_expressions_h::LambdaExpr;
use super::super::ast_h::{CompoundStmt, DeclKind, ExprKind, StmtKind};
use super::super::parser_h::Parser;
use super::k3_scope_attack_tests::with_parser;
use super::{Ps, QueuedBody, Staged, StagedParser};
use crate::compat::node::{Node, RefNode};
use crate::compat::stage::{LiftRefNode, Spec, Speculated};

type S<'a> = Staged<'a, (), ()>;

fn compound<'s>(p: &Ps<'_, 's, '_, ()>, location: u32) -> Node<'s, CompoundStmt> {
    S::node::<CompoundStmt>(p, StmtKind::Compound, location)
        .unwrap()
        .publish()
}

/// A declaration whose body is queued (C++ make, defer_function_body).
fn defer<'s>(p: &mut Ps<'_, 's, '_, ()>, location: u32) -> RefNode<'s, FunctionDecl> {
    let (decl, body) = S::node::<FunctionDecl>(p, DeclKind::Function, location)
        .unwrap()
        .publish_late(|d| &d.body);
    body.fill_child(|b| &b.body, Some(compound(p, location)));
    let run = S::capture_run(p, |_| Ok(true)).unwrap().unwrap();
    assert_eq!(run.len(), 0);
    let scope = p.st().scopes().current();
    S::defer_body(
        p,
        QueuedBody::new(body, run, scope, location.is_multiple_of(2)),
    )
    .unwrap();
    assert!(decl.get().body.body.is_null());
    RefNode::from_ref(decl.get())
}

fn stopped(attempt: impl FnOnce()) -> bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(attempt)).is_err()
}

#[test]
fn deferred_marks_and_takes_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let first = S::deferred_mark(&p);
        assert_eq!(first.len(), 0);
        assert!(S::capture_run(&mut p, |_| Ok(false)).unwrap().is_none());
        let a = defer(&mut p, 10);
        let b = defer(&mut p, 11);
        let later = S::deferred_mark(&p);
        assert_eq!(S::deferred_len(&p), 2);
        for (index, decl) in [(0, a), (1, b)] {
            let entry = S::deferred_take(&p, &first, index);
            assert_eq!(entry.allow_ctor_initializer, index == 0);
            let filled = compound(&p, 20 + index as u32);
            entry.target.fill_child(|t| &t.body, Some(filled));
            assert_eq!(decl.get().body.body.get(), Some(filled));
        }
        assert!(stopped(|| {
            let _ = S::deferred_take(&p, &first, 2);
        }));
        assert!(stopped(|| {
            let _ = S::deferred_take(&p, &later, 1);
        }));
        S::deferred_truncate(&p, first);
        assert_eq!(S::deferred_len(&p), 0);
        assert!(S::capture_run(&mut p, |_| Err(crate::compat::BadAlloc.into())).is_err());
    });
}

#[test]
fn region_entries_go_with_the_region_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let outer = S::deferred_mark(&p);
        defer(&mut p, 1);
        for round in 0..2u32 {
            let kept = p.rb().speculate::<LiftRefNode<FunctionDecl>, (), ()>(
                |mut q, _| {
                    let inner = S::deferred_mark(&q);
                    let decl = defer(&mut q, 2);
                    for i in 0..300 {
                        compound(&q, 100 + i);
                    }
                    let entry = S::deferred_take(&q, &inner, inner.len());
                    entry.target.fill_child(|t| &t.body, Some(compound(&q, 3)));
                    Ok(if round == 0 {
                        Speculated::Rewound(())
                    } else {
                        Speculated::Kept(decl)
                    })
                },
                |_, _| Ok(()),
            );
            assert_eq!(S::deferred_len(&p), 1 + round as usize);
            if let Ok(Speculated::Kept(decl)) = kept {
                assert_eq!(decl.get().body.body.get().unwrap().get().base_.location, 3);
                let entry = S::deferred_take(&p, &outer, 1);
                let filled = compound(&p, 4);
                entry.target.fill_child(|t| &t.body, Some(filled));
                assert_eq!(decl.get().body.body.get(), Some(filled));
            }
        }
    });
}

/// A body of a second parser queued at a root of the first whose brand
/// unified with the second's; the second parser dies; then a mark from a
/// third parser whose root brand unified with the first parser's next
/// root: the entry is gone (rooted empties the queues), so the take
/// stops instead of filling the dead record.
#[test]
fn queue_entries_do_not_outlive_their_root_pass_miri() {
    fn defer_foreign<'b>(pa: &mut Ps<'_, 'b, '_, ()>, pb: &Ps<'_, 'b, '_, ()>) {
        for i in 0..300 {
            compound(pb, i);
        }
        let (_, body) = S::node::<FunctionDecl>(pb, DeclKind::Function, 1)
            .unwrap()
            .publish_late(|d| &d.body);
        let run = S::capture_run(pa, |_| Ok(true)).unwrap().unwrap();
        let scope = pa.st().scopes().current();
        S::defer_body(pa, QueuedBody::new(body, run, scope, false)).unwrap();
        assert_eq!(S::deferred_len(pa), 1);
    }
    fn take_with<'b>(pa: &Ps<'_, 'b, '_, ()>, pc: &Ps<'_, 'b, '_, ()>) -> bool {
        let foreign = S::deferred_mark(pc);
        assert_eq!(foreign.len(), 0);
        assert_eq!(S::deferred_len(pa), 0);
        stopped(|| {
            let entry = S::deferred_take(pa, &foreign, 0);
            entry.target.fill_child(|t| &t.body, None);
        })
    }
    with_parser(|a, _| {
        with_parser(|b, _| {
            defer_foreign(&mut Spec::root(&mut a.0), &Spec::root(&mut b.0));
        });
        with_parser(|c, _| {
            assert!(take_with(&Spec::root(&mut a.0), &Spec::root(&mut c.0)));
        });
    });
}

#[test]
fn replayed_run_is_popped_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        defer(&mut p, 1);
        let first = S::deferred_mark(&p);
        let _ = first;
        let all = super::QueueMark::<super::BodyQueue> {
            len: 0,
            _brand: std::marker::PhantomData,
        };
        let entry = S::deferred_take(&p, &all, 0);
        let before = p.st().tokens().position();
        let inside =
            S::with_replayed_run(&mut p, entry.run(), |mut q| q.st().tokens().position()).unwrap();
        assert_eq!(inside, 0);
        assert_eq!(p.st().tokens().position(), before);
        assert!(stopped(|| {
            let _ = S::with_replayed_run(&mut p, entry.run(), |_| panic!("in the run"));
        }));
        assert_eq!(p.st().tokens().position(), before);
    });
}

#[test]
fn lambda_queue_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        for round in 0..2u32 {
            let before = p.queue_len(|f| &f.4);
            let kept = p.rb().speculate::<LiftRefNode<LambdaExpr>, (), ()>(
                |mut q, _| {
                    let start = S::lambda_start(&q);
                    let (lambda, late) = S::node::<LambdaExpr>(&q, ExprKind::Lambda, 5)
                        .unwrap()
                        .publish_late(|l| l);
                    late.fill_child(|l| &l.body, Some(compound(&q, 6)));
                    let scope = q.st().scopes().current();
                    S::defer_lambda(&q, start, late, scope).unwrap();
                    assert!(lambda.get().body.is_null());
                    assert_eq!(q.queue_len(|f| &f.4), before + 1);
                    Ok(if round == 0 {
                        Speculated::Rewound(())
                    } else {
                        Speculated::Kept(RefNode::from_ref(lambda.get()))
                    })
                },
                |_, _| Ok(()),
            );
            assert_eq!(p.queue_len(|f| &f.4), before + round as usize);
            assert!(kept.is_ok());
        }
    });
}

/// The lambda take (item E): entries at or past the mark, the body
/// filled through the entry's token, the program stopped below the mark
/// or past the end; a rewind and a truncation.
#[test]
fn lambda_takes_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let first = S::lambda_mark(&p);
        let mut lambdas = Vec::new();
        for location in [5, 6] {
            let start = S::lambda_start(&p);
            let (lambda, late) = S::node::<LambdaExpr>(&p, ExprKind::Lambda, location)
                .unwrap()
                .publish_late(|l| l);
            let scope = p.st().scopes().current();
            S::defer_lambda(&p, start, late, scope).unwrap();
            lambdas.push(RefNode::from_ref(lambda.get()));
        }
        let later = S::lambda_mark(&p);
        for (index, lambda) in lambdas.iter().enumerate() {
            let entry = S::lambda_take(&p, &first, index);
            assert_eq!(entry.begin, entry.end);
            let body = compound(&p, 20 + index as u32);
            entry.lambda.fill_child(|l| &l.body, Some(body));
            assert_eq!(lambda.get().body.get(), Some(body));
        }
        assert!(stopped(|| {
            let _ = S::lambda_take(&p, &first, 2);
        }));
        assert!(stopped(|| {
            let _ = S::lambda_take(&p, &later, 1);
        }));
        let position = p.st().tokens().position();
        p.st().tokens().rewind(position + 3);
        assert_eq!(p.st().tokens().position(), position + 3);
        p.st().tokens().rewind(position);
        S::lambda_truncate(&p, first);
        assert_eq!(p.queue_len(|f| &f.4), 0);
    });
}
