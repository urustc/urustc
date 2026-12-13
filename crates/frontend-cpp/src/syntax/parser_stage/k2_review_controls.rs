// Regression tests for enum definition rollback, nested commit
// ordering and detached scope logs.
use super::super::ast_h::*;
use super::super::name_scopes_h::{NameBinding, NameCategory, ScopeKind, ScopeRef};
use super::super::parser_h::Parser;
use super::super::parser_state_h::{Checkpoint, ParserState};
use super::k3_scope_attack_tests::with_parser;
use crate::compat::stage::{Spec, Speculated};
use crate::compat::zeroed::Zeroed;
use std::ptr;

/// Syntax requests made first: more than the arena's first block, so the
/// recorded syntax sits in a block the region's restore frees.
const FILLER: usize = 1000;

fn fill(p: &super::Ps<'_, '_, '_, ()>) {
    for _ in 0..FILLER {
        super::Staged::<(), ()>::draft::<Name>(p).unwrap();
    }
}

fn record_enum<'a>(p: &super::Ps<'_, '_, 'a, ()>) -> ScopeRef<'a> {
    let mut definition = super::Staged::<(), ()>::draft::<EnumSpecifier>(p).unwrap();
    definition.set(|d| &d.has_body, true);
    super::Staged::<(), ()>::push_enum(p, None, Some(definition.publish_ref())).unwrap()
}

fn has_definition<'a>(p: &super::Ps<'_, '_, 'a, ()>, scope: ScopeRef<'a>) -> bool {
    super::Staged::<(), ()>::enum_definition(p, scope).is_some()
}

fn commit_hook<'a>(
    this: super::Ps<'_, '_, 'a, ()>,
    checkpoint: &super::Saved<Parser<'a, ()>>,
) -> Result<(), ()> {
    this.host()
        .state
        .commit(&checkpoint.state, || this.queue_len(|f| &f.4), |_| Ok(()))
        .map_err(|_| ())
}

// a0: after the restore, the kernel's own read path says None.
#[test]
fn kr2_a0_enum_control_pass() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let out = p.rb().speculate::<(), _, ()>(
            |q, _| {
                fill(&q);
                Ok(Speculated::Rewound(record_enum(&q)))
            },
            |_, _| Ok(()),
        );
        let Ok(Speculated::Rewound(scope)) = out else {
            panic!()
        };
        assert!(!has_definition(&p, scope));
    });
}

// e1: detach a region's scope-log changes into a caller vector, rewind the
// region, reattach them and read the scope (the scope arena is never
// rewound, step F4).
#[test]
fn kr2_e1_detach_reattach_pass() {
    with_parser(|parser, name| {
        let mut changes = Vec::new();
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let changes_ref = &mut changes;
        let out = p.rb().speculate::<(), _, ()>(
            |q, _| {
                let state = &q.host().state;
                fill(&q);
                let mark = state.scopes_.log_mark();
                for _ in 0..400 {
                    state.scopes_.push_unnamed(ScopeKind::Block).unwrap();
                }
                let scope = state.scopes_.push_unnamed(ScopeKind::Class).unwrap();
                let binding = NameBinding::with_category(
                    NameCategory::Type,
                    false,
                    Some(scope),
                    false,
                    false,
                );
                let current = state.scopes_.current();
                state.scopes_.declare_ident(current, name, binding).unwrap();
                state.scopes_.detach(mark, changes_ref).unwrap();
                Ok(Speculated::Rewound(current))
            },
            |_, _| Ok(()),
        );
        let Ok(Speculated::Rewound(current)) = out else {
            panic!()
        };
        let state = &p.host().state;
        state.scopes_.reattach(&changes, 0, changes.len()).unwrap();
        let scope = state
            .scopes_
            .own_ident(current, name)
            .scope
            .expect("reattached");
        assert_eq!(scope.depth.get(), 401);
        assert_eq!(scope.parent.get().map(|s| s.depth.get()), Some(400));
    });
}

// s1: the undo stamps in nested and sibling orders.
#[test]
fn kr2_s1_orders_pass() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        // (1) outer rewound { A; inner kept { B }; C }: all undone.
        let out = p.rb().speculate::<(), _, ()>(
            |mut q, _| {
                let a = record_enum(&q);
                q.rb().speculate::<(), (), ()>(
                    |r, _| {
                        record_enum(&r);
                        Ok(Speculated::Kept(()))
                    },
                    commit_hook,
                )?;
                let c = record_enum(&q);
                Ok(Speculated::Rewound((a, c)))
            },
            commit_hook,
        );
        let Ok(Speculated::Rewound((a, c))) = out else {
            panic!()
        };
        assert!(!has_definition(&p, a));
        assert!(!has_definition(&p, c));
        assert_eq!(p.tables(|f| &f.5).undo_count(), 0);
        // (2) outer kept { A; sibling kept { B }; sibling rewound { C }; D }:
        // only C undone.
        let mut seen = Vec::new();
        let seen_ref = &mut seen;
        let out = p.rb().speculate::<(), (), ()>(
            |mut q, _| {
                seen_ref.push(record_enum(&q));
                let mut b = None;
                q.rb().speculate::<(), (), ()>(
                    |r, _| {
                        b = Some(record_enum(&r));
                        Ok(Speculated::Kept(()))
                    },
                    commit_hook,
                )?;
                seen_ref.push(b.unwrap());
                let mut c = None;
                q.rb().speculate::<(), (), ()>(
                    |r, _| {
                        c = Some(record_enum(&r));
                        Ok(Speculated::Rewound(()))
                    },
                    commit_hook,
                )?;
                seen_ref.push(c.unwrap());
                seen_ref.push(record_enum(&q));
                Ok(Speculated::Kept(()))
            },
            commit_hook,
        );
        assert!(matches!(out, Ok(Speculated::Kept(()))));
        let live: Vec<bool> = seen.iter().map(|s| has_definition(&p, *s)).collect();
        assert_eq!(live, vec![true, true, false, true]);
        // (3) a later sibling after a kept region: the kept region's
        // entries survive the sibling's rewind.
        let mut kept_scope = None;
        let _ = p.rb().speculate::<(), (), ()>(
            |r, _| {
                kept_scope = Some(record_enum(&r));
                Ok(Speculated::Kept(()))
            },
            commit_hook,
        );
        let _ = p.rb().speculate::<(), (), ()>(
            |r, _| {
                record_enum(&r);
                Ok(Speculated::Rewound(()))
            },
            commit_hook,
        );
        assert!(has_definition(&p, kept_scope.unwrap()));
    });
}

// Batch 3 of the lanes' kernel requests: the branded read of an enum
// scope's definition (D2, parse_using's `using enum`).
#[test]
fn staged_enum_definition_read_pass_miri() {
    type S<'a> = super::Staged<'a, (), ()>;
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let scope = record_enum(&p);
        let definition = S::enum_definition(&p, scope).expect("recorded");
        assert!(definition.get().has_body);
        let out = p.rb().speculate::<(), _, ()>(
            |q, _| {
                fill(&q);
                Ok(Speculated::Rewound(record_enum(&q)))
            },
            |_, _| Ok(()),
        );
        let Ok(Speculated::Rewound(rewound)) = out else {
            panic!()
        };
        assert!(S::enum_definition(&p, rewound).is_none());
        let other = p
            .host()
            .state
            .scopes_
            .push_unnamed(ScopeKind::Block)
            .unwrap();
        assert!(S::enum_definition(&p, other).is_none());
    });
}
