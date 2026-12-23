use std::mem::size_of;

use super::error::ErrorKind;
use super::parser::NESTING_BUDGET;
use super::*;

fn emit(src: &str) -> String {
    let mut out = Vec::new();
    match crate::ast_text::emit_ast(src, &mut out) {
        Ok(()) => String::from_utf8(out).expect("records are UTF-8"),
        Err(crate::records::EmitError::Source {
            offset, message, ..
        }) => panic!("{src:?} rejected at {offset}: {message}"),
        Err(crate::records::EmitError::Write(error)) => panic!("write failed: {error}"),
    }
}

fn reject(src: &str) -> (u32, ErrorKind) {
    match parse_expression(src) {
        Ok(_) => panic!("{src:?} accepted"),
        Err(error) => (error.offset, error.kind),
    }
}

fn tags(ast: &Ast) -> Vec<&'static str> {
    ast.nodes()
        .iter()
        .map(|node| match node.kind {
            Kind::Literal(_) => "literal",
            Kind::Name => "name",
            Kind::Unary { .. } => "unary",
            Kind::Binary { .. } => "binary",
            Kind::Field { .. } => "field",
            Kind::Macro { .. } => "macro",
            Kind::If { .. } => "if",
            Kind::Block { .. } => "block",
            _ => "other",
        })
        .collect()
}

#[test]
fn records_are_compact() {
    assert_eq!(size_of::<Node>(), 24);
    assert_eq!(size_of::<Kind>(), 16);
    assert_eq!(size_of::<Option<NodeId>>(), 4);
    assert_eq!(size_of::<LitValue>(), 32);
    assert_eq!(size_of::<expr::Expr>(), 12);
}

#[test]
fn handout_example() {
    assert_eq!(
        emit("1+2*3"),
        "node 0 0 1 literal 0\nvalue 0 integer 0 1 infer 1\n\
         node 1 2 3 literal 1\nvalue 1 integer 2 3 infer 2\n\
         node 2 4 5 literal 2\nvalue 2 integer 4 5 infer 3\n\
         node 3 2 5 binary * 1 2\nnode 4 0 5 binary + 0 3\nroot 4\neof 5\n"
    );
}

#[test]
fn and_and_splits_into_two_borrows() {
    let ast = parse_expression("&&x").unwrap();
    assert_eq!(tags(&ast), ["name", "unary", "unary"]);
    assert_eq!(ast.nodes()[1].span, Span { lo: 1, hi: 3 });
    assert_eq!(ast.nodes()[2].span, Span { lo: 0, hi: 3 });
}

#[test]
fn float_field_splits_without_relexing() {
    let out = emit("x.0.1");
    assert!(out.contains("node 1 0 3 field 0 \"0\"\n"), "{out}");
    assert!(out.contains("node 2 0 5 field 1 \"1\"\n"), "{out}");
    // `x.0.` leaves the trailing dot as the next token.
    assert_eq!(reject("x.0."), (4, ErrorKind::FieldName));
}

#[test]
fn eof_errors_follow_the_last_token() {
    assert_eq!(reject("1 +\n"), (3, ErrorKind::ExpectedExpression));
    assert_eq!(reject("\n"), (0, ErrorKind::ExpectedExpression));
    assert_eq!(reject("(1 // open\n"), (2, ErrorKind::ExpectedPunctuation));
}

#[test]
fn long_flat_chains_cost_no_budget() {
    let n = 100_000;
    let sum = vec!["1"; n].join("+");
    let ast = parse_expression(&sum).unwrap();
    assert_eq!(ast.nodes().len(), 2 * n - 1);

    let fields = format!("a{}", ".b".repeat(n));
    assert_eq!(parse_expression(&fields).unwrap().nodes().len(), n + 1);

    let calls = format!("f{}", "()".repeat(n));
    assert_eq!(parse_expression(&calls).unwrap().nodes().len(), n + 1);

    let assign = vec!["a"; 1000].join("=");
    assert!(parse_expression(&assign).is_err_and(|e| e.kind == ErrorKind::Nesting));
}

#[test]
fn else_if_chains_are_iterative() {
    let n = 10_000;
    let src = format!("if a {{}}{} else {{}}", " else if a {}".repeat(n));
    let ast = parse_expression(&src).unwrap();
    let ifs = tags(&ast).iter().filter(|tag| **tag == "if").count();
    assert_eq!(ifs, n + 1);
    // The innermost `if` is built first, the outermost last.
    assert!(matches!(ast.node(ast.root()).kind, Kind::If { .. }));
    assert_eq!(ast.node(ast.root()).span.lo, 0);
}

#[test]
fn deep_macro_captures_cost_no_budget() {
    let depth = 100_000;
    let src = format!("m!({}{})", "(".repeat(depth), ")".repeat(depth));
    let ast = parse_expression(&src).unwrap();
    assert_eq!(ast.nodes().len(), 2);
    assert_eq!(ast.captures().len(), 1);
    assert_eq!(ast.captures()[0].forest.len(), depth as u32 + 1);

    let open = format!("m!({}", "[".repeat(depth));
    assert_eq!(reject(&open).1, ErrorKind::CaptureUnclosed);
}

#[test]
fn recursive_syntax_gets_a_diagnostic() {
    crate::on_a_deep_stack(recursive_syntax);
}

fn recursive_syntax() {
    let budget = NESTING_BUDGET as usize;
    let cases = [
        ("(", ")"),
        ("[", "]"),
        ("{", "}"),
        ("-", ""),
        ("!", ""),
        ("&", ""),
        ("*", ""),
        (".. ", ""),
        ("|x| ", ""),
        ("return ", ""),
        ("break ", ""),
        ("if a { ", " }"),
        ("match a { _ => ", " }"),
        ("loop { ", " }"),
        ("unsafe { ", " }"),
        ("f(", ")"),
        ("a[", "]"),
        ("S { x: ", " }"),
    ];
    for (open, close) in cases {
        let deep = format!("{}1{}", open.repeat(budget), close.repeat(budget));
        let (offset, kind) = reject(&deep);
        assert_eq!(kind, ErrorKind::Nesting, "{open:?}");
        assert!(offset as usize <= deep.len(), "{open:?}");

        let shallow = format!("{}1{}", open.repeat(32), close.repeat(32));
        assert!(parse_expression(&shallow).is_ok(), "{open:?}");
    }

    let pattern = format!("let {}x{} = 1", "(".repeat(budget), ")".repeat(budget));
    assert_eq!(reject(&format!("{{{pattern};}}")).1, ErrorKind::Nesting);
    let ty = format!("x as {}u8", "&".repeat(budget));
    assert_eq!(reject(&ty).1, ErrorKind::Nesting);
}

#[test]
fn decoded_text_stays_in_source_when_unchanged() {
    let ast = parse_expression(r#"("plain", "esc\n", b"bytes")"#).unwrap();
    let texts: Vec<Text> = (0..3)
        .map(|id| match *ast.literal(LitId(id)) {
            LitValue::Str(text) | LitValue::ByteStr(text) => text,
            ref other => panic!("{other:?}"),
        })
        .collect();
    assert!(texts[0].in_source && !texts[1].in_source && texts[2].in_source);
}

#[test]
fn labeled_break_values_need_parentheses() {
    assert_eq!(
        reject("break 'a: loop {}"),
        (6, ErrorKind::BreakLabeledValue)
    );
    assert_eq!(reject("break 'a: 1"), (10, ErrorKind::LabelTarget));
    assert!(parse_expression("break ('a: loop {})").is_ok());
    assert!(parse_expression("break 'a 'b: loop {}").is_ok());
    assert!(parse_expression("return 'a: loop {}").is_ok());
}

#[test]
fn a_range_ends_only_its_own_operator_loop() {
    // rustc's assoc loop breaks after a range; an enclosing loop that
    // continues takes the next range operator.
    let out = emit("x = a..b..c");
    assert!(out.contains("node 4 0 8 binary = 0 3\n"), "{out}");
    assert!(
        out.ends_with("node 6 0 11 range false 4 5\nroot 6\neof 11\n"),
        "{out}"
    );
    for src in ["|a| a..b..c", "return a..b..c", "f(|a| a..b..c)", "&..a..b"] {
        assert!(parse_expression(src).is_ok(), "{src}");
    }
    assert_eq!(reject("a..b..c"), (4, ErrorKind::ChainedOperator));
    assert_eq!(reject("x = a..b..c..d"), (11, ErrorKind::ChainedOperator));
    assert_eq!(reject("a..|x| x..b..c"), (11, ErrorKind::ChainedOperator));
    assert_eq!(
        reject("{ |a| a..b..c..d }"),
        (13, ErrorKind::ChainedOperator)
    );
}

#[test]
fn alternatives_follow_their_owner() {
    let out = emit("match a { (| b | c, [d | e]) => 1 }");
    assert!(out.contains("node 3 13 18 pattern Or - [1,2]\n"), "{out}");
    assert!(out.contains("node 6 21 26 pattern Or - [4,5]\n"), "{out}");
    assert!(parse_expression("{ let (x | y) = 1; }").is_ok());
    assert!(parse_expression("for x | y in a {}").is_ok());
    assert_eq!(
        reject("{ let x | y = 1; }"),
        (6, ErrorKind::LetAlternatives)
    );
    assert_eq!(reject("{ let | x = 1; }"), (6, ErrorKind::LetAlternatives));
    // A closure parameter is a single pattern: this is `|a|` with body `b | 1`.
    assert!(emit("|a | b| 1").ends_with("node 5 0 9 closure false false [1] - 4\nroot 5\neof 9\n"));
    assert_eq!(
        reject("match a { (.. | b) => 1 }"),
        (14, ErrorKind::ExpectedPunctuation)
    );
}

#[test]
fn range_ends_keep_statement_position() {
    assert_eq!(reject("{ a..loop {} [1] }"), (13, ErrorKind::StatementEnd));
    assert_eq!(reject("{ ..{} - 1 }"), (7, ErrorKind::StatementEnd));
    assert_eq!(
        reject("match a { _ => ..loop {} - 1, }"),
        (25, ErrorKind::MatchArmComma)
    );
    assert!(parse_expression("{ a..{b}.c }").is_ok());
    assert!(parse_expression("{ x = a..{} - 1 }").is_ok());
}

#[test]
fn captures_share_one_grouping_scratch() {
    let ast = parse_expression("(m!(a b), n![[c]], o!{})").unwrap();
    let lens: Vec<u32> = ast.captures().iter().map(|c| c.forest.len()).collect();
    assert_eq!(lens, [3, 3, 1]);
    let spans: Vec<Span> = ast.captures().iter().map(|c| c.span).collect();
    assert_eq!(spans[1], Span { lo: 12, hi: 17 });
    // A failed capture leaves nothing behind for the error path.
    assert_eq!(
        reject("(m!(a], 1)").1,
        ErrorKind::Tree(crate::tree::TreeErrorKind::MismatchedClose)
    );
}

#[test]
fn labels_and_lifetimes_cannot_name_keywords() {
    // rustc's `eat_label`: every keyword, `'static` and `'_` included.
    assert_eq!(reject("'fn: loop {}"), (0, ErrorKind::KeywordLabel));
    assert_eq!(reject("'_: {}"), (0, ErrorKind::KeywordLabel));
    assert_eq!(
        reject("loop { break 'static }"),
        (13, ErrorKind::KeywordLabel)
    );
    assert_eq!(
        reject("loop { continue 'fn }"),
        (16, ErrorKind::KeywordLabel)
    );
    // A raw name is a name unless its keyword cannot be raw.
    assert_eq!(reject("'r#self: {}"), (0, ErrorKind::RawLifetime));
    assert!(parse_expression("'r#fn: loop { break 'r#fn }").is_ok());
    assert!(parse_expression("'union: loop {}").is_ok());
    // rustc's `expect_lifetime` exempts `'static` and `'_` in types.
    assert_eq!(
        reject("{ let x: &'fn u8; }"),
        (10, ErrorKind::KeywordLifetime)
    );
    assert_eq!(reject("{ let x: &'r#_ u8; }"), (10, ErrorKind::RawLifetime));
    assert!(parse_expression("{ let x: (&'static u8, &'_ u8, &'r#fn u8); }").is_ok());
    // Captures stay opaque.
    assert!(parse_expression("m!('fn: loop {})").is_ok());
}

#[test]
fn rustc_recoveries_that_reject_valid_looking_syntax() {
    // `continue name` reads as a misspelled label, keywords included.
    assert_eq!(reject("continue as u8"), (9, ErrorKind::ContinueIdent));
    assert_eq!(
        reject("{ let x = continue else { return }; }"),
        (19, ErrorKind::ContinueIdent)
    );
    assert!(parse_expression("continue 'a as u8").is_ok());
    assert!(parse_expression("(continue) as u8").is_ok());
    // `x.await()` is a misuse of `await`; `x.await(1)` calls the value.
    assert_eq!(reject("x.await()"), (7, ErrorKind::AwaitCall));
    assert!(parse_expression("x.await(1)").is_ok());
    assert_eq!(reject("{ try {} catch }"), (9, ErrorKind::CatchAfterTry));
    assert!(parse_expression("{ try {} r#catch }").is_ok());
}

#[test]
fn a_leading_macro_continues_under_the_enclosing_restrictions() {
    // rustc parses a statement after its leading macro without statement
    // position, but with the restrictions of the expression holding the
    // block, so the range end `loop {} [1]` is an index here...
    let out = emit("{ m!(a)..loop {} [1] }");
    assert!(out.contains(" range false 1 "), "{out}");
    for src in [
        "{ x; m!(a)..{} [1] }",
        "{ m!{a}.b..loop {} [1] }",
        "{ let x = y else { m!(a)..loop {} [1] }; }",
        "{ || { m!(a)..loop {} [1] } }",
        "{ x + { m!(a)..loop {} [1] } }",
        "while x { m!(a) + S {} }",
    ] {
        assert!(parse_expression(src).is_ok(), "{src}");
    }
    // ...but a statement position or struct restriction around the block
    // carries into it.
    assert_eq!(
        reject("{ { m!(a)..loop {} [1] } }"),
        (19, ErrorKind::StatementEnd)
    );
    assert_eq!(
        reject("match x { _ => { m!(a)..loop {} [1] } }"),
        (32, ErrorKind::StatementEnd)
    );
    assert_eq!(
        reject("{ || -> u8 { m!(a)..loop {} [1] } }"),
        (28, ErrorKind::StatementEnd)
    );
    assert_eq!(
        reject("{ { let x = y else { m!(a)..loop {} [1] }; } }"),
        (36, ErrorKind::StatementEnd)
    );
    assert_eq!(
        reject("if { m!(a) + S {} } {}"),
        (15, ErrorKind::StatementEnd)
    );
    // A second operator loop in statement position follows a range.
    let out = emit("{ m!(a)..b..c }");
    assert!(
        out.contains(
            "node 3 2 10 range false 1 2\nnode 4 12 13 name \"c\"\nnode 5 2 13 range false 3 4\n"
        ),
        "{out}"
    );
    assert!(parse_expression("{ m!(a)..b = c }").is_ok());
    assert_eq!(reject("{ a..b = c }"), (7, ErrorKind::StatementEnd));
    assert_eq!(
        reject("{ m!(a)..b..c..d }"),
        (13, ErrorKind::ChainedOperator)
    );
    // A brace macro alone still ends its statement.
    assert!(parse_expression("{ m!{} [1] }").is_ok());
    let out = emit("{ m!{} - 1 }");
    assert!(out.contains("node 2 2 6 statement 1\n"), "{out}");
    assert!(out.contains("node 5 0 12 block Plain [2] 4\n"), "{out}");
}

/// An expression statement records whether the parser consumed its `;`:
/// once the expression is a macro expansion, spans cannot tell.
#[test]
fn statements_record_their_semicolon() {
    let ast = parse_expression("{ a; if c {} m!(); b }").expect("parses");
    let semis: Vec<bool> = ast
        .nodes()
        .iter()
        .filter_map(|node| match node.kind {
            Kind::Statement { semi, .. } => Some(semi),
            _ => None,
        })
        .collect();
    assert_eq!(semis, [true, false, true]);
}
