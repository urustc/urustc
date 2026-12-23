//! Token-tree grouping beyond the shipped fixtures.

use super::*;

fn build(src: &str) -> Forest {
    Forest::build(src).unwrap_or_else(|error| panic!("{src:?}: {error:?}"))
}

fn fails(src: &str, offset: u32, kind: TreeErrorKind) {
    assert_eq!(
        Forest::build(src),
        Err(TreeError { offset, kind }),
        "{src:?}"
    );
}

/// `(kind, lo, hi, after)` for every node.
fn shape(forest: &Forest) -> Vec<(NodeKind, u32, u32, u32)> {
    forest
        .nodes()
        .iter()
        .map(|node| (node.kind, node.span.lo, node.span.hi, node.after))
        .collect()
}

#[test]
fn node_is_compact() {
    // A tag and a delimiter or token kind.
    assert_eq!(std::mem::size_of::<NodeKind>(), 2);
    assert_eq!(std::mem::size_of::<Node>(), 16);
}

#[test]
fn groups_record_spans_and_subtree_ends() {
    let forest = build("a ( b [ ] { c } ) d");
    use NodeKind::{Group, Token};
    assert_eq!(
        shape(&forest),
        [
            (Token(TokenKind::Ident), 0, 1, 1),
            (Group(Delim::Paren), 2, 17, 6),
            (Token(TokenKind::Ident), 4, 5, 3),
            (Group(Delim::Bracket), 6, 9, 4),
            (Group(Delim::Brace), 10, 15, 6),
            (Token(TokenKind::Ident), 12, 13, 6),
            (Token(TokenKind::Ident), 18, 19, 7),
        ]
    );
    assert_eq!(forest.children(1), 2..6);
    assert_eq!(forest.children(3), 4..4);
    assert_eq!(forest.offset(6), 18);
    assert_eq!(forest.offset(7), 19);
    assert_eq!(forest.find_sibling(2, 6, Punct::Comma), 6);
}

#[test]
fn trivia_is_dropped_and_docs_are_kept() {
    let forest = build("/* a */ // b\n/// c\n//! d\n/** e */ /*! f */ //// g\n/**/ /***/ x");
    let kinds: Vec<_> = forest.nodes().iter().map(|node| node.kind).collect();
    use TokenKind::*;
    assert_eq!(
        kinds,
        [
            NodeKind::Token(OuterLineDoc),
            NodeKind::Token(InnerLineDoc),
            NodeKind::Token(OuterBlockDoc),
            NodeKind::Token(InnerBlockDoc),
            NodeKind::Token(Ident),
        ]
    );
}

#[test]
fn doc_bodies_strip_only_the_introducer_and_block_end() {
    let src = "///  a \t\n//!\n/** x /* y */ */\n/*!*/\n/**\n * z\n */";
    let forest = build(src);
    let bodies: Vec<_> = forest
        .nodes()
        .iter()
        .map(|node| {
            let NodeKind::Token(kind) = node.kind else {
                panic!()
            };
            let (style, body) = doc_comment(kind, node.span).unwrap();
            (style, &src[body.range()])
        })
        .collect();
    assert_eq!(
        bodies,
        [
            (Style::Outer, "  a \t"),
            (Style::Inner, ""),
            (Style::Outer, " x /* y */ "),
            (Style::Inner, ""),
            (Style::Outer, "\n * z\n "),
        ]
    );
}

#[test]
fn reports_delimiter_errors() {
    fails(")", 0, TreeErrorKind::UnexpectedClose);
    fails("(a) }", 4, TreeErrorKind::UnexpectedClose);
    fails("{ ( ] }", 4, TreeErrorKind::MismatchedClose);
    fails("[ { ( ) ) ]", 8, TreeErrorKind::MismatchedClose);
    // End of input reports the innermost open group.
    fails("( [ { x", 4, TreeErrorKind::Unclosed);
    fails("a ( b [ c ] {", 12, TreeErrorKind::Unclosed);
    // Delimiters inside comments, strings and characters do not count.
    build("/* ( */ \"(\" '(' r#\"[\"# // }\n");
}

#[test]
fn rejects_bare_cr_only_in_doc_comments() {
    fails("x /// a\rb\n", 2, TreeErrorKind::BareCrInDoc);
    fails("/*! \r */", 0, TreeErrorKind::BareCrInDoc);
    fails("( /** \r */ )", 2, TreeErrorKind::BareCrInDoc);
    build("// a\rb\n/* \r */ //// \r\n/**/");
    // The first error in source order wins.
    fails("/// \r\n)", 0, TreeErrorKind::BareCrInDoc);
    fails(") /// \r\n", 0, TreeErrorKind::UnexpectedClose);
}

#[test]
fn lexical_errors_pass_through() {
    fails(
        "( \"x",
        2,
        TreeErrorKind::Lex(LexErrorKind::UnterminatedQuotedLiteral),
    );
    assert_eq!(
        TreeErrorKind::Lex(LexErrorKind::UnknownTokenStart).message(),
        "unknown token start"
    );
}

#[test]
fn nesting_depth_is_unbounded_and_flat() {
    let depth = 1_000_000;
    let src = format!("{}x{}", "([{".repeat(depth / 3), "}])".repeat(depth / 3));
    let forest = build(&src);
    assert_eq!(forest.len() as usize, depth / 3 * 3 + 1);
    assert_eq!(forest.node(0).after, forest.len());
    fails(
        &"(".repeat(depth),
        depth as u32 - 1,
        TreeErrorKind::Unclosed,
    );
}

#[test]
fn builder_captures_one_delimited_input() {
    // A later parser reads `m!` itself, feeds the builder from its cursor
    // until the group closes, then continues with ordinary tokens.
    let src = "m!( a ( b ) ) ; rest";
    let mut tokens = Lexer::new(src)
        .map(Result::unwrap)
        .filter(|token| token.kind != TokenKind::Whitespace);
    let spelling = |token: Option<Token>| &src[token.unwrap().span.range()];
    assert_eq!(spelling(tokens.next()), "m");
    assert_eq!(spelling(tokens.next()), "!");
    let mut builder = TreeBuilder::new();
    for token in tokens.by_ref() {
        builder.push(src, token).unwrap();
        if builder.depth() == 0 {
            break;
        }
    }
    let capture = builder.finish(src.len() as u32).unwrap();
    assert_eq!(capture.len(), 4);
    assert_eq!(capture.node(0).span, Span { lo: 2, hi: 13 });
    assert_eq!(capture.node(0).after, 4);
    assert_eq!(spelling(tokens.next()), ";");
}
