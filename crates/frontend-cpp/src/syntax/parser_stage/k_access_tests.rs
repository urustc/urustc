// Batch 1 of the lanes' kernel requests: the state and stream forwarders
// over a real parser; run under Miri in both borrow models.
use super::super::ast_names_h::Name;
use super::super::name_scopes_h::{NameCategory, ScopeKind};
use super::super::parser_h::Parser;
use super::super::parser_state_h::AttributeTokenRef;
use super::k3_scope_attack_tests::with_parser;
use super::{Ps, Staged};
use crate::compat::node::RefNode;
use crate::compat::stage::Spec;
use std::ptr;

type S<'a> = Staged<'a, (), ()>;

fn name<'s>(p: &Ps<'_, 's, '_, ()>, location: u32) -> RefNode<'s, Name> {
    let mut draft = S::draft::<Name>(p).unwrap();
    draft.set(|n| &n.location, location);
    draft.publish_ref()
}

#[test]
fn state_forwarders_pass_miri() {
    with_parser(|parser, ident| {
        let p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let state = &p.host().state;
        let tokens = state.tokens();
        assert!(tokens.spelling_at(0).is_ok_and(<[u8]>::is_empty));
        assert_eq!(tokens.unit_position(), 0);
        let _ = tokens.visibility_at(0);
        let _ = tokens.pack_at(0);
        assert!(
            tokens
                .tok_ident(0)
                .is_ok_and(|(token, identifier)| token.is_end() && identifier.is_none())
        );
        tokens.retain();
        tokens.release();
        let mut pragmas = p.host().c_float_pragmas_.get();
        assert!(tokens.apply_c_float_pragmas(&mut pragmas).is_ok());
        let Ok(interned) = state.intern_bytes(b"k3name") else {
            panic!("intern")
        };
        assert!(ptr::eq(interned, ident));
        assert!(ptr::eq(
            state.unnamed_namespace(),
            state.unnamed_namespace_ident()
        ));
        assert!(state.class_name_top().is_none());
        assert!(state.push_class_name(Some(interned)).is_ok());
        assert!(state.class_name_top().is_some_and(|id| ptr::eq(id, ident)));
        assert!(state.push_class_name(None).is_ok());
        assert!(state.class_name_top().is_none());
        let outer = state.scopes_.current();
        let Ok(scope) = state
            .scopes_
            .push_named(ScopeKind::Namespace, Some(interned))
        else {
            panic!("push")
        };
        assert!(scope.name.is_some_and(|id| ptr::eq(id, ident)));
        state.scopes_.set_current(outer);
        assert!(S::statement_conflict_name(&p).is_none());
        S::set_statement_conflict(&p, name(&p, 5), 0, NameCategory::Type, 0);
        assert_eq!(
            S::statement_conflict_name(&p).map(|n| n.get().location),
            Some(5)
        );
        // Batch 2c (S-1): the typed attribute token. At the end of the
        // stream there is no prefix and no token; the record keeps its
        // values, as the raw record does.
        assert!(
            state
                .attribute_using_prefix_ref()
                .is_ok_and(|prefix| prefix.is_none())
        );
        let mut attribute = AttributeTokenRef {
            name_space: Some(interned),
            name: None,
            scoped: true,
            const_keyword: false,
        };
        let parsed = state.parse_attribute_token_ref(&mut attribute, None);
        assert!(!parsed.is_ok_and(|parsed| parsed));
        assert!(attribute.name_space.is_some_and(|id| ptr::eq(id, ident)));
        assert!(attribute.scoped && attribute.name.is_none());
    });
}
