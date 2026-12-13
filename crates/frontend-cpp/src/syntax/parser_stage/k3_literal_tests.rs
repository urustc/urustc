// E2-9 over a real token stream (GNU C numbers and a C string): each
// literal token's payload, copied by one demand, makes the record its
// constructor writes, the record reads back as the C++ writes it, and
// the checked publish accepts the flags the constructor wrote. Run under
// Miri in both borrow models.
use super::super::ast_expressions_h::{
    BitIntLiteralExpr, FloatingLiteralExpr, ImaginaryLiteralExpr, LiteralExpr, StringLiteralExpr,
    WideBitIntLiteralExpr,
};
use super::super::number_literal_h::NumberDialect;
use super::super::parse_token_stream_h::ParseTokenKind;
use super::super::parser_h::Parser;
use super::super::pp_token_h::PPTokenKind;
use super::k3_scope_attack_tests::{K3NAME, with_parser_over};
use super::{Ps, Staged, StagedParser, TokenPayload};
use crate::compat::node::Node;
use crate::compat::stage::Spec;

type S<'a> = Staged<'a, (), ()>;

fn take<'a>(p: &mut Ps<'_, '_, 'a, ()>, kind: ParseTokenKind) -> TokenPayload<'a> {
    let token = p.st().tokens().tok_payload(0).unwrap();
    assert_eq!(token.kind, kind);
    p.st().next();
    token
}

fn flags(literal: Node<'_, LiteralExpr>) -> [bool; 4] {
    [
        literal.floating,
        literal.imaginary,
        literal.has_string_value,
        literal.bit_int,
    ]
}

#[test]
fn identifier_payload_reads_as_tok_ident_pass_miri() {
    let tokens: &[(PPTokenKind, &'static [u8])] = &[
        (PPTokenKind::Identifier, &K3NAME),
        (PPTokenKind::PPNumber, b"5"),
    ];
    with_parser_over(NumberDialect::GnuC, true, tokens, |parser, name| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);
        let (_, read) = p.st().tokens().tok_ident(0).unwrap();
        let token = take(&mut p, ParseTokenKind::Identifier);
        let identifier = token.identifier().unwrap();
        assert!(std::ptr::eq(identifier, name) && std::ptr::eq(identifier, read.unwrap()));
        let token = take(&mut p, ParseTokenKind::Literal);
        assert!(token.identifier().is_none());
    });
}

#[test]
fn literal_payloads_make_their_records_pass_miri() {
    let tokens: &[(PPTokenKind, &'static [u8])] = &[
        (PPTokenKind::PPNumber, b"5"),
        (PPTokenKind::PPNumber, b"1.5f128"),
        (PPTokenKind::PPNumber, b"2i"),
        (PPTokenKind::PPNumber, b"7wb"),
        (PPTokenKind::PPNumber, b"0x10000000000000003uwb"),
        (PPTokenKind::StringLiteral, b"\"ab\""),
    ];
    with_parser_over(NumberDialect::GnuC, true, tokens, |parser, _| {
        let mut p: super::Ps<'_, '_, '_, ()> = Spec::root(&mut parser.0);

        let token = take(&mut p, ParseTokenKind::Literal);
        assert!(token.string_value().is_none() && token.floating_bits().is_none());
        assert_eq!(
            (token.bit_int_low(), token.bit_int_high()),
            (token.identifier.addr() as u64, 0)
        );
        let literal = S::literal_expr(&p, 1, &token).unwrap();
        assert_eq!(literal.spelling.bytes(), b"5");
        assert_eq!(flags(literal), [false; 4]);
        assert!(literal.downcast::<StringLiteralExpr>().is_none());

        let token = take(&mut p, ParseTokenKind::FloatingLiteral);
        assert_eq!(token.spelling(), b"1.5f128");
        let literal = S::floating_literal_expr(&p, 2, &token).unwrap();
        assert_eq!(flags(literal), [true, false, false, false]);
        let floating = literal.downcast::<FloatingLiteralExpr>().unwrap();
        assert_eq!(floating.bits_words(), *token.floating_bits().unwrap());
        // binary128 1.5 (f128: scanned without the host strtod Miri lacks).
        assert_eq!(floating.bits_words(), [0, 0x3fff_8000_0000_0000]);
        assert_eq!(floating.r#type.0, token.flags);

        let token = take(&mut p, ParseTokenKind::ImaginaryLiteral);
        let literal = S::imaginary_literal_expr(&p, 3, &token).unwrap();
        assert_eq!(flags(literal), [false, true, false, false]);
        let imaginary = literal.downcast::<ImaginaryLiteralExpr>().unwrap();
        assert_eq!(imaginary.value, 2);
        assert_eq!(imaginary.component_type.0, token.imaginary_type().0);
        assert_eq!(literal.spelling.bytes(), b"2i");

        let token = take(&mut p, ParseTokenKind::BitIntLiteral);
        assert!(token.bit_int_width() <= 64);
        let literal = S::bit_int_literal_expr(&p, 4, &token).unwrap();
        assert_eq!(flags(literal), [false, false, false, true]);
        let bits = literal.downcast::<BitIntLiteralExpr>().unwrap();
        assert_eq!(
            (bits.low, bits.width, bits.is_unsigned),
            (7, token.bit_int_width(), false)
        );
        assert!(bits.downcast::<WideBitIntLiteralExpr>().is_none());

        let token = take(&mut p, ParseTokenKind::BitIntLiteral);
        assert!(token.bit_int_width() > 64);
        let literal = S::wide_bit_int_literal_expr(&p, 5, &token).unwrap();
        let bits = literal.downcast::<BitIntLiteralExpr>().unwrap();
        assert_eq!((bits.low, bits.is_unsigned), (3, true));
        let wide = bits.downcast::<WideBitIntLiteralExpr>().unwrap();
        assert_eq!(wide.high, 1);

        let token = take(&mut p, ParseTokenKind::Literal);
        let value = token.string_value().unwrap();
        let literal = S::string_literal_expr(&p, 6, &token, value).unwrap();
        assert_eq!(flags(literal), [false, false, true, false]);
        assert_eq!(literal.spelling.bytes(), b"\"ab\"");
        let (header, bytes) = LiteralExpr::encoded_string(literal).unwrap();
        assert_eq!((header.count, header.width), (3, 1));
        assert_eq!(bytes, b"ab\0");

        assert!(p.st().tokens().tok_payload(0).unwrap().is_end());
    });
}
