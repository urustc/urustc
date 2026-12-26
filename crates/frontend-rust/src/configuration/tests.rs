//! Configuration beyond the shipped fixtures.

use super::*;
use crate::attr::parse_attribute;
use crate::tree::Forest;

fn config(options: &[&str]) -> Config {
    let options: Vec<_> = options
        .iter()
        .map(|text| parse_option(text).unwrap())
        .collect();
    Config::course(&options)
}

/// The effects of the root attributes of `src`, rendered as
/// `PARENT EFFECT`, or the error.
fn effects_with(src: &str, config: &Config) -> Result<Vec<String>, SourceError> {
    let forest = Forest::build(src)?;
    let mut configurer = Configurer::new(&forest, src, config);
    let mut effects = Vec::new();
    let mut at = 0;
    while at < forest.len() {
        match parse_attribute(&forest, src, at, forest.len())? {
            Some((attr, next)) => {
                configurer.apply(attr, &mut effects)?;
                at = next;
            }
            None => at = forest.node(at).after,
        }
    }
    Ok(effects
        .iter()
        .map(|effect| {
            let parent = effect.parent.map_or("root".into(), |id| id.to_string());
            format!("{parent} {}", effect.effect.name())
        })
        .collect())
}

fn effects(src: &str) -> Vec<String> {
    effects_with(src, &config(&[])).unwrap_or_else(|error| panic!("{src:?}: {error:?}"))
}

/// The value of `#[cfg(predicate)]`.
fn eval_with(predicate: &str, config: &Config) -> Result<bool, SourceError> {
    let effects = effects_with(&format!("#[cfg({predicate})]"), config)?;
    Ok(effects == ["root cfg=true"])
}

fn eval(predicate: &str) -> bool {
    eval_with(predicate, &config(&[])).unwrap_or_else(|error| panic!("{predicate:?}: {error:?}"))
}

fn fails(src: &str, offset: u32, kind: CfgErrorKind) {
    assert_eq!(
        effects_with(src, &config(&[])),
        Err(SourceError::new(offset, kind.message())),
        "{src:?}"
    );
}

#[test]
fn course_profile() {
    for predicate in [
        "unix",
        "target_has_atomic",
        "target_has_atomic_load_store",
        "target_thread_local",
        r#"target_arch = "x86_64""#,
        r#"target_os = "linux""#,
        r#"target_env = "gnu""#,
        r#"target_abi = """#,
        r#"target_vendor = "unknown""#,
        r#"target_endian = "little""#,
        r#"target_family = "unix""#,
        r#"target_pointer_width = "64""#,
        r#"panic = "abort""#,
    ] {
        assert!(eval(predicate), "{predicate}");
    }
    for feature in ["fxsr", "sse", "sse2"] {
        assert!(eval(&format!("target_feature = \"{feature}\"")));
    }
    for width in ["8", "16", "32", "64", "ptr"] {
        for key in [
            "target_has_atomic",
            "target_has_atomic_load_store",
            "target_has_atomic_primitive_alignment",
        ] {
            assert!(eval(&format!("{key} = \"{width}\"")), "{key}={width}");
        }
    }
    for predicate in [
        "windows",
        "debug_assertions",
        "overflow_checks",
        "test",
        "proc_macro",
        "doc",
        "miri",
        "target_has_atomic_primitive_alignment",
        "target_os",
        "panic",
        "all",
        "any",
        "not",
        r#"target_has_atomic = "128""#,
        r#"target_has_atomic_load_store = "128""#,
        r#"target_feature = "avx""#,
        r#"target_feature = "sse3""#,
        r#"panic = "unwind""#,
        r#"target_os = "Linux""#,
        r#"unix = """#,
        r#"target_object_format = "elf""#,
        r#"all = "x""#,
    ] {
        assert!(!eval(predicate), "{predicate}");
    }
}

#[test]
fn command_line_options() {
    let custom = config(&[
        "a",
        "r#gen",
        r#"feature="x""#,
        r#" feature = r"y" "#,
        r#"feature="x""#,
        r#"k="v\u{2014}""#,
        "/* c */ b",
    ]);
    for predicate in [
        "a",
        "r#gen",
        "b",
        r#"feature = "x""#,
        r#"feature = "y""#,
        r#"k = "v—""#,
        r##"feature = r#"x"#"##,
    ] {
        assert!(eval_with(predicate, &custom).unwrap(), "{predicate}");
    }
    // A key/value does not set the bare flag.
    for predicate in ["feature", "k", r#"a = """#, r#"feature = "z""#] {
        assert!(!eval_with(predicate, &custom).unwrap(), "{predicate}");
    }
    assert_eq!(
        parse_option("r#true"),
        Ok(CfgOption {
            name: "true".into(),
            value: None
        })
    );
    assert!(eval_with("r#true", &config(&["r#true"])).unwrap());
    assert!(!eval_with("r#false", &config(&["r#true"])).unwrap());
    for invalid in [
        "",
        " ",
        "gen",
        "fn",
        "true",
        "_",
        "r#self",
        "r#crate",
        "1",
        "a b",
        "a=",
        "a=b",
        "a=1",
        r#"a="x"y"#,
        r#"a=b"x""#,
        r#"a=c"x""#,
        r#"a="\q""#,
        r#"a="x"="y""#,
        "a::b",
        "a(b)",
        "\"a\"",
        "a=\"x",
        "unix",
        "windows",
        "debug_assertions",
        "r#unix",
        "panic=\"unwind\"",
        "proc_macro",
        "overflow_checks",
        "target_os=\"windows\"",
        "target_has_atomic",
        "target_custom",
        "target_feature=\"avx\"",
    ] {
        assert!(parse_option(invalid).is_err(), "{invalid:?}");
    }
    for valid in ["test", "feature=\"std\"", "doc", "r#target", "targets"] {
        assert!(parse_option(valid).is_ok(), "{valid:?}");
    }
}

#[test]
fn evaluates_operators_and_literals() {
    assert!(eval("all()"));
    assert!(!eval("any()"));
    assert!(eval("all(unix, not(windows), any(false, true),)"));
    assert!(!eval("all(unix, windows)"));
    assert!(eval("not(not(unix))"));
    assert!(eval("true"));
    assert!(!eval("r#true"));
    // Raw names compare without the prefix.
    assert!(eval("r#unix"));
    assert!(eval("r#all(r#unix)"));
    assert!(eval(r#"target_os = "lin\x75x""#));
    assert!(eval(r##"target_os = r#"linux"#"##));
}

#[test]
fn validates_every_operand() {
    fails(
        "#[cfg(any(true, bad()))]",
        16,
        CfgErrorKind::UnknownOperator,
    );
    fails("#[cfg(all(false, not()))]", 17, CfgErrorKind::NotArity);
    fails(
        "#[cfg(not(true, bad()))]",
        16,
        CfgErrorKind::UnknownOperator,
    );
    // A cfg's predicates are counted before any is read (the reference).
    fails("#[cfg(unix, bad())]", 0, CfgErrorKind::CfgArity);
    fails(
        r#"#[cfg(any(true, a = "\q"))]"#,
        20,
        CfgErrorKind::Literal(LiteralErrorKind::InvalidEscape),
    );
}

#[test]
fn reports_malformed_predicates() {
    fails("#[cfg(any(unix,,))]", 15, CfgErrorKind::ExpectedPredicate);
    fails("#[cfg(,)]", 6, CfgErrorKind::ExpectedPredicate);
    fails("#[cfg(not(,))]", 10, CfgErrorKind::ExpectedPredicate);
    fails("#[cfg(1)]", 6, CfgErrorKind::ExpectedPredicateName);
    fails("#[cfg(\"unix\")]", 6, CfgErrorKind::ExpectedPredicateName);
    fails("#[cfg(fn)]", 6, CfgErrorKind::ExpectedOptionIdentifier);
    fails("#[cfg(self)]", 6, CfgErrorKind::ExpectedOptionIdentifier);
    fails("#[cfg(r#self)]", 6, CfgErrorKind::ExpectedOptionIdentifier);
    fails("#[cfg(_)]", 6, CfgErrorKind::ExpectedOptionIdentifier);
    fails("#[cfg(::a)]", 6, CfgErrorKind::ExpectedPredicateName);
    fails("#[cfg((a))]", 6, CfgErrorKind::ExpectedPredicateName);
    fails("#[cfg(a::b)]", 6, CfgErrorKind::ExpectedArguments);
    fails("#[cfg(all[unix])]", 6, CfgErrorKind::ExpectedArguments);
    fails("#[cfg(all{unix})]", 6, CfgErrorKind::ExpectedArguments);
    fails("#[cfg(all() x)]", 6, CfgErrorKind::ExpectedArguments);
    fails(r#"#[cfg(a = "x" "y")]"#, 6, CfgErrorKind::ExpectedOneString);
    fails("#[cfg(a = )]", 6, CfgErrorKind::ExpectedOneString);
    fails("#[cfg(any(a =, b))]", 10, CfgErrorKind::ExpectedOneString);
    fails("#[cfg(a = b)]", 10, CfgErrorKind::ExpectedString);
    fails("#[cfg(a = 'x')]", 10, CfgErrorKind::ExpectedString);
    fails("#[cfg(a = c\"x\")]", 10, CfgErrorKind::ExpectedString);
    fails("#[cfg(a = (\"x\"))]", 6, CfgErrorKind::ExpectedOneString);
    fails(
        "#[cfg(a = r\"x\"s)]",
        10,
        CfgErrorKind::Literal(LiteralErrorKind::NonNumericSuffix),
    );
    // Non-raw `true` and `false` are complete literal predicates.
    fails("#[cfg(true(x))]", 6, CfgErrorKind::BoolArguments);
    fails(r#"#[cfg(true = "x")]"#, 6, CfgErrorKind::BoolArguments);
    fails(
        r#"#[cfg(any(unix, false = ""))]"#,
        16,
        CfgErrorKind::BoolArguments,
    );
    fails(
        r#"#[cfg_attr(false = "x", y)]"#,
        11,
        CfgErrorKind::BoolArguments,
    );
    assert!(!eval(r#"r#true = "x""#));
    assert!(!eval(r#"r#false = "x", "#));
    fails(
        "#[cfg(target(os = \"linux\"))]",
        6,
        CfgErrorKind::UnknownOperator,
    );
    fails("#[cfg(version(\"1.0\"))]", 6, CfgErrorKind::UnknownOperator);
    fails("#[cfg = \"unix\"]", 0, CfgErrorKind::RequiresParens);
    fails("#[cfg_attr]", 0, CfgErrorKind::RequiresParens);
    fails("#[cfg_attr[unix, x]]", 0, CfgErrorKind::RequiresParens);
    // cfg and cfg_attr are safe attributes, also when a cfg_attr produces
    // them; an unselected cfg_attr does not demand its items.
    fails("#[unsafe(cfg(unix))]", 0, CfgErrorKind::UnsafeCfg);
    fails("#[unsafe(cfg)]", 0, CfgErrorKind::UnsafeCfg);
    fails("x #[unsafe(cfg_attr(unix, y))]", 2, CfgErrorKind::UnsafeCfg);
    fails(
        "#[cfg_attr(unix, unsafe(r#cfg(unix)))]",
        0,
        CfgErrorKind::UnsafeCfg,
    );
    assert_eq!(
        effects("#[cfg_attr(windows, unsafe(cfg(unix)))]"),
        ["root cfg_attr=false"]
    );
    assert_eq!(
        effects("#[unsafe(r#unsafe(cfg))] #[unsafe(::cfg(x))]"),
        ["root keep", "root keep"]
    );
    // The reference finds a cfg_attr's comma, and counts a cfg's
    // predicates, before it reads a predicate.
    fails("x #[cfg_attr()] y", 2, CfgErrorKind::CfgAttrComma);
    fails("#[cfg_attr(foo(bar))]", 0, CfgErrorKind::CfgAttrComma);
    fails(
        r#"#[cfg(feature = "x", foo(bar))]"#,
        0,
        CfgErrorKind::CfgArity,
    );
    fails("#[cfg(unix,,)]", 0, CfgErrorKind::CfgArity);
    fails("#[cfg(foo(bar),)]", 6, CfgErrorKind::UnknownOperator);
    fails(
        "#[cfg_attr(unix x, y)]",
        11,
        CfgErrorKind::ExpectedArguments,
    );
    fails(
        "#[cfg_attr(unix, a b)]",
        19,
        CfgErrorKind::Attr(AttrErrorKind::ExpectedInput),
    );
}

#[test]
fn nesting_limits() {
    let nested = |depth: usize| format!("{}unix{}", "not(".repeat(depth), ")".repeat(depth));
    // The operand of `cfg` is level 1; 127 operators reach level 128.
    assert!(!eval(&nested(127)));
    assert!(eval(&nested(126)));
    let deep = format!("#[cfg({})]", nested(128));
    fails(&deep, 6 + 4 * 128, CfgErrorKind::PredicateNesting);
    // `cfg_attr` expansions: 128 levels are allowed.
    let chain = |depth: usize| {
        format!(
            "#[{}inline{}]",
            "cfg_attr(unix, ".repeat(depth),
            ")".repeat(depth)
        )
    };
    let allowed = effects(&chain(128));
    assert_eq!(allowed.len(), 129);
    assert_eq!(allowed[128], "127 keep");
    fails(
        &format!("x {}", chain(129)),
        2,
        CfgErrorKind::CfgAttrNesting,
    );
    // An unselected expansion is not demanded, so its depth is not checked.
    let unselected = format!(
        "#[cfg_attr(windows, {})]",
        &chain(200)[2..chain(200).len() - 1]
    );
    assert_eq!(effects(&unselected), ["root cfg_attr=false"]);
}

#[test]
fn cfg_attr_expands_in_order_with_provenance() {
    assert_eq!(
        effects("#[cfg_attr(all(), a, cfg_attr(unix, cfg(windows), b), c)] #[d] /// e\n"),
        [
            "root cfg_attr=true",
            "0 keep",
            "0 cfg_attr=true",
            "2 cfg=false",
            "2 keep",
            "0 keep",
            "root keep",
            "root keep",
        ]
    );
    // An unselected cfg_attr validates attribute syntax but evaluates no
    // nested predicate and allows any attribute name.
    assert_eq!(
        effects(
            "#[cfg_attr(windows, cfg(bad()), cfg_attr(), crate_name = \"x\", unsafe(no_mangle))]"
        ),
        ["root cfg_attr=false"]
    );
    fails(
        "#[cfg_attr(windows, ::)]",
        24,
        CfgErrorKind::Attr(AttrErrorKind::ExpectedPathSegment),
    );
    fails(
        "#[cfg_attr(windows, a,, b)]",
        22,
        CfgErrorKind::Attr(AttrErrorKind::ExpectedPathSegment),
    );
    // Every listed attribute is validated before any is expanded.
    fails(
        "#[cfg_attr(unix, cfg(bad()), ::)]",
        33,
        CfgErrorKind::Attr(AttrErrorKind::ExpectedPathSegment),
    );
    // Selected expansions cannot produce crate_name or crate_type, at any
    // depth; the error is at the source attribute.
    fails(
        "x #[cfg_attr(unix, cfg_attr(all(), crate_type = \"lib\"))]",
        2,
        CfgErrorKind::CrateAttribute,
    );
    fails(
        "#[cfg_attr(unix, r#crate_name)]",
        0,
        CfgErrorKind::CrateAttribute,
    );
    assert_eq!(
        effects("#![crate_name = \"x\"] #[cfg_attr(unix, a::crate_name)]").len(),
        3
    );
}

#[test]
fn enabled_means_every_produced_cfg_is_true() {
    let src = "#[cfg_attr(unix, cfg(unix), cfg_attr(unix, cfg(false)))] #[cfg(unix)]";
    let forest = Forest::build(src).unwrap();
    let config = config(&[]);
    let mut configurer = Configurer::new(&forest, src, &config);
    let mut effects = Vec::new();
    let (first, next) = parse_attribute(&forest, src, 0, forest.len())
        .unwrap()
        .unwrap();
    assert_eq!(configurer.apply(first, &mut effects), Ok(false));
    let (second, _) = parse_attribute(&forest, src, next, forest.len())
        .unwrap()
        .unwrap();
    assert_eq!(configurer.apply(second, &mut effects), Ok(true));
    // Produced attributes keep the source attribute's span.
    assert_eq!(effects.len(), 5);
    assert!(
        effects[..4]
            .iter()
            .all(|effect| effect.attr.span == first.span)
    );
}

#[test]
fn effect_records_are_compact() {
    // One record per demanded attribute (257k in the library workload).
    assert_eq!(std::mem::size_of::<crate::attr::AttrItem>(), 24);
    assert_eq!(std::mem::size_of::<crate::attr::Attr>(), 36);
    assert_eq!(std::mem::size_of::<AttrEffect>(), 48);
}

/// The `#[link(..)]` check of the attribute that starts `src`: whether
/// it has a `cfg` argument.
fn link_check(src: &str) -> Result<bool, CfgError> {
    let forest = Forest::build(src).unwrap();
    let config = config(&[]);
    let mut configurer = Configurer::new(&forest, src, &config);
    let (attr, _) = parse_attribute(&forest, src, 0, forest.len())
        .unwrap()
        .unwrap();
    assert!(is_link(&forest, src, &attr));
    configurer.check_link(attr)
}

#[test]
fn link_cfg_arguments() {
    // Offsets and messages of the reference (probes).
    let fails = |src: &str, offset, kind| {
        assert_eq!(link_check(src), Err(CfgError { offset, kind }), "{src:?}");
    };
    assert_eq!(link_check(r#"#[link(name = "a", cfg(unix))]"#), Ok(true));
    assert_eq!(link_check(r#"#[link(name = "a", r#cfg(any()))]"#), Ok(true));
    assert_eq!(link_check(r#"#[link(name = "a", foo)]"#), Ok(false));
    let link = r#"#[link(name = "a1", "#;
    fails(
        &format!("{link}cfg())]"),
        27,
        CfgErrorKind::ExpectedPredicate,
    );
    fails(
        &format!("{link}cfg(unix, windows))]"),
        24,
        CfgErrorKind::ExpectedArguments,
    );
    fails(
        &format!("{link}cfg(unix,))]"),
        24,
        CfgErrorKind::ExpectedArguments,
    );
    fails(
        &format!("{link}cfg(foo(bar)))]"),
        24,
        CfgErrorKind::UnknownOperator,
    );
    fails(&format!("{link}cfg(not()))]"), 24, CfgErrorKind::NotArity);
    fails(&format!("{link}cfg)]"), 20, CfgErrorKind::LinkCfgList);
    fails(
        &format!(r#"{link}cfg = "x")]"#),
        20,
        CfgErrorKind::LinkCfgList,
    );
    fails(
        &format!("{link}cfg(unix) x)]"),
        20,
        CfgErrorKind::LinkCfgList,
    );
    fails(
        &format!("{link}cfg::x(unix))]"),
        20,
        CfgErrorKind::LinkCfgList,
    );
    fails(&format!("{link}cfg = )]"), 24, CfgErrorKind::LinkArguments);
    fails(
        &format!("{link}cfg[unix])]"),
        23,
        CfgErrorKind::LinkArguments,
    );
    fails(
        &format!("{link}cfg unix)]"),
        24,
        CfgErrorKind::LinkArguments,
    );
    fails(
        &format!("{link}cfg(unix), cfg(unix))]"),
        0,
        CfgErrorKind::LinkCfgDuplicate,
    );
    fails(
        &format!(r#"{link}cfg(feature = "x" "y"))]"#),
        24,
        CfgErrorKind::ExpectedOneString,
    );
}

/// rustc 1.98.0's `--print cfg --target wasm32-wasip1`, but for
/// `debug_assertions`, which the driver sets.
#[test]
fn the_options_of_wasi() {
    let config = Config::of(Platform::Wasm32Wasi, &[]);
    let list = config.list(false);
    assert_eq!(list.iter().map(String::as_str).collect::<Vec<_>>(), WASI);
    assert_eq!(Platform::Wasm32Wasi.word(), 4);
}

const WASI: &[&str] = &[
    r#"panic="abort""#,
    r#"target_abi="""#,
    r#"target_arch="wasm32""#,
    r#"target_endian="little""#,
    r#"target_env="p1""#,
    r#"target_family="wasm""#,
    r#"target_feature="bulk-memory""#,
    r#"target_feature="crt-static""#,
    r#"target_feature="multivalue""#,
    r#"target_feature="mutable-globals""#,
    r#"target_feature="nontrapping-fptoint""#,
    r#"target_feature="reference-types""#,
    r#"target_feature="sign-ext""#,
    r#"target_has_atomic="16""#,
    r#"target_has_atomic="32""#,
    r#"target_has_atomic="64""#,
    r#"target_has_atomic="8""#,
    r#"target_has_atomic="ptr""#,
    r#"target_has_atomic_primitive_alignment="16""#,
    r#"target_has_atomic_primitive_alignment="32""#,
    r#"target_has_atomic_primitive_alignment="64""#,
    r#"target_has_atomic_primitive_alignment="8""#,
    r#"target_has_atomic_primitive_alignment="ptr""#,
    r#"target_os="wasi""#,
    r#"target_pointer_width="32""#,
    r#"target_vendor="unknown""#,
];
