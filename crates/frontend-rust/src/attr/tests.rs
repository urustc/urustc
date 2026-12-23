//! Attribute syntax beyond the shipped fixtures.

use super::*;

/// The first root attribute of `src`, its path and the sibling after it.
fn first(src: &str) -> Result<(Attr, String, u32), AttrError> {
    let forest = Forest::build(src).unwrap();
    let mut at = 0;
    let (attr, next) = loop {
        assert!(at < forest.len(), "{src:?} has no attribute");
        match parse_attribute(&forest, src, at, forest.len())? {
            Some(found) => break found,
            None => at = forest.node(at).after,
        }
    };
    let path = match attr.kind {
        AttrKind::Normal(item) => {
            let segments: Vec<_> = item.path.segments(&forest, src).collect();
            let root = if item.path.is_absolute(&forest) {
                "::"
            } else {
                ""
            };
            format!("{root}{}", segments.join("::"))
        }
        AttrKind::Doc(_) => "doc".into(),
    };
    Ok((attr, path, next))
}

fn item(src: &str) -> (AttrItem, String) {
    let (attr, path, _) = first(src).unwrap_or_else(|error| panic!("{src:?}: {error:?}"));
    let AttrKind::Normal(item) = attr.kind else {
        panic!("{src:?} is a doc comment")
    };
    (item, path)
}

fn fails(src: &str, offset: u32, kind: AttrErrorKind) {
    assert_eq!(
        first(src).err(),
        Some(AttrError { offset, kind }),
        "{src:?}"
    );
}

#[test]
fn reads_paths_and_inputs() {
    let (attr, path, next) = first("#![a::b(c)] x").unwrap();
    assert_eq!(
        (attr.style, attr.span, path.as_str(), next),
        (Style::Inner, Span { lo: 0, hi: 11 }, "a::b", 8)
    );
    assert_eq!(item("#[x]").0.input, AttrInput::Word);
    assert_eq!(item("#[x(y)]").0.input, AttrInput::Group(3));
    assert_eq!(item("#[x[y]]").0.input, AttrInput::Group(3));
    assert_eq!(item("#[x{y}]").0.input, AttrInput::Group(3));
    assert_eq!(
        item("#[x = a + (b)]").0.input,
        AttrInput::Value { first: 4, after: 8 }
    );
    // Whitespace and comments may separate every token.
    assert_eq!(item("# ! /* c */ [ :: a :: r#b ]").1, "::a::b");
    assert_eq!(
        item("#[unsafe ( r#unsafe :: x = 1 )]").0.safety,
        Safety::Unsafe
    );
}

#[test]
fn applies_edition_2024_keyword_rules() {
    for path in [
        "self",
        "super::x",
        "crate::x",
        "Self",
        "r#fn",
        "r#gen",
        "r#type::r#match",
        "union",
        "macro_rules",
        "safe",
        "raw",
    ] {
        item(&format!("#[{path}]"));
    }
    for (src, offset) in [
        ("#[_]", 2),
        ("#[r#_]", 2),
        ("#[r#self]", 2),
        ("#[r#crate::x]", 2),
        ("#[a::fn]", 5),
        ("#[try]", 2),
        ("#[async]", 2),
        ("#[true]", 2),
        ("#[1]", 2),
        ("#['a]", 2),
        ("#[a::<b>]", 5),
        ("#[a::::b]", 5),
    ] {
        fails(src, offset, AttrErrorKind::ExpectedPathSegment);
    }
}

#[test]
fn reports_missing_parts_after_the_sequence() {
    // A sequence that runs out reports the node after it, or the end of
    // the input.
    fails("#", 1, AttrErrorKind::ExpectedBracket);
    // A leading `#!` not followed by `[` is a shebang, so start later.
    fails(" #!", 3, AttrErrorKind::ExpectedBracket);
    fails(" #! x", 4, AttrErrorKind::ExpectedBracket);
    fails("x #", 3, AttrErrorKind::ExpectedBracket);
    fails("#(x)", 1, AttrErrorKind::ExpectedBracket);
    fails("#{x}", 1, AttrErrorKind::ExpectedBracket);
    fails("#[]", 3, AttrErrorKind::MissingPathSegment);
    fails("#[::]", 5, AttrErrorKind::MissingPathSegment);
    fails("#[a::] \n", 8, AttrErrorKind::MissingPathSegment);
    fails("#[a =]", 4, AttrErrorKind::ExpectedValue);
    fails("#[a b]", 4, AttrErrorKind::ExpectedInput);
    fails("#[a, b]", 3, AttrErrorKind::ExpectedInput);
    fails("#[a == b]", 4, AttrErrorKind::ExpectedInput);
    fails("#[a() = b]", 3, AttrErrorKind::ExpectedInput);
    fails("#[a [] []]", 4, AttrErrorKind::ExpectedInput);
}

#[test]
fn checks_unsafe_wrappers() {
    for src in [
        "#[unsafe]",
        "#[unsafe = x]",
        "#[unsafe[x]]",
        "#[unsafe{x}]",
        "#[unsafe(x) y]",
        "#[unsafe(x)(y)]",
    ] {
        fails(src, 0, AttrErrorKind::UnsafeWithoutParens);
    }
    fails("#[unsafe(unsafe)]", 0, AttrErrorKind::NestedUnsafe);
    fails("x #[unsafe(unsafe(a))]", 2, AttrErrorKind::NestedUnsafe);
    fails("#[unsafe(x y)]", 11, AttrErrorKind::ExpectedInput);
    // `r#unsafe` is a path, not the wrapper.
    let (item, path) = item("#[r#unsafe(x)]");
    assert_eq!((item.safety, path.as_str()), (Safety::Safe, "unsafe"));
}

#[test]
fn doc_comments_are_doc_attributes() {
    let src = "/// a\n#[x]";
    let forest = Forest::build(src).unwrap();
    let (attr, next) = parse_attribute(&forest, src, 0, forest.len())
        .unwrap()
        .unwrap();
    assert_eq!(attr.kind, AttrKind::Doc(Span { lo: 3, hi: 5 }));
    assert_eq!((attr.style, next), (Style::Outer, 1));
    assert!(
        parse_attribute(&forest, src, 1, forest.len())
            .unwrap()
            .is_some()
    );
    let forest = Forest::build("x").unwrap();
    assert_eq!(parse_attribute(&forest, "x", 0, 1), Ok(None));
}

#[test]
fn items_fill_a_bounded_sibling_range() {
    // `cfg_attr` lists attributes between commas; an item ends at its
    // range even when more siblings follow.
    let src = "(a = 1, unsafe(b), c)";
    let forest = Forest::build(src).unwrap();
    let value = parse_item(&forest, src, 1..4, 0).unwrap();
    assert_eq!(value.input, AttrInput::Value { first: 3, after: 4 });
    let wrapped = parse_item(&forest, src, 5..8, 0).unwrap();
    assert_eq!(wrapped.safety, Safety::Unsafe);
    assert!(wrapped.path.is_word(&forest, src, "b"));
    assert_eq!(
        parse_item(&forest, src, 4..4, 0),
        Err(AttrError {
            offset: 6,
            kind: AttrErrorKind::MissingPathSegment
        })
    );
}
