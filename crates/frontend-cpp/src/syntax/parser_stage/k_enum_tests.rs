// Requests S-8 and S-13 over a real parser. S-8: the staged push_enum
// records a published EnumSpecifier that enum_definition finds, kept
// and rewound regions (nested too) keep or empty its entry, members
// written after the push are seen through the table, and the root hook
// empties the table (a scope of an earlier root then finds nothing, or
// the new root's entry at its index). S-13: append_picked's in-order
// filter and into_member's appends at the published record. Run under
// Miri in both borrow models.
use super::super::ast_declarations_h::EnumSpecifier;
use super::super::ast_h::{Attribute, AttributeKind};
use super::super::name_scopes_h::ScopeRef;
use super::super::parser_h::Parser;
use super::k_lift_tests::NoLambdas;
use super::k3_scope_attack_tests::with_parser;
use super::{AttributeChain, FreshAttributes, Ps, Staged};
use crate::compat::arena_slice::ArenaSlice;
use crate::compat::node::{DraftNode, RefNode};
use crate::compat::stage::{Spec, Speculated};
use std::cell::Cell;

type S<'a> = Staged<'a, (), NoLambdas>;

fn definition<'s>(p: &Ps<'_, 's, '_, ()>, location: u32) -> RefNode<'s, EnumSpecifier> {
    let mut draft = S::draft::<EnumSpecifier>(p).unwrap();
    draft.set(|e| &e.has_body, true);
    draft.set(|e| &e.location, location);
    draft.publish_ref()
}

fn location_of<'a>(p: &Ps<'_, '_, 'a, ()>, scope: ScopeRef<'a>) -> Option<u32> {
    S::enum_definition(p, scope).map(|d| d.get().location)
}

#[test]
fn staged_push_enum_regions_and_root_clear_pass_miri() {
    with_parser(|parser, name| {
        let kept = Cell::new(None);
        let rewound = Cell::new(None);
        let nested = Cell::new(None);
        let outer;
        {
            let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
            let name = p.host().state.table_identifier(name);
            let first = definition(&p, 1);
            outer = S::push_enum(&p, Some(name), Some(first)).unwrap();
            let opaque = S::push_enum(&p, Some(name), None).unwrap();
            assert_eq!(location_of(&p, outer), Some(1));
            assert_eq!(location_of(&p, opaque), None);
            // A member written after the push, through its cell.
            first.get().trailing_comma.set(true);
            assert!(
                S::enum_definition(&p, outer)
                    .unwrap()
                    .get()
                    .trailing_comma
                    .get()
            );
            let out = S::tentative::<(), ()>(p.rb(), |q, _| {
                kept.set(Some(
                    S::push_enum(&q, None, Some(definition(&q, 2))).unwrap(),
                ));
                Ok(Speculated::Kept(()))
            });
            assert!(out.is_ok());
            assert_eq!(location_of(&p, kept.get().unwrap()), Some(2));
            let out = S::tentative::<(), ()>(p.rb(), |q, _| {
                let scope = S::push_enum(&q, None, Some(definition(&q, 3))).unwrap();
                assert_eq!(location_of(&q, scope), Some(3));
                rewound.set(Some(scope));
                Ok(Speculated::Rewound(()))
            });
            assert!(out.is_ok());
            assert_eq!(location_of(&p, rewound.get().unwrap()), None);
            // A kept inner region's entry goes with its rewound enclosing one.
            let out = S::tentative::<(), ()>(p.rb(), |mut q, _| {
                let inner = S::tentative::<(), ()>(q.rb(), |r, _| {
                    nested.set(Some(
                        S::push_enum(&r, None, Some(definition(&r, 4))).unwrap(),
                    ));
                    Ok(Speculated::Kept(()))
                });
                assert!(inner.is_ok());
                assert_eq!(location_of(&q, nested.get().unwrap()), Some(4));
                Ok(Speculated::Rewound(()))
            });
            assert!(out.is_ok());
            assert_eq!(location_of(&p, nested.get().unwrap()), None);
            assert_eq!(location_of(&p, outer), Some(1));
            assert_eq!(location_of(&p, kept.get().unwrap()), Some(2));
        }
        // The next root empties the table.
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        assert_eq!(location_of(&p, outer), None);
        assert_eq!(location_of(&p, kept.get().unwrap()), None);
        let fresh = S::push_enum(&p, None, Some(definition(&p, 5))).unwrap();
        assert_eq!(location_of(&p, fresh), Some(5));
        // The earlier root's first scope has the same index (checked):
        // it finds this root's entry. A parse takes one root.
        assert_eq!(location_of(&p, outer), Some(5));
    });
}

fn attribute<'s>(
    p: &Ps<'_, 's, '_, ()>,
    location: u32,
    kind: AttributeKind,
) -> DraftNode<'s, Attribute> {
    let mut draft = S::draft::<Attribute>(p).unwrap();
    draft.set(|a| &a.location, location);
    draft.set(|a| &a.kind, kind);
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

#[test]
fn enum_attribute_filter_and_end_appends_pass_miri() {
    with_parser(|parser, _| {
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        // C++ collect_attributes(&attributes) into a local list.
        let mut fresh = FreshAttributes::new();
        let mut nodes = Vec::new();
        for (location, kind) in [
            (1, AttributeKind::AbiTag),
            (2, AttributeKind::Weak),
            (3, AttributeKind::Packed),
            (4, AttributeKind::Weak),
            (5, AttributeKind::AbiTag),
        ] {
            nodes.push(fresh.append(attribute(&p, location, kind)));
        }
        let mut picked = AttributeChain::new();
        picked.append_picked(&p, fresh, |a| {
            a.kind == AttributeKind::AbiTag || a.kind == AttributeKind::Packed
        });
        assert_eq!(locations(picked.head()), [1, 3, 5]);
        // The dropped ones keep their `next`: 2 still links to 3, 4 to 5.
        assert_eq!(locations(Some(nodes[1])), [2, 3, 5]);
        assert_eq!(locations(Some(nodes[3])), [4, 5]);
        // The specifier takes the list before publication, then the end
        // attributes are appended at the published record.
        let mut draft = S::draft::<EnumSpecifier>(&p).unwrap();
        draft.set_ref_cell(|e| &e.attributes, picked.head());
        let (specifier, late) = draft.publish_late(|e| e);
        let mut end = picked.into_member(late.member_fill(|e| &e.attributes));
        end.append(attribute(&p, 6, AttributeKind::Weak));
        end.append(attribute(&p, 7, AttributeKind::Weak));
        assert_eq!(locations(specifier.get().attributes.get()), [1, 3, 5, 6, 7]);
        // Nothing picked: the end attributes go into the member itself.
        let mut fresh = FreshAttributes::new();
        fresh.append(attribute(&p, 8, AttributeKind::Weak));
        let mut picked = AttributeChain::new();
        picked.append_picked(&p, fresh, |a| a.kind == AttributeKind::AbiTag);
        assert!(picked.is_empty());
        let mut draft = S::draft::<EnumSpecifier>(&p).unwrap();
        draft.set_ref_cell(|e| &e.attributes, picked.head());
        let (specifier, late) = draft.publish_late(|e| e);
        assert!(specifier.get().attributes.get().is_none());
        let mut end = picked.into_member(late.member_fill(|e| &e.attributes));
        end.append(attribute(&p, 9, AttributeKind::Weak));
        assert_eq!(locations(specifier.get().attributes.get()), [9]);
        // The enumerator list is written after the push too.
        assert!(specifier.get().enumerators.empty());
        late.fill_list(|e| &e.enumerators, ArenaSlice::empty());
        assert!(specifier.get().enumerators.empty());
    });
}
