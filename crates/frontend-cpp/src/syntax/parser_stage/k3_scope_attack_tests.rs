// Review K3 (scope graph) attacks, safe code over a real parser: a staged
// region returns, as its rewound value, a scope handle that the region
// made, and the caller reads it after the region's restore. Before step F4
// the scope lived in the syntax arena, which the restore rewinds (the
// region first fills the arena's current block, so the scope sits in a
// block the rewind frees: a use after free). Since F4 scope and edge
// records live in an arena that is never rewound, so every variant must be
// clean under Miri (both borrow models).
//
// Variants: 1 `push_unnamed`; 2 `lookup_ident` and 3 `lookup_in_ident`
// of a name the region declared (`declare_ident`) bound to its scope;
// 4 `own_ident`; 5-7 the three scope cells that restore does not reset
// (`type_id_scope_`, `declarator_member_of_`, `parameter_scope_`) left
// naming the region's scope.
#![allow(dead_code, unused_imports)]
use super::super::arena_h::Arena;
use super::super::identifier_table_h::{Identifier, IdentifierTable};
use super::super::name_scopes_h::{NameBinding, NameCategory, ScopeKind, ScopeRef};
use super::super::parse_token_stream_h::ParseTokenStream;
use super::super::parser_h::Parser;
use super::super::post_tokenizer_h::ParserPostTokenizer;
use super::super::pp_token_h::{PPTokenHead, PPTokenKind, PPTokenTail, StablePPToken};
use super::super::{number_literal_h, target_model_h};
use crate::compat::arena_slice::PackedTokenRecord;
use crate::compat::lent::Lent;
use crate::compat::stage::{Spec, Speculated};
use crate::token_input::ParserCursor;
use std::ptr;

struct Cursor<'t> {
    tokens: Vec<StablePPToken<'t>>,
    position: usize,
}
impl<'a> ParserCursor<'a, ()> for Cursor<'a> {
    fn source_tokens(&self) -> super::super::telemetry_h::Counter {
        unreachable!("test input has no preprocessor counters")
    }

    fn next_record(
        &mut self,
    ) -> Result<&PackedTokenRecord<'a, PPTokenHead, Identifier, PPTokenTail>, ()> {
        let i = self.position;
        if i + 1 < self.tokens.len() {
            self.position += 1;
        }
        Ok(&self.tokens[i].record)
    }
}

/// Scopes the region pushes before the one it hands out: enough requests
/// (72 B each, in the syntax arena before F4) to leave the arena's first
/// block, so the handed-out scope's storage is a block the rewind frees.
const FILLER: usize = 400;

fn attack(variant: u32) {
    with_parser(|parser, name| attack_on(parser, name, variant));
}

/// The interned identifier's spelling: a token spelled by this static
/// (by address) carries the identifier.
pub(super) static K3NAME: [u8; 6] = *b"k3name";

/// Runs `body` on a parser over an empty token stream, with an interned
/// identifier. The constructor takes two exclusive arena loans, so
/// the former shared-arena control cannot be supplied by safe code.
pub(super) fn with_parser(body: impl FnOnce(&mut super::ParserOwner<'_, ()>, &Identifier)) {
    with_parser_tokens(&[], body);
}

/// with_parser over `tokens` (static spellings), then the end of file.
pub(super) fn with_parser_tokens(
    tokens: &[StablePPToken<'static>],
    body: impl FnOnce(&mut super::ParserOwner<'_, ()>, &Identifier),
) {
    with_parser_stream(
        number_literal_h::NumberDialect::Cxx11,
        false,
        tokens.to_vec(),
        body,
    );
}

/// [`with_parser`] over `tokens` (each a preprocessing kind and its
/// spelling), in `dialect`, and for C when `c_source`.
pub(super) fn with_parser_over(
    dialect: number_literal_h::NumberDialect,
    c_source: bool,
    tokens: &[(PPTokenKind, &'static [u8])],
    body: impl FnOnce(&mut super::ParserOwner<'_, ()>, &Identifier),
) {
    let mut stream = Vec::with_capacity(tokens.len());
    let mut begin = 0u32;
    for &(kind, spelling) in tokens {
        let length = u32::try_from(spelling.len()).unwrap();
        stream.push(StablePPToken::new(
            PPTokenHead {
                kind,
                flags: 0,
                punctuator: 0,
                spelling_flags: 0,
                begin,
                end: begin + length,
            },
            spelling,
            None,
            0,
            0,
        ));
        begin += length + 1;
    }
    with_parser_stream(dialect, c_source, stream, body);
}

/// The parser of the helpers above over `tokens` then the end of file.
fn with_parser_stream(
    dialect: number_literal_h::NumberDialect,
    c_source: bool,
    tokens: Vec<StablePPToken<'static>>,
    body: impl FnOnce(&mut super::ParserOwner<'_, ()>, &Identifier),
) {
    let mut ids_arena = super::super::arena_h::MonotonicArenaStorage::new();
    let mut spellings = super::super::arena_h::MonotonicArenaStorage::new();
    let mut arena = Arena::new();
    let mut scope_arena = Arena::new();
    let ids = IdentifierTable::new(ids_arena.monotonic()).unwrap();
    let name: &Identifier = ids.intern_borrowed(&K3NAME).unwrap();
    // An identifier token spelled by K3NAME itself names the identifier
    // (the lexer's table entry for it).
    let mut cursor = Cursor {
        tokens: tokens
            .into_iter()
            .map(|mut token| {
                let record = &mut token.record;
                if record.span.head.kind == PPTokenKind::Identifier
                    && record.identifier.is_none()
                    && ptr::eq(record.span.as_ptr(), K3NAME.as_ptr())
                {
                    record.identifier = Some(name);
                }
                token
            })
            .collect(),
        position: 0,
    };
    cursor.tokens.push(StablePPToken::end_of_file(0));
    let mut post = ParserPostTokenizer::for_parser(
        &mut cursor,
        &ids,
        dialect,
        target_model_h::Target::Linux,
        false,
        20,
    );
    let pragmas = super::super::parse_token_stream_h::PragmaLog::default();
    let mut stream = ParseTokenStream::new(&mut post, spellings.monotonic(), c_source, &pragmas);
    let _history = super::super::parse_token_stream_h::PragmaHistory(&pragmas);
    let mut parser = super::ParserOwner::new(
        &mut stream,
        &ids,
        (&mut arena, &mut scope_arena),
        crate::parser_state_h::ParserOptions {
            hosted: true,
            cxx14: false,
            cxx17: false,
            c_source,
            lexical_hints: true,
            cxx20: false,
        },
    )
    .unwrap();
    // From here on: safe code only.
    body(&mut parser, name);
}

fn attack_on(parser: &mut super::ParserOwner<'_, ()>, name: &Identifier, variant: u32) {
    let mut p: super::Ps<'_, '_, '_, _> = Spec::root(&mut parser.0);
    let outcome = p
        .rb()
        .speculate::<(), (Option<ScopeRef<'_>>, Option<NameBinding<'_>>), ()>(
            |q, _| {
                let state = &q.host().state;
                for _ in 0..FILLER {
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
                let out = match variant {
                    1 => (Some(scope), None),
                    2 => (
                        None,
                        Some(state.scopes_.lookup_ident(name, false, false).unwrap()),
                    ),
                    3 => (
                        None,
                        Some(
                            state
                                .scopes_
                                .lookup_in_ident(current, name, false, false, false)
                                .unwrap(),
                        ),
                    ),
                    4 => (None, Some(state.scopes_.own_ident(current, name))),
                    5 => {
                        state.type_id_scope_.set(Some(scope));
                        (None, None)
                    }
                    6 => {
                        state.declarator_member_of_.set(Some(scope));
                        (None, None)
                    }
                    7 => {
                        state.parameter_scope_.set(Some(scope));
                        (None, None)
                    }
                    _ => (None, None),
                };
                Ok(Speculated::Rewound(out))
            },
            |_, _| Ok(()),
        );
    let Ok(Speculated::Rewound((scope, binding))) = outcome else {
        panic!("region was not rewound")
    };
    let state = &p.host().state;
    let scope = scope.or(binding.and_then(|b| b.scope)).or(match variant {
        5 => state.type_id_scope_.get(),
        6 => state.declarator_member_of_.get(),
        7 => state.parameter_scope_.get(),
        _ => None,
    });
    match scope {
        // Reads of the region's scope after the restore: kind byte, depth,
        // parent link and through it the parent's depth.
        Some(scope) => println!(
            "variant {variant}: kind {} depth {} parent depth {:?} memo {}",
            scope.kind().0,
            scope.depth.get(),
            scope.parent.get().map(|parent| parent.depth.get()),
            scope.memo.get()
        ),
        None => println!(
            "variant {variant}: no scope came out (binding {:?})",
            binding.is_some()
        ),
    }
}

#[test]
fn k3_variant_1_pass_miri() {
    attack(1);
}

#[test]
fn k3_variant_2_pass_miri() {
    attack(2);
}

#[test]
fn k3_variant_3_pass_miri() {
    attack(3);
}

#[test]
fn k3_variant_4_pass_miri() {
    attack(4);
}

#[test]
fn k3_variant_5_pass_miri() {
    attack(5);
}

#[test]
fn k3_variant_6_pass_miri() {
    attack(6);
}

#[test]
fn k3_variant_7_pass_miri() {
    attack(7);
}
