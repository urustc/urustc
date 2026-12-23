//! Lexer boundary cases beyond the shipped fixtures. Expected boundaries
//! follow the pinned rustc 1.98.0 `rustc_lexer`.

use super::*;

/// The non-whitespace tokens of `src` as `(kind, spelling)`, or the error.
fn lex(src: &str) -> Result<Vec<(TokenKind, &str)>, LexError> {
    let mut tokens = Vec::new();
    for token in Lexer::new(src) {
        let token = token?;
        if token.kind != TokenKind::Whitespace {
            tokens.push((token.kind, &src[token.span.range()]));
        }
    }
    Ok(tokens)
}

fn kinds(src: &str) -> Vec<(TokenKind, &str)> {
    lex(src).unwrap_or_else(|error| panic!("{src:?}: {error:?}"))
}

fn fails(src: &str, offset: u32, kind: LexErrorKind) {
    assert_eq!(lex(src), Err(LexError { offset, kind }), "{src:?}");
}

use TokenKind::{
    BlockComment, ByteStr, CStr, Char, Float, Ident, InnerBlockDoc, Integer, Lifetime, LineComment,
    OuterBlockDoc, OuterLineDoc, RawByteStr, RawCStr, RawIdent, RawLifetime, RawStr, Str,
    UnknownPrefix, UnknownPrefixLifetime,
};

/// A punctuation token kind.
fn p(punct: Punct) -> TokenKind {
    TokenKind::Punct(punct)
}

#[test]
fn token_is_compact() {
    assert_eq!(std::mem::size_of::<TokenKind>(), 1);
    assert_eq!(std::mem::size_of::<Token>(), 12);
}

#[test]
fn punctuation_takes_the_longest_compound() {
    let spellings: Vec<&str> = kinds("<<= <- <<- ... .... ..= ::: &&= ||= ->> =>= !== >>=")
        .into_iter()
        .map(|(_, s)| s)
        .collect();
    assert_eq!(
        spellings,
        [
            "<<=", "<-", "<<", "-", "...", "...", ".", "..=", "::", ":", "&&", "=", "||", "=",
            "->", ">", "=>", "=", "!=", "=", ">>="
        ]
    );
    for (_, spelling) in kinds(
        "+ - * / % ^ ! & | && || << >> += -= *= /= %= ^= &= |= <<= >>= = == != > < >= <= @ . .. ... ..= , ; : :: -> => <- # $ ? ~ ( ) [ ] { }",
    ) {
        let (kind, _) = kinds(spelling)[0];
        assert!(
            matches!(kind, TokenKind::Punct(punct) if punct.spelling() == spelling),
            "{spelling}"
        );
    }
}

#[test]
fn whitespace_runs_mix_ascii_and_pattern_white_space() {
    let src = " \t\n\u{b}\u{c}\r\u{85}\u{200e}\u{200f}\u{2028}\u{2029} x\u{2029}";
    let tokens: Vec<_> = Lexer::new(src)
        .map(|token| {
            let token = token.unwrap();
            (token.kind, &src[token.span.range()])
        })
        .collect();
    assert_eq!(
        tokens,
        [
            (TokenKind::Whitespace, &src[..src.len() - 4]),
            (Ident, "x"),
            (TokenKind::Whitespace, "\u{2029}"),
        ]
    );
    fails(" \u{a0}", 1, LexErrorKind::UnknownTokenStart);
    fails("\u{3000}", 0, LexErrorKind::UnknownTokenStart);
}

#[test]
fn comments_and_doc_comments() {
    assert_eq!(kinds("/*/ */"), [(BlockComment, "/*/ */")]);
    assert_eq!(
        kinds("/*!*/ /***/ /**/ /** */"),
        [
            (InnerBlockDoc, "/*!*/"),
            (BlockComment, "/***/"),
            (BlockComment, "/**/"),
            (OuterBlockDoc, "/** */"),
        ]
    );
    assert_eq!(
        kinds("/* */ */"),
        [
            (BlockComment, "/* */"),
            (p(Punct::Star), "*"),
            (p(Punct::Slash), "/")
        ]
    );
    assert_eq!(kinds("// a\r\nb"), [(LineComment, "// a\r"), (Ident, "b")]);
    assert_eq!(kinds("///"), [(OuterLineDoc, "///")]);
    assert_eq!(
        kinds("/=/"),
        [(p(Punct::SlashEq), "/="), (p(Punct::Slash), "/")]
    );
    fails("/* /* */", 0, LexErrorKind::UnterminatedBlockComment);
    fails("x /** doc", 2, LexErrorKind::UnterminatedBlockComment);
    let deep = format!("{}{}", "/*".repeat(100_000), "*/".repeat(100_000));
    assert_eq!(kinds(&deep).len(), 1);
}

#[test]
fn identifiers_prefixes_and_raw_identifiers() {
    assert_eq!(
        kinds("r#_ r#r#x"),
        [
            (RawIdent, "r#_"),
            (RawIdent, "r#r"),
            (p(Punct::Pound), "#"),
            (Ident, "x"),
        ]
    );
    assert_eq!(
        kinds("rb\"x\" br'x' c'x' _\"\" r#a\"s\""),
        [
            (UnknownPrefix, "rb"),
            (Str, "\"x\""),
            (UnknownPrefix, "br"),
            (Char, "'x'"),
            (UnknownPrefix, "c"),
            (Char, "'x'"),
            (UnknownPrefix, "_"),
            (Str, "\"\""),
            (RawIdent, "r#a"),
            (Str, "\"s\""),
        ]
    );
    assert_eq!(
        kinds("b c r br cr bx"),
        [
            (Ident, "b"),
            (Ident, "c"),
            (Ident, "r"),
            (Ident, "br"),
            (Ident, "cr"),
            (Ident, "bx"),
        ]
    );
    assert_eq!(
        kinds("a\u{301}b \u{212a}"),
        [(Ident, "a\u{301}b"), (Ident, "\u{212a}")]
    );
    fails("a\u{1f980}", 1, LexErrorKind::UnknownTokenStart);
    fails("\u{301}", 0, LexErrorKind::UnknownTokenStart);
    fails("\u{feff}\u{feff}", 3, LexErrorKind::UnknownTokenStart);
    fails("`", 0, LexErrorKind::UnknownTokenStart);
    fails("\0", 0, LexErrorKind::UnknownTokenStart);
}

#[test]
fn lifetimes_and_characters() {
    assert_eq!(
        kinds("'a'b 'ab'c 'r#a 'r#1 'a# '1# ' ' '\\u{1F980}'"),
        [
            (Char, "'a'b"),
            (Char, "'ab'"),
            (Ident, "c"),
            (RawLifetime, "'r#a"),
            (UnknownPrefixLifetime, "'r"),
            (p(Punct::Pound), "#"),
            (Integer, "1"),
            (UnknownPrefixLifetime, "'a"),
            (p(Punct::Pound), "#"),
            (Lifetime, "'1"),
            (p(Punct::Pound), "#"),
            (Char, "' '"),
            (Char, "'\\u{1F980}'"),
        ]
    );
    assert_eq!(kinds("'\n' '\\''"), [(Char, "'\n'"), (Char, "'\\''")]);
    assert_eq!(kinds("'é' 'é"), [(Char, "'é'"), (Lifetime, "'é")]);
    fails("'", 0, LexErrorKind::UnterminatedQuotedLiteral);
    fails("'\\", 0, LexErrorKind::UnterminatedQuotedLiteral);
    fails("' x /", 0, LexErrorKind::UnterminatedQuotedLiteral);
    fails("x '\\n\n", 2, LexErrorKind::UnterminatedQuotedLiteral);
    fails("b'", 1, LexErrorKind::UnterminatedQuotedLiteral);
    fails("'🦀", 0, LexErrorKind::UnterminatedQuotedLiteral);
}

#[test]
fn numbers() {
    assert_eq!(
        kinds("1e 1e+ 1ex 0e 0xe+1 0b1e5 0b1.5 0x1.foo 0o 0x_ 1_ 1__u8 2.0f64 1.0.1"),
        [
            (Float, "1e"),
            (Float, "1e+"),
            (Float, "1ex"),
            (Float, "0e"),
            (Integer, "0xe"),
            (p(Punct::Plus), "+"),
            (Integer, "1"),
            (Float, "0b1e5"),
            (Float, "0b1.5"),
            (Integer, "0x1"),
            (p(Punct::Dot), "."),
            (Ident, "foo"),
            (Integer, "0o"),
            (Integer, "0x_"),
            (Integer, "1_"),
            (Integer, "1__u8"),
            (Float, "2.0f64"),
            (Float, "1.0"),
            (p(Punct::Dot), "."),
            (Integer, "1"),
        ]
    );
    assert_eq!(
        kinds("1.é"),
        [(Integer, "1"), (p(Punct::Dot), "."), (Ident, "é")]
    );
}

#[test]
fn float_dot_before_non_identifier_character() {
    // A combining mark is not XID_Start, so `1.` is a float and the mark is
    // then an unknown token start.
    let src = "1.\u{301}";
    let mut lexer = Lexer::new(src);
    assert_eq!(
        lexer.next(),
        Some(Ok(Token {
            span: Span { lo: 0, hi: 2 },
            kind: Float
        }))
    );
    assert_eq!(
        lexer.next(),
        Some(Err(LexError {
            offset: 2,
            kind: LexErrorKind::UnknownTokenStart
        }))
    );
    assert_eq!(lexer.next(), None);
    assert_eq!(kinds("9."), [(Float, "9.")]);
}

#[test]
fn strings_and_raw_strings() {
    assert_eq!(
        kinds(r#""a\"b" "\\" b"\\"x c"\"" "a"_s"#),
        [
            (Str, r#""a\"b""#),
            (Str, r#""\\""#),
            (ByteStr, r#"b"\\"x"#),
            (CStr, r#"c"\"""#),
            (Str, r#""a"_s"#),
        ]
    );
    assert_eq!(
        kinds(r###"r#"a"## r##"a"#"##s br"x"y cr#""#"###),
        [
            (RawStr, r##"r#"a"#"##),
            (p(Punct::Pound), "#"),
            (RawStr, r###"r##"a"#"##s"###),
            (RawByteStr, r#"br"x"y"#),
            (RawCStr, r##"cr#""#"##),
        ]
    );
    let max = format!("r{0}\"x\"{0}", "#".repeat(255));
    assert_eq!(kinds(&max), [(RawStr, max.as_str())]);
    fails(
        &format!("br{0}\"x\"{0}", "#".repeat(256)),
        0,
        LexErrorKind::TooManyRawStringHashes,
    );
    fails(
        &format!("r{}\"x", "#".repeat(300)),
        0,
        LexErrorKind::UnterminatedRawString,
    );
    fails("x r#", 2, LexErrorKind::UnterminatedRawString);
    fails("r#1", 0, LexErrorKind::InvalidRawStringDelimiter);
    fails("br##x", 0, LexErrorKind::InvalidRawStringDelimiter);
    fails("r##\"a\"#", 0, LexErrorKind::UnterminatedRawString);
    fails("\"\\\"", 0, LexErrorKind::UnterminatedQuotedLiteral);
    fails("x c\"", 3, LexErrorKind::UnterminatedQuotedLiteral);
}

#[test]
fn bom_and_shebang() {
    assert_eq!(content_start("\u{feff}fn"), 3);
    assert_eq!(content_start("#!/bin/x\nfn"), 8);
    assert_eq!(content_start("#!/bin/x\r\nfn"), 8);
    assert_eq!(content_start("#!/bin/x\r"), 9);
    assert_eq!(content_start("\u{feff}#!x"), 6);
    assert_eq!(content_start("#!"), 2);
    assert_eq!(content_start("#![a]"), 0);
    assert_eq!(content_start("#!\n// c\n/* c */ [a]"), 0);
    assert_eq!(content_start("#! /// doc\n[a]"), 10);
    assert_eq!(content_start("#! /* open"), 10);
    assert_eq!(content_start("#! \"open\n["), 8);
    assert_eq!(content_start(" #!x"), 0);
    assert_eq!(
        kinds("#!x\n#!y"),
        [(p(Punct::Pound), "#"), (p(Punct::Not), "!"), (Ident, "y")]
    );
}
