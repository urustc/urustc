// Request S-9: the class body's run scope over a real parser. A rewind
// gives back the block its runs took, counts itself and refuses a run
// handle made before it (queue and replay); a scope not asked to rewind
// leaves the arena; nested scopes, and a scope inside a replay; a rewind
// with a body still queued stops. Run under Miri in both borrow models.
use super::super::ast_declarations_h::FunctionDecl;
use super::super::ast_h::DeclKind;
use super::super::parser_h::Parser;
use super::k3_scope_attack_tests::with_parser;
use super::{ParserFailure, Ps, QueuedBody, Staged, StagedParser};
use crate::compat::node::LateRecord;
use crate::compat::stage::Spec;

type S<'a> = Staged<'a, (), ()>;
type F = ParserFailure<()>;

fn stopped(attempt: impl FnOnce()) -> bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(attempt)).is_err()
}

/// Empty captures (one token slot each), enough to take another block.
fn fill(p: &mut Ps<'_, '_, '_, ()>) -> Result<(), F> {
    for _ in 0..1000 {
        S::capture_run(p, |_| Ok(true))?;
    }
    Ok(())
}

fn body<'s>(
    p: &Ps<'_, 's, '_, ()>,
    location: u32,
) -> Result<LateRecord<'s, super::super::ast_declarations_h::FunctionBody>, F> {
    Ok(S::node::<FunctionDecl>(p, DeclKind::Function, location)?
        .publish_late(|d| &d.body)
        .1)
}

fn queue(p: &mut Ps<'_, '_, '_, ()>, location: u32) -> Result<(), F> {
    let target = body(p, location)?;
    let run = S::capture_run(p, |_| Ok(true))?.unwrap();
    let scope = p.st().scopes().current();
    S::defer_body(p, QueuedBody::new(target, run, scope, false))?;
    Ok(())
}

#[test]
fn rewind_frees_counts_and_refuses_old_runs_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let old = S::capture_run(&mut p, |_| Ok(true)).unwrap().unwrap();
        let target = body(&p, 1).unwrap();
        let before = p.runs(|f| &f.6).bytes_reserved();
        let rewinds = p.runs(|f| &f.6).rewinds();
        S::run_scope(&mut p, |mut q| {
            S::capture_run(&mut q, |_| Ok(true))?;
            Ok::<_, F>(((), false))
        })
        .unwrap();
        assert_eq!(p.runs(|f| &f.6).rewinds(), rewinds);
        let (inner, peak) = S::run_scope(&mut p, |mut q| {
            fill(&mut q)?;
            let run = S::capture_run(&mut q, |_| Ok(true))?.unwrap();
            Ok::<_, F>(((run, q.runs(|f| &f.6).bytes_reserved()), true))
        })
        .unwrap();
        assert!(peak > before);
        assert_eq!(p.runs(|f| &f.6).bytes_reserved(), before);
        assert_eq!(p.runs(|f| &f.6).rewinds(), rewinds + 1);
        assert!(stopped(|| {
            let _ = S::with_replayed_run(&mut p, &old, |_| ());
        }));
        assert!(stopped(|| {
            let _ = S::with_replayed_run(&mut p, &inner, |_| ());
        }));
        let scope = p.st().scopes().current();
        assert!(stopped(|| {
            let _ = S::defer_body(&p, QueuedBody::new(target, old, scope, false));
        }));
        assert_eq!(S::deferred_len(&p), 0);
        let fresh = S::capture_run(&mut p, |_| Ok(true)).unwrap().unwrap();
        S::with_replayed_run(&mut p, &fresh, |_| ()).unwrap();
    });
}

#[test]
fn nested_scopes_and_a_scope_inside_a_replay_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let rewinds = p.runs(|f| &f.6).rewinds();
        S::run_scope(&mut p, |mut q| {
            let outer = S::capture_run(&mut q, |_| Ok(true))?.unwrap();
            S::run_scope(&mut q, |mut r| {
                fill(&mut r)?;
                Ok::<_, F>(((), true))
            })?;
            assert!(stopped(|| {
                let _ = S::with_replayed_run(&mut q, &outer, |_| ());
            }));
            Ok::<_, F>(((), true))
        })
        .unwrap();
        assert_eq!(p.runs(|f| &f.6).rewinds(), rewinds + 2);
        let run = S::capture_run(&mut p, |_| Ok(true)).unwrap().unwrap();
        S::with_replayed_run(&mut p, &run, |mut q| {
            S::run_scope(&mut q, |mut r| {
                fill(&mut r)?;
                Ok::<_, F>(((), true))
            })
            .unwrap();
        })
        .unwrap();
        assert_eq!(p.runs(|f| &f.6).rewinds(), rewinds + 3);
    });
}

#[test]
fn rewind_with_a_body_still_queued_stops_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let first = S::deferred_mark(&p);
        S::run_scope(&mut p, |mut q| {
            queue(&mut q, 1)?;
            S::deferred_truncate(&q, first);
            Ok::<_, F>(((), true))
        })
        .unwrap();
        assert!(stopped(|| {
            let _ = S::run_scope(&mut p, |mut q| {
                queue(&mut q, 2)?;
                Ok::<_, F>(((), true))
            });
        }));
    });
}
