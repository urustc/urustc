//! Crate parsing and configuration.

use std::mem::size_of;

use super::config::{Configured, EffectRecord, configure};
use super::error::ErrorKind;
use super::parser::CRATE_NESTING_BUDGET;
use super::*;
use crate::configuration::{Config, Effect};

fn configured(src: &str) -> (Ast, Configured) {
    let mut ast = parse_crate(src).unwrap_or_else(|error| {
        panic!(
            "{src:?} rejected at {}: {}",
            error.offset,
            error.kind.message()
        )
    });
    let configured = configure(&mut ast, src, &Config::course(&[]))
        .unwrap_or_else(|error| panic!("{src:?} misconfigured at {}", error.offset));
    (ast, configured)
}

fn reject(src: &str) -> (u32, ErrorKind) {
    match parse_crate(src) {
        Ok(_) => panic!("{src:?} accepted"),
        Err(error) => (error.offset, error.kind),
    }
}

fn emit(src: &str) -> String {
    let mut out = Vec::new();
    match crate::ast_text::emit_crate_ast(src, &Config::course(&[]), &mut out) {
        Ok(()) => String::from_utf8(out).expect("records are UTF-8"),
        Err(_) => panic!("{src:?} rejected"),
    }
}

#[test]
fn crate_payloads_are_compact() {
    // Ordinary nodes keep their the expression parser size; item
    // headers and the uncommon payloads live in their own arrays.
    assert_eq!(size_of::<Node>(), 24);
    assert_eq!(size_of::<Item>(), 40);
    assert_eq!(size_of::<GenericParam>(), 24);
    assert_eq!(size_of::<FnType>(), 20);
    assert_eq!(size_of::<FieldDef>(), 16);
    assert_eq!(size_of::<VariantDef>(), 24);
    assert_eq!(size_of::<UseTree>(), 20);
    assert_eq!(size_of::<AttrCapture>(), 20);
    assert_eq!(size_of::<Owner>(), 8);
    assert_eq!(size_of::<ItemModifier>(), 16);
    assert_eq!(size_of::<EffectRecord>(), 12);
}

#[test]
fn empty_crate() {
    assert_eq!(emit(""), "active [0]\nnode 0 0 0 crate []\nroot 0\neof 0\n");
}

#[test]
fn crate_syntax_gets_the_crate_budget() {
    crate::on_a_deep_stack(crate_syntax_budget);
}

fn crate_syntax_budget() {
    let budget = CRATE_NESTING_BUDGET as usize;
    let cases = [
        ("", "mod m { ", "", "}"),
        ("", "fn f() { ", "", "}"),
        ("type T = ", "&", "u8;", ""),
        ("type T = ", "Vec<", "u8", ">"),
        ("use ", "a::{", "b", "}"),
        ("fn f(", "(", "x", ")"),
    ];
    for (head, open, middle, close) in cases {
        let deep = format!(
            "{head}{}{middle}{}",
            open.repeat(budget),
            close.repeat(budget)
        );
        let (offset, kind) = reject(&deep);
        assert_eq!(kind, ErrorKind::CrateNesting, "{open:?}");
        assert!(offset as usize <= deep.len(), "{open:?}");
    }
    let shallow = format!("{}{}", "mod m { ".repeat(32), "}".repeat(32));
    assert!(parse_crate(&shallow).is_ok());
    // Deeply nested decision trees (like cranelift ISLE's ~170 nested if/while
    // blocks) parse cleanly within the crate budget.
    let nested_ifs = format!(
        "fn f(a: bool) {{ {}() {} }}",
        "if a { ".repeat(180),
        "} ".repeat(180)
    );
    assert!(parse_crate(&nested_ifs).is_ok());
    let expr = format!(
        "const X: u8 = {}1{};",
        "(".repeat(budget),
        ")".repeat(budget)
    );
    assert_eq!(reject(&expr).1, ErrorKind::CrateNesting);
}

#[test]
fn long_item_lists_are_iterative() {
    let src = "fn f(){}\n".repeat(100_000);
    let (ast, configured) = configured(&src);
    assert_eq!(ast.items.len(), 100_000);
    assert_eq!(
        configured.active(ast.nodes().len() as u32).count(),
        ast.nodes().len()
    );
}

#[test]
fn only_active_literals_are_decoded() {
    let src = "#[cfg(false)] const A: u8 = 1bad; const B: u8 = 2; const C: u8 = 3;";
    let (ast, configured) = configured(src);
    assert_eq!(configured.disabled, vec![0..4]);
    let kinds: Vec<_> = ast
        .nodes()
        .iter()
        .filter_map(|node| match node.kind {
            Kind::Literal(id) => Some(Some(id.0)),
            Kind::DeferredLiteral(_) => Some(None),
            _ => None,
        })
        .collect();
    assert_eq!(kinds, [None, Some(0), Some(1)]);
    // The enabled literal with a bad suffix is diagnosed only when active.
    let mut ast = parse_crate("const A: u8 = 1bad;").unwrap();
    assert!(configure(&mut ast, "const A: u8 = 1bad;", &Config::course(&[])).is_err());
}

#[test]
fn disabled_owners_hide_their_descendants() {
    let src = "#[cfg(false)] mod m { #[cfg(bad())] fn f() {} } #[cfg(true)] fn g() {}";
    let (ast, configured) = configured(src);
    let owners: Vec<_> = configured
        .owners
        .iter()
        .map(|owner| (owner.node.index(), owner.enabled))
        .collect();
    let last = ast.nodes().len() as u32 - 1;
    assert_eq!(owners.len(), 2);
    assert!(!owners[0].1 && owners[1].1);
    assert!(!configured.active(last + 1).any(|id| id <= owners[0].0));
}

#[test]
fn cfg_attr_effects_keep_global_parents() {
    let src =
        "#[cfg_attr(true, allow(x), cfg(true))] fn f() {} #[cfg_attr(true, cfg(false))] fn g() {}";
    let (_, configured) = configured(src);
    let effects: Vec<_> = configured
        .effects
        .iter()
        .map(|effect| (effect.capture, effect.parent(), effect.effect))
        .collect();
    assert_eq!(
        effects,
        [
            (0, None, Effect::CfgAttr(true)),
            (0, Some(0), Effect::Keep),
            (0, Some(0), Effect::Cfg(true)),
            (1, None, Effect::CfgAttr(true)),
            (1, Some(3), Effect::Cfg(false)),
        ]
    );
}

#[test]
fn angle_brackets_split_compound_tokens() {
    for src in [
        "fn f() { let x: Vec<Vec<u8>>= v; }",
        "type T = Vec<Vec<Vec<u8>>>;",
        "type T = <<A as B>::C as D>::E;",
        "fn f<T>() where T: Fn(u8)->u8 {}",
        "fn f() { g::<<A as B>::C>(); }",
        "impl<T> S<T> {}",
        "impl <A as B>::C {}",
    ] {
        assert!(parse_crate(src).is_ok(), "{src:?}");
    }
}

#[test]
fn fragments_keep_pa4_rules() {
    // A fragment decodes literals eagerly and has no attributes.
    assert!(parse_expression("#[a] 1").is_err());
    let ast = parse_expression("1").unwrap();
    assert!(matches!(ast.node(ast.root()).kind, Kind::Literal(_)));
}

#[test]
fn trait_impls_name_a_trait_path() {
    // rustc's `ExpectedTraitInTraitImplFoundType`, at the first type.
    for (src, offset) in [
        ("impl dyn A for S {}", 5),
        ("unsafe impl impl A for S {}", 12),
        ("impl <S as T>::A for X {}", 5),
        ("impl<T> &T for S {}", 8),
    ] {
        assert_eq!(reject(src), (offset, ErrorKind::ImplTrait), "{src:?}");
    }
    for src in [
        "impl Fn() for S {}",
        "impl !A for S {}",
        "impl dyn A + Send {}",
        "impl a::B<u8> for S {}",
    ] {
        assert!(parse_crate(src).is_ok(), "{src:?}");
    }
}

#[test]
fn rustc_item_checks_after_the_kind() {
    // `parse_item_common`, `parse_item_impl` and `complain_if_pub_macro`
    // report these while parsing, at the keyword, type or visibility.
    for (src, offset, kind) in [
        ("default struct S;", 0, ErrorKind::ModifierNotPermitted),
        ("final use a;", 0, ErrorKind::ModifierNotPermitted),
        (
            "fn f() { final struct S; }",
            9,
            ErrorKind::ModifierNotPermitted,
        ),
        ("pub m!();", 0, ErrorKind::MacroVisibility),
        (
            "pub(crate) macro_rules! m {}",
            0,
            ErrorKind::MacroVisibility,
        ),
        ("default impl S {}", 13, ErrorKind::InherentImplModifier),
        ("unsafe auto struct S {}", 7, ErrorKind::ItemQualifier),
    ] {
        assert_eq!(reject(src), (offset, kind), "{src:?}");
    }
    for src in [
        "impl S { default fn f() {} default const C: u8 = 1; default type T = u8; }",
        "default impl<T> A for T {}",
        "trait A { final fn f() {} }",
        "final impl A for S {}",
        "unsafe impl A for S {}",
        "unsafe impl S {}",
        "impl !S {}",
        "unsafe auto trait T {}",
        "fn default() {} struct default;",
        "fn f() { default; union as u8; }",
    ] {
        assert!(parse_crate(src).is_ok(), "{src:?}");
    }
}

#[test]
fn receivers_follow_parse_self_param() {
    for (src, offset, kind) in [
        (
            "impl S { fn f(&self: Self) {} }",
            21,
            ErrorKind::ReceiverType,
        ),
        (
            "impl S { fn f(&'a mut self: Self) {} }",
            28,
            ErrorKind::ReceiverType,
        ),
        (
            "impl S { fn f(x: u8, self) {} }",
            21,
            ErrorKind::SelfParamNotFirst,
        ),
        (
            "impl S { fn f(x: u8, &mut self) {} }",
            21,
            ErrorKind::SelfParamNotFirst,
        ),
    ] {
        assert_eq!(reject(src), (offset, kind), "{src:?}");
    }
    // `&mut self::X` is a pattern; telling it apart takes a fourth token.
    let (ast, _) = configured("fn f(&mut self::X: u8, self::Y: u8) {}");
    let refs = ast
        .nodes()
        .iter()
        .filter(|node| matches!(node.kind, Kind::ReferencePattern { mutable: true, .. }))
        .count();
    assert_eq!(refs, 1);
    for src in [
        "impl S { fn f(self: Box<Self>, x: u8) {} }",
        "impl S { fn f(mut self: Self) {} fn g(&'a mut self) {} }",
        "fn f(&self::X: u8) {}",
    ] {
        assert!(parse_crate(src).is_ok(), "{src:?}");
    }
}

#[test]
fn generic_rules_follow_rustc() {
    for (src, offset, kind) in [
        (
            "struct S<const N: u8 = a::b>;",
            23,
            ErrorKind::ConstArgBraces,
        ),
        ("struct S<const N: u8 = &x>;", 23, ErrorKind::ConstArgBraces),
        (
            "struct S<const N: u8 = 1 + 2>;",
            23,
            ErrorKind::ConstArgBraces,
        ),
        (
            "fn f<T: ?const Sized>() {}",
            9,
            ErrorKind::ExpectedPathSegment,
        ),
        (
            "fn f() where for<'a> 'a: 'b {}",
            21,
            ErrorKind::ExpectedPathSegment,
        ),
        (
            "fn f() where T: A where U: B {}",
            24,
            ErrorKind::MultipleWhereClauses,
        ),
        (
            "type A where T: X, where U: Y = u8;",
            25,
            ErrorKind::MultipleWhereClauses,
        ),
        (
            "fn f() -> impl Sized + use<self> {}",
            27,
            ErrorKind::ExpectedIdentifier,
        ),
        (
            "fn f() { Vec::<u8>>::new(); }",
            18,
            ErrorKind::UnmatchedAngle,
        ),
        (
            "fn f() { <T>::a::<u8> > ::b; }",
            22,
            ErrorKind::UnmatchedAngle,
        ),
    ] {
        assert_eq!(reject(src), (offset, kind), "{src:?}");
    }
    for src in [
        "struct S<const N: u8 = 3, const M: u8 = -1, const K: u8 = { 1 + 2 }, const J: u8 = N>;",
        "struct S<T: Copy+= u8>(T);",
        "trait A { type T: Copy+= u8; }",
        "fn f() -> impl Sized + use<'a, T, Self> {}",
        "fn f() { a::<u8> > b; a::b > ::c; }",
    ] {
        assert!(parse_crate(src).is_ok(), "{src:?}");
    }
    // An associated type may have where clauses on both sides of its type;
    // they form one list in source order.
    let src = "impl A for S { type T where Self: B = u8 where Self: C; }";
    let (ast, _) = configured(src);
    let alias = ast
        .items
        .iter()
        .find(|item| matches!(item.kind, ItemKind::TypeAlias { .. }))
        .expect("the alias");
    let spans: Vec<_> = ast
        .list(alias.where_clause)
        .iter()
        .map(|&id| ast.nodes()[id as usize].span.lo)
        .collect();
    assert_eq!(spans, [28, 47]);
}

#[test]
fn lists_need_syntax_after_attributes() {
    for (src, offset, kind) in [
        ("struct S { #[a] }", 16, ErrorKind::ExpectedIdentifier),
        ("struct S(#[a]);", 13, ErrorKind::ExpectedPathSegment),
        ("enum E { A, #[a] }", 17, ErrorKind::ExpectedIdentifier),
        (
            "fn f() { let S { x, #[a] } = s; }",
            25,
            ErrorKind::ExpectedIdentifier,
        ),
        (
            "fn f() { let S { #[a] .. } = s; }",
            22,
            ErrorKind::ExpectedIdentifier,
        ),
    ] {
        assert_eq!(reject(src), (offset, kind), "{src:?}");
    }
    assert!(parse_crate("fn f() { let S { #[a] x, .. } = s; }").is_ok());
}

#[test]
fn reference_patterns_reject_bare_ranges() {
    // rustc's `ban_pat_range_if_ambiguous`, at the range.
    for (src, offset) in [
        ("fn f() { match x { &0..=5 => {} } }", 20),
        ("fn f() { match x { &mut ..=5 => {} } }", 24),
    ] {
        assert_eq!(
            reject(src),
            (offset, ErrorKind::AmbiguousRangePattern),
            "{src:?}"
        );
    }
    assert!(parse_crate("fn f() { match x { &(0..=5) | &x @ 1..=2 => {} } }").is_ok());
}

#[test]
fn removed_subtrees_merge_the_ranges_they_contain() {
    let mut configured = Configured::default();
    configured.disabled = vec![0..2, 5..7, 8..9, 12..14];
    for range in [15..16, 10..11, 4..10, 2..3] {
        configured.remove_later(range);
    }
    assert_eq!(configured.disabled.len(), 4, "removals wait for settling");
    configured.settle_removed();
    assert_eq!(
        configured.disabled,
        vec![0..2, 2..3, 4..10, 10..11, 12..14, 15..16]
    );
}

#[test]
fn appended_items_complete_nothing() {
    let edition = crate::edition::Edition::default();
    let appended = |own: &str| {
        let text = format!("{own}\n#[macro_use]\nextern crate std;\n");
        let ast = parse_crate_appended(&text, own.len(), edition, false);
        (text, ast)
    };
    // After a whole crate they are items as any others.
    for own in ["", "#![no_std] struct S;", "mod a; // end", "/* a */"] {
        let (text, ast) = appended(own);
        let whole = parse_crate(&text).expect("a crate");
        assert_eq!(format!("{:?}", ast.expect(own)), format!("{whole:?}"));
    }
    // What the source leaves open is its own error, though the text as a
    // whole is a crate for some.
    for own in ["pub", "#[inline]", "/// doc", "mod", "fn f() {", "/* a"] {
        let error = appended(own).1.expect_err(own);
        assert_eq!((error.offset, error.kind), reject(own), "{own:?}");
    }
}
