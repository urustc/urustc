use crate::configuration::Config;
use crate::expand::expand_crate;
use crate::expand::tests::Memory;
use crate::names::RootSource;

/// Lowers `source` through expansion, attribute checking and body
/// construction and returns the LowIR text, or `OFFSET: MESSAGE` of the
/// first error.
fn lower(source: &str) -> Result<String, String> {
    lower_unit(source, None)
}

/// [`lower`] as a program, or as the library `(name, disambiguator)`.
fn lower_unit(source: &str, library: Option<(&str, &str)>) -> Result<String, String> {
    let program = lowered(source, library, false)?;
    let mut out = Vec::new();
    crate::lowered::text::write_program(&program, &mut out).expect("in-memory output");
    Ok(String::from_utf8(out).expect("LowIR is UTF-8"))
}

fn lowered(
    source: &str,
    library: Option<(&str, &str)>,
    native: bool,
) -> Result<crate::lowered::Program, String> {
    let root = RootSource {
        text: source.into(),
        path: "<stdin>".into(),
        identity: None,
    };
    let config = Config::course(&[]);
    let expanded = expand_crate(
        root,
        "<anon>".into(),
        &mut Memory::default(),
        &config,
        None,
        Default::default(),
        &[],
    )
    .map_err(|e| format!("{}: {}", e.offset, e.message))?;
    // Typing holds the crate for its importing contexts.
    let expanded: &'static _ = Box::leak(Box::new(expanded));
    let k = &expanded.krate;
    let mut linter = crate::lints::Linter::new(expanded);
    crate::lints::attrs::check_items(&mut linter)
        .map_err(|e| format!("{}: {}", e.offset, e.message))?;
    let mut entry = None;
    let (mut typed, _) = crate::types::check_crate(
        expanded,
        false,
        true,
        (false, false, false, false),
        |types, def_ty, _, target_features, _| {
            if library.is_none() {
                entry = Some(super::entry(
                    k,
                    "main",
                    types,
                    def_ty,
                    None,
                    target_features,
                )?);
            }
            Ok(())
        },
        &mut |_, _| Ok(()),
        None,
    )
    .map_err(|e| format!("{}: {}", e.offset, e.message))?;
    let (mut bodies, _) = crate::bodies::build_crate_with(
        expanded,
        &typed,
        None,
        (None, &Default::default()),
        (
            false,
            crate::bodies::Outline::None,
            crate::bodies::Edges::None,
        ),
    );
    let located = |e: super::LowerError| format!("{}: {}", e.offset, e.message);
    crate::ownership::check_bodies(k, &typed, &bodies, None, &Default::default())
        .map_err(located)?;
    let unit = super::Unit {
        main: entry,
        library,
        object: None,
        linkage: &linter.linkage,
        source_core: false,
        provided: Default::default(),
        sites: None,
        unwind: false,
        platform: Default::default(),
        overflow_checks: true,
        object_view: false,
        native,
    };
    let promoted = crate::names::FxMap::default();
    // The CLI's instance selection and drop plans.
    let mut plan = crate::drops::Plan::default();
    let roots = super::roots(k, &unit);
    let mut mono = crate::monomorphization::instantiate(
        k,
        &mut typed,
        &mut bodies,
        &mut plan,
        None,
        crate::monomorphization::Session {
            erased: false,
            unwind: unit.unwind,
            checks: unit.overflow_checks,
            copies: false,
            share: crate::monomorphization::Share::No,
        },
        crate::monomorphization::Roots {
            demanded: &roots,
            provided: &[],
            start: None,
        },
    )
    .map_err(located)?;
    crate::drops::plan_bodies(k, &typed, &bodies, &mut plan, None).map_err(located)?;
    let frames = crate::frames::build(k, &mut typed, &bodies, &mut plan, &mut mono);
    let instances = (&mono, &frames.map_err(located)?);
    super::lower_crate(k, &typed, &bodies, &unit, &promoted, &plan, instances).map_err(located)
}

#[test]
fn native_body_storage_is_reused_before_binding() {
    use std::fmt::Write;
    let mut source = String::from("fn main(){ f0(); }");
    for i in 0..128 {
        writeln!(source, "fn f{i}(){{ f{}(); }}", i + 1).unwrap();
    }
    source.push_str("fn f128(){}");
    let mut p = lowered(&source, None, true).unwrap();
    assert!(p.functions.len() >= 129);
    assert!(p.insts.is_empty() && p.blocks.is_empty() && p.calls.is_empty());
    assert!(p.insts.capacity() < p.functions.len());
    assert!(p.blocks.capacity() < p.functions.len());
    assert!(p.calls.capacity() < p.functions.len());

    // A missing definition still removes its transitive callers after
    // the last procedure reused the call sites and instructions.
    let mut listing = lowered(&source, None, false).unwrap();
    let last = listing
        .functions
        .iter()
        .rev()
        .find(|f| !f.entry && !f.declare)
        .unwrap();
    let missing = [last.sym];
    assert!(listing.remove_users(&missing, &[]));
    assert!(listing.dead_functions.len() >= 129);
    assert!(p.remove_users(&missing, &[]));
    assert_eq!(p.dead_functions, listing.dead_functions);
    crate::lowered::convert::state(p).unwrap();
}

#[test]
fn a_native_body_cannot_jump_to_an_unplaced_block() {
    let mut p = lowered("fn main() {}", None, false).unwrap();
    p.blocks[0].term = crate::lowered::Term::Jump(17);
    p.native = Some(Box::default());
    p.finish_bodies();
    assert_eq!(
        crate::lowered::convert::state(p).err().as_deref(),
        Some("a block of the body has no place")
    );
}

#[test]
fn first_violation_follows_rustc_order() {
    // rustc's borrowck visits the `else` arm first and reports one
    // uninitialized use per local, so the `else` read (offset 58) is the
    // error, not the earlier `then` read.
    let source = "fn f(b:bool){let x:i32;if b{let _a:i32=x;}else{let _c:i32=x;}} fn main(){}";
    assert_eq!(source.find("x;}}"), Some(58));
    assert_eq!(
        lower(source),
        Err("58: local may be uninitialized at this read".into())
    );
    // Distinct locals are separate candidates: the earliest wins.
    let source =
        "fn f(b:bool){let x:i32;let y:i32;if b{let _a:i32=x;}else{let _c:i32=y;}} fn main(){}";
    assert_eq!(
        lower(source),
        Err("49: local may be uninitialized at this read".into())
    );
}

#[test]
fn undemanded_bodies_are_checked_but_not_lowered() {
    assert_eq!(
        lower("fn unused(){let x=1;x=2;} fn main(){}"),
        Err("20: cannot assign twice to an immutable local".into())
    );
    // A construct outside the profile only fails where it is lowered.
    let text = lower("fn unused(x:&i32)->i32{*x} fn main(){}").expect("undemanded");
    assert_eq!(text.matches("function @rg.").count(), 1, "{text}");
    // A slice reference is a 16-byte pointer/length object passed by
    // address; the unsizing reborrow stores the array's length.
    let text = lower("fn t(_:&[i32]){} fn main(){let x=&[1i32];t(x);}").expect("lowers");
    assert!(text.contains("  slot $s2 : obj<16x8>\n"), "{text}");
    assert!(text.contains("    store i64 1, %t3\n"), "{text}");
    assert!(text.contains("    copyobj 16x8 %p0, %t0\n"), "{text}");
}

#[test]
fn remainder_helpers_are_shared_per_width() {
    let text = lower(
        "fn a(x:f32)->f32{x%2.0} fn b(x:f32)->f32{x%3.0} fn c(x:f64)->f64{x%2.0}\n\
         fn main(){let _=a(1.0);let _=b(1.0);let _=c(1.0);}",
    )
    .expect("lowers");
    assert_eq!(text.matches("function @rg.rem.f32(").count(), 1);
    assert_eq!(text.matches("function @rg.rem.f64(").count(), 1);
    assert_eq!(text.matches("call f32 @rg.rem.f32(").count(), 2);
}

#[test]
fn initialization_state_limit_is_diagnosed() {
    // Each branch adds blocks and each deferred local a bit: 10000 locals
    // over about 30000 blocks exceed 4000000 state cells.
    let n = 10000;
    let decls: String = (0..n).map(|i| format!("let v{i}:u32;")).collect();
    let assign: String = (0..n)
        .map(|i| format!("if b{{v{i}={i};}}else{{v{i}=0;}}"))
        .collect();
    let source = format!("fn f(b:bool)->u32{{{decls}{assign}0}} fn main(){{}}");
    let error = lower(&source).expect_err("too many cells");
    assert!(
        error.ends_with("initialization analysis exceeds its state limit"),
        "{error}"
    );
}

#[test]
fn entry_resolves_the_root_value_binding() {
    let text = lower("mod a { pub fn main() -> ! { loop {} } } use a::main;").expect("imported");
    assert!(text.ends_with("    unreachable\n}\n"), "{text}");
    let bad = "main must be safe, parameterless and return () or !";
    // Entry errors are the unit's, at its start, wherever `main` is
    // declared (reference); a lifetime parameter is rustc's E0131.
    assert_eq!(lower("fn f(){}\nfn main<'a>(){}"), Err(format!("0: {bad}")));
    assert_eq!(lower("fn main(_: ()) {}"), Err(format!("0: {bad}")));
    let none = "0: an executable requires a root main function";
    let value = "0: main must name a function";
    assert_eq!(lower("static main: i32 = 0;"), Err(value.into()));
    assert_eq!(lower("mod a { pub fn main() {} }"), Err(none.into()));
    let foreign = "0: main cannot be declared in a foreign block";
    assert_eq!(
        lower("unsafe extern \"C\" { fn main(); }"),
        Err(foreign.into())
    );
}

#[test]
fn entry_rejects_where_clauses() {
    // rustc's E0646 follows the signature and generics checks and
    // precedes borrowck; any predicate counts, an empty `where` does not.
    let clause = "0: main cannot have a where clause";
    assert!(lower("fn main() where {}").is_ok());
    for source in [
        "fn main() where i32: Copy {}",
        "fn main() where i32: {}",
        "fn main() where 'static: 'static {}",
        "mod m { pub fn run() where i32: Copy {} } use m::run as main;",
        "fn main() where i32: Copy { let x: i32; let _y = x; }",
    ] {
        assert_eq!(lower(source), Err(clause.into()), "{source}");
    }
    let bad = "0: main must be safe, parameterless and return () or !";
    assert_eq!(
        lower("fn main() -> i32 where i32: Copy { 0 }"),
        Err(bad.into())
    );
    assert_eq!(lower("fn main<'a>() where i32: Copy {}"), Err(bad.into()));
}

#[test]
fn entry_rejects_target_features() {
    // rustc's `TargetFeatureOnMain` precedes the generics and signature
    // checks; a configured-out attribute enables nothing.
    let bad = "0: main must be safe, parameterless and return () or !";
    for source in [
        "#[target_feature(enable = \"avx2\")] fn main() {}",
        "#[target_feature(enable = \"avx2\")] fn main<T>() {}",
        "#[cfg_attr(all(), target_feature(enable = \"avx2\"))] fn main() {}",
        "mod m { #[target_feature(enable = \"avx2\")] pub fn run() {} } use m::run as main;",
        "#[target_feature(enable = \"avx2\")] fn main() { let x: i32; let _y = x; }",
    ] {
        assert_eq!(lower(source), Err(bad.into()), "{source}");
    }
    assert!(lower("#[cfg_attr(any(), target_feature(enable = \"avx2\"))] fn main() {}").is_ok());
    let called = "#[target_feature(enable = \"avx2\")] fn f() {} fn main() { unsafe { f(); } }";
    assert!(lower(called).is_ok());
}

#[test]
fn entry_precedes_body_type_and_initialization_errors() {
    // rustc checks the entry after the item signatures and before typeck
    // and borrowck, whatever the spans.
    let bad = "main must be safe, parameterless and return () or !";
    let none = "0: an executable requires a root main function";
    assert_eq!(lower("fn f()->i32{true}"), Err(none.into()));
    assert_eq!(
        lower("fn main(x:i32){} fn f()->i32{true}"),
        Err(format!("0: {bad}"))
    );
    assert_eq!(
        lower("fn f(){let x=1;x=2;} fn main(a:i32){}"),
        Err(format!("0: {bad}"))
    );
    assert_eq!(lower("fn f(){let x:i32;let _y=x;}"), Err(none.into()));
    // A signature's own resolution error still comes first.
    assert_eq!(
        lower("fn main(x:i32){} fn f(x:Foo){}"),
        Err("24: unresolved type name".into())
    );
}

#[test]
fn wide_product_coverage_searches_without_recursion() {
    // The value search decides each of the 20000 fields on its path; one
    // call frame per place overflowed (a test thread's stack holds far
    // fewer than the 45000 the main thread did).
    let n = 20000;
    let ty = vec!["bool"; n].join(",");
    let all = vec!["true"; n].join(",");
    let last = format!("{}false", "_,".repeat(n - 1));
    let source = format!(
        "fn f(x:({ty},))->u8{{match x{{({all},)=>1,_=>0}}}}\
         fn g(x:({ty},))->u8{{match x{{({all},)=>1,({last},)=>2}}}} fn main(){{}}"
    );
    let error = lower(&source).expect_err("g is not exhaustive");
    assert!(
        error.ends_with(&format!(
            "non-exhaustive match; missing {{ $.0 = false, $.{} = true }}",
            n - 1
        )),
        "{error}"
    );
}

#[test]
fn guard_regions_follow_the_guard_not_the_match() {
    // A guard that continues its loop completes only through its own
    // blocks; a write there to a tested place is still rejected.
    let arms: String = (0..200)
        .map(|i| format!("{i} if {{ if c {{ continue; }} true }} => {i},"))
        .collect();
    let ok = format!(
        "fn f(x:u32,c:bool)->u32{{let mut s=0;loop{{s+=match x{{{arms} _=>break}};}}s}} \
         fn main(){{}}"
    );
    assert!(lower(&ok).is_ok());
    let bad = "fn f(mut x:u32,c:bool)->u32{let mut s=0;loop{s+=match x{\
               0 if { if c { continue; } x = 1; true } => 0, 1 if c => 1, _=>break};}s} \
               fn main(){}";
    assert_eq!(
        lower(bad),
        // rustc E0510 at the same byte.
        Err("82: cannot modify a place protected by a live match guard".into())
    );
}

#[test]
fn libraries_spell_crate_symbols() {
    // Public functions through public modules are roots named by their
    // paths; private ones are internal and lowered only when demanded.
    let source = "fn helper(n:u8)->u8{n}pub fn value(n:u8)->u8{helper(n)}\
                  pub mod nested{pub fn twice(){}}mod hidden{pub fn no(){}}";
    let text = lower_unit(source, Some(("ab", "x1"))).expect("lowers");
    let functions: Vec<&str> = text.lines().filter(|l| l.starts_with("function")).collect();
    assert_eq!(
        functions,
        [
            "function @rgc$2_6162$2_7831$f$5_76616c7565$(%p0 : u8) -> u8 {",
            "function @rgc$2_6162$2_7831$f$6_6e6573746564$5_7477696365$() -> void {",
            "function @rgc$2_6162$2_7831$internal$rg.13(%p0 : u8) -> u8 {",
        ]
    );
    assert!(!text.contains("@main"));
}

#[test]
fn exported_and_foreign_functions_keep_their_names() {
    let source = "unsafe extern \"C\" {fn host(v:u8);}\
                  #[unsafe(no_mangle)]pub extern \"C\" fn run(){unsafe{host(1);}}fn main(){run();}";
    let text = lower(source).expect("lowers");
    assert!(text.contains("call void @run()"), "{text}");
    assert!(text.contains("call void @host(1)"), "{text}");
    assert!(
        text.contains("declare function @host(%p0 : u8) -> void"),
        "{text}"
    );
    // Two procedures with one linker name are outside the profile.
    let source = "unsafe extern \"C\" {fn run();}\
                  #[unsafe(no_mangle)]pub extern \"C\" fn run(){}fn main(){}";
    assert!(lower(source).is_err());
}
