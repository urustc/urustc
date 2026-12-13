// The root hook (step K, item B.3): the tables, the undo log and the
// shared-bodies cell do not outlive a root borrow. A second parser's
// syntax is recorded in the first parser's tables at a root whose brand
// unified with the second's (including entries in a kept region); the second parser dies; the first parser's next root
// finds the tables empty, and a stale record number stops the program
// before it can read the dead syntax.
use super::super::ast_h::*;
use super::super::identifier_table_h::Identifier;
use super::super::name_scopes_h::ScopeKind;
use super::super::parser_h::Parser;
use super::super::parser_state_h::ParserState;
use super::k3_scope_attack_tests::with_parser;
use super::{PrefixArguments, Ps, Staged, StagedParser};
use crate::compat::node::{DraftVal, RefNode};
use crate::compat::stage::{Spec, Speculated};
use crate::compat::zeroed::Zeroed;
use std::ptr;

type S<'a> = Staged<'a, (), ()>;

fn stopped(attempt: impl FnOnce()) -> bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(attempt)).is_err()
}

/// A template-id from another parser contributes a specialization
/// record and a fixed base with the same argument.
fn record_foreign<'s>(p: &Ps<'_, 's, '_, ()>, n: RefNode<'s, Name>) -> u8 {
    let state = &p.host().state;
    let class_scope = state.scopes_.push_unnamed(ScopeKind::Class).unwrap();
    let templ = state.scopes_.push_unnamed(ScopeKind::Class).unwrap();
    let args = ArenaSlice::from_list_link(&n.get().last_component().arguments);
    S::record_fixed_base(p, class_scope, templ, args).unwrap();
    S::specialization_record(p, n).unwrap()
}

fn foreign_name<'s>(p: &Ps<'_, 's, '_, ()>) -> RefNode<'s, Name> {
    for _ in 0..1000 {
        S::draft::<Name>(p).unwrap();
    }
    template_id(p, 0)
}

fn template_id<'s>(p: &Ps<'_, 's, '_, ()>, value: u32) -> RefNode<'s, Name> {
    let mut arg = DraftVal::<TemplateArgument>::zeroed();
    arg.as_ref().fixed_value.set(value);
    arg.set(|a| &a.pack, value == 0);
    let args = p.arena().copy_drafts([arg]).unwrap();
    let mut component = DraftVal::<NameComponent>::zeroed();
    component.update_tagged_head(
        |c| &c.head,
        |h| {
            h.kind = NameComponentKind::Identifier;
            h.has_arguments = true;
        },
    );
    component.set_list(|c| &c.arguments, args);
    let components = p.arena().copy_drafts([component]).unwrap();
    let mut draft = S::draft::<Name>(p).unwrap();
    draft.set_list(|n| &n.components, components);
    draft.publish_ref()
}

#[test]
fn staged_tables_follow_their_regions_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let class_scope = p.st().scopes().push_unnamed(ScopeKind::Class).unwrap();
        let templ = p.st().scopes().push_unnamed(ScopeKind::Class).unwrap();
        for keep in [false, true, false] {
            let out = p.rb().speculate::<(), (), ()>(
                |q, _| {
                    for _ in 0..1000 {
                        super::Staged::<(), ()>::draft::<Name>(&q).unwrap();
                    }
                    let name = template_id(&q, 7);
                    let record = S::specialization_record(&q, name).unwrap();
                    assert_ne!(record, 0);
                    let arguments = q
                        .arena()
                        .copy_drafts([DraftVal::<TemplateArgument>::zeroed()])
                        .unwrap();
                    S::record_fixed_base(&q, class_scope, templ, arguments).unwrap();
                    Ok(if keep {
                        Speculated::Kept(())
                    } else {
                        Speculated::Rewound(())
                    })
                },
                |_, _| Ok(()),
            );
            assert!(out.is_ok());
        }
        let (records, bases, _, _) = super::table_lens(&p);
        assert_eq!(records, 3);
        assert_eq!(bases, 1);
        assert_eq!(class_scope.fixed_bases.get(), 1);
        let lens: Vec<u32> = (0..3)
            .map(|i| p.tables(|f| &f.5).record(i).len() as u32)
            .collect();
        assert_eq!(lens, [0, 1, 0]);
    });
}

/// A staged producer cannot make a name that outlives its entry: a name
/// without components stops the producer (the C++ precondition).
#[test]
fn staged_record_of_a_name_without_components_stops() {
    with_parser(|parser, _| {
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let empty = S::draft::<Name>(&p).unwrap().publish_ref();
        assert!(stopped(|| {
            let _ = S::specialization_record(&p, empty);
        }));
    });
}

/// Item B.4 with B.3, in safe code: the second parser's template-id is
/// recorded in the first parser's table through the staged producer at
/// a root whose brand unified with the second's; the second parser dies;
/// the first parser's next root reads the stale record number through
/// the staged lookup, which stops (the table is empty).
#[test]
fn staged_records_do_not_outlive_their_root_pass_miri() {
    fn record<'b>(pa: &Ps<'_, 'b, '_, ()>, pb: &Ps<'_, 'b, '_, ()>) -> u8 {
        for _ in 0..1000 {
            super::Staged::<(), ()>::draft::<Name>(pb).unwrap();
        }
        S::specialization_record(pa, template_id(pb, 9)).unwrap()
    }
    with_parser(|a, name| {
        let mut noted = 0;
        with_parser(|b, _| {
            noted = record(&Spec::root(&mut a.0), &Spec::root(&mut b.0));
        });
        assert_eq!(noted, 1);
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut a.0);
        let templ = p.st().scopes().push_unnamed(ScopeKind::Class).unwrap();
        let stale = PrefixArguments::Record(std::num::NonZeroU8::new(noted).unwrap());
        assert!(stopped(|| {
            let _ = S::prefix_parameter_base_lookup(&p, templ, &stale, name, false);
        }));
    });
}

#[test]
fn tables_do_not_outlive_their_root_pass_miri() {
    fn record<'b>(pa: &mut Ps<'_, 'b, '_, ()>, pb: &Ps<'_, 'b, '_, ()>) -> u8 {
        use crate::compat::stage::LiftRefNode;
        let rewound = pa.rb().speculate_with::<LiftRefNode<Name>, (), u8, ()>(
            foreign_name(pb),
            |q, n, _| Ok(Speculated::Rewound(record_foreign(&q, n))),
            |_, _| Ok(()),
        );
        assert!(matches!(rewound, Ok(Speculated::Rewound(1))));
        let record = record_foreign(pa, foreign_name(pb));
        let kept = pa.rb().speculate_with::<LiftRefNode<Name>, (), (), ()>(
            foreign_name(pb),
            |q, n, _| {
                record_foreign(&q, n);
                Ok(Speculated::Kept(()))
            },
            |_, _| Ok(()),
        );
        assert!(kept.is_ok());
        let (records, bases, undo, _) = super::table_lens(pa);
        assert_eq!((records, bases), (3, 2));
        assert!(undo > 0);
        record
    }
    with_parser(|a, name| {
        let mut noted = 0;
        with_parser(|b, _| {
            let mut pa: super::Ps<'_, '_, '_, ()> = Spec::root(&mut a.0);
            noted = S::with_shared_bodies(&mut pa, |mut p, _| {
                assert!(p.tables(|f| &f.5).has_shared());
                record(&mut p, &Spec::root(&mut b.0))
            });
        });

        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut a.0);
        assert_eq!(super::table_lens(&p), (0, 0, 0, true));
        let templ = p.st().scopes().push_unnamed(ScopeKind::Class).unwrap();
        let stale = PrefixArguments::Record(std::num::NonZeroU8::new(noted).unwrap());
        assert!(stopped(|| {
            let _ = S::prefix_parameter_base_lookup(&p, templ, &stale, name, false);
        }));
    });
}

/// Batch 3 of the lanes' kernel requests (S-11): the staged read of a
/// numbered record: a kept region's arguments, the emptied entry of a
/// rewound one, and numbers outside the table (0 and past the end),
/// which stop the program.
#[test]
fn staged_record_arguments_pass_miri() {
    with_parser(|parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let mut numbers = Vec::new();
        for keep in [false, true] {
            let out = p.rb().speculate::<u8, u8, ()>(
                |q, _| {
                    for _ in 0..1000 {
                        super::Staged::<(), ()>::draft::<Name>(&q).unwrap();
                    }
                    let name = template_id(&q, 7 + u32::from(keep));
                    let record = S::specialization_record(&q, name).unwrap();
                    Ok(if keep {
                        Speculated::Kept(record)
                    } else {
                        Speculated::Rewound(record)
                    })
                },
                |_, _| Ok(()),
            );
            match out {
                Ok(Speculated::Kept(record) | Speculated::Rewound(record)) => numbers.push(record),
                Err(()) => panic!(),
            }
        }
        assert_eq!(numbers, [1, 2]);
        assert_eq!(S::specialization_record_arguments(&p, 1).len(), 0);
        let kept = S::specialization_record_arguments(&p, 2);
        let values: Vec<u32> = kept
            .as_slice()
            .iter()
            .map(|a| a.fixed_value.get())
            .collect();
        assert_eq!(values, [8]);
        assert!(stopped(|| {
            let _ = S::specialization_record_arguments(&p, 0);
        }));
        assert!(stopped(|| {
            let _ = S::specialization_record_arguments(&p, 3);
        }));
    });
}
