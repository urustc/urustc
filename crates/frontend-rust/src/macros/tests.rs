//! Macro matching (PA7) on rules the course fixtures leave uncovered:
//! fragment memo sharing across rules, split compound tokens, desugared
//! documentation comments, transcription errors and identifier
//! normalization. Each expectation was checked against rustc 1.98 with a
//! `const` assertion per rule (see notes/pa7.md and
//! `student.tests/tools/macrofuzz.py`).

use super::emit_expanded;
use crate::cfg::Config;
use crate::records::EmitError;

/// The `--emit-expanded` records for `text`, or `OFFSET: MESSAGE`.
fn run(text: &str) -> Result<String, String> {
    let mut out = Vec::new();
    match emit_expanded(text.to_owned(), &Config::course(&[]), &mut out) {
        Ok(()) => Ok(String::from_utf8(out).expect("UTF-8 records")),
        Err(EmitError::Source {
            offset, message, ..
        }) => Err(format!("{offset}: {message}")),
        Err(_) => panic!("unexpected output failure"),
    }
}

/// The records between the definitions and the summary.
fn body(text: &str) -> Vec<String> {
    let records = run(text).unwrap_or_else(|error| panic!("{text}: {error}"));
    records
        .lines()
        .filter(|line| !line.starts_with("macro-matching") && !line.starts_with("definition"))
        .map(str::to_owned)
        .collect()
}

fn error(text: &str) -> String {
    match run(text) {
        Ok(records) => panic!("{text} succeeded:\n{records}"),
        Err(error) => error,
    }
}

#[test]
fn failed_rule_shares_its_fragment_parse() {
    // Both rules parse `$e:expr` at the same position; the second rule
    // reuses the first rule's parse.
    let lines = body("macro_rules! m {($e:expr ; a)=>{}; ($e:expr ; b)=>{}} m!(1+2 ; b);");
    assert_eq!(
        lines,
        [
            "invocation 0 54 65 definition 0 rule 1",
            "capture 0 expr 0:0 3:0 \"1+2\" nodes 3",
            "end-invocation parser-calls 1",
            "end-macro-matching definitions 1 invocations 1",
        ]
    );
}

#[test]
fn type_fragment_splits_a_shift() {
    // `Vec<u8>>` ends the type inside `>>`; the matcher's `>` takes the
    // rest of the token.
    let lines = body("macro_rules! m {($t:ty >)=>{$t}} m!(Vec<u8>>);");
    assert_eq!(lines[1], "capture 0 ty 0:0 3:1 \"Vec<u8>\" nodes 4");
    assert_eq!(lines[2], "opaque 0");
}

#[test]
fn doc_comment_input_is_attribute_tokens() {
    let lines = body("macro_rules! m {($($t:tt)*)=>{$($t)*}} m!(/// hi\n x);");
    assert_eq!(
        &lines[1..4],
        [
            "capture 0 tt 0:0 1:0 \"#\" nodes 0",
            "capture 1 tt 1:0 6:0 \"[ doc = r\\\" hi\\\" ]\" nodes 0",
            "capture 2 tt 6:0 7:0 \"x\" nodes 0",
        ]
    );
    assert_eq!(lines[8], "token invocation raw-string \"r\\\" hi\\\"\"");
}

#[test]
fn doc_comment_raw_string_hashes() {
    // One more `#` than the longest quote-hash run in the body.
    let lines = body("macro_rules! m {($($t:tt)*)=>{}} m!(/** a\"## b */);");
    assert!(lines[2].contains("r###\\\" a\\\"## b \\\"###"), "{lines:?}");
}

#[test]
fn repetition_transcribes_in_lockstep() {
    let lines =
        body("macro_rules! m {($($x:expr),* ; $($y:expr),*)=>{$($x + $y)*}} m!(1, 2 ; 3, 4);");
    assert_eq!(
        &lines[5..11],
        [
            "opaque 0",
            "token definition punctuation \"+\"",
            "opaque 2",
            "opaque 1",
            "token definition punctuation \"+\"",
            "opaque 3",
        ]
    );
    assert_eq!(lines[11], "end-invocation parser-calls 4");
}

#[test]
fn empty_optional_and_crate_marker() {
    let lines = body("macro_rules! m {($($a:ident)?)=>{$($a)? $crate}} m!();");
    assert_eq!(
        &lines[1..3],
        ["crate definition 0", "end-invocation parser-calls 0"]
    );
}

#[test]
fn transcription_errors() {
    assert_eq!(
        error("macro_rules! m {($($a:ident)*)=>{$(x)*}} m!(a b);"),
        "41: template repetition has no repeating metavariable"
    );
    assert_eq!(
        error("macro_rules! m {($($a:ident)* ; $($b:ident)*) => {$($a $b)*}} m!(a b ; c);"),
        "62: metavariables repeat different numbers of times"
    );
    assert_eq!(
        error("macro_rules! m {($($a:ident)*)=>{$a}} m!(a);"),
        "38: metavariable is still repeating at this depth"
    );
}

#[test]
fn matching_errors() {
    assert_eq!(
        error("macro_rules! m {($($a:ident)* $b:ident)=>{}} m!(x y);"),
        "48: local ambiguity in macro matcher"
    );
    assert_eq!(
        error("macro_rules! m {($a:ident)=>{}} m!(1);"),
        "35: no macro rule matches this invocation"
    );
    // Without input tokens there is no token to report.
    assert_eq!(
        error("macro_rules! m {($($a:ident),+)=>{}} m!();"),
        "0: no macro rule matches this invocation"
    );
    assert_eq!(
        error("m!(a); macro_rules! m {(a)=>{}}"),
        "0: macro is not in textual scope"
    );
}

#[test]
fn definition_errors() {
    assert_eq!(
        error("macro_rules! m {($e:expr $t:tt)=>{}}"),
        "17: token is forbidden after this macro fragment"
    );
    assert_eq!(
        error("macro_rules! m {($()*)=>{}}"),
        "17: empty macro repetition"
    );
}

#[test]
fn identifiers_compare_normalized() {
    // A decomposed `é` matches the composed literal token.
    let lines = body("macro_rules! m {(caf\u{e9})=>{}} m!(cafe\u{301});");
    assert_eq!(lines[0], "invocation 0 29 39 definition 0 rule 0");
}

#[test]
fn visibility_fragment_then_ident() {
    let lines = body("macro_rules! m {($v:vis $i:ident)=>{}} m!(pub(crate) x);");
    assert_eq!(
        &lines[1..4],
        [
            "capture 0 vis 0:0 4:0 \"pub(crate)\" nodes 1",
            "capture 1 ident 4:0 5:0 \"x\" nodes 0",
            "end-invocation parser-calls 1",
        ]
    );
}

#[test]
fn stmt_fragment_rejects_let_comma() {
    // rustc's `maybe_recover_unexpected_comma` rejects `let a, b` even
    // without a following `;`: the parse error ends matching.
    assert_eq!(
        error("macro_rules! m {($s:stmt)=>{}; ($($t:tt)*)=>{}} m!(let a, b);"),
        "56: expected punctuation"
    );
}

#[test]
fn fragment_paths_stop_before_import_couplers() {
    // rustc parses fragments without recovery: `a::{` and `a::*` end the
    // path at `a`, so the matcher sees `::` and tries the next rule.
    let text = "macro_rules! m {($e:expr =>)=>{}; ($($t:tt)*)=>{}} m!(a::{}); m!(a::*);";
    let lines = body(text);
    let invocations: Vec<_> = lines
        .iter()
        .filter(|line| line.starts_with("invocation"))
        .collect();
    assert_eq!(invocations.len(), 2);
    assert!(
        invocations.iter().all(|line| line.ends_with("rule 1")),
        "{lines:?}"
    );
    // The failed rule's `expr` capture keeps the first ID.
    assert_eq!(lines[1], "capture 0 expr 0:0 1:0 \"a\" nodes 1");
    let lines = body("macro_rules! m {($v:meta :: {})=>{}; ($($t:tt)*)=>{}} m!(a::{});");
    assert!(lines[0].ends_with("rule 0"), "{lines:?}");
    // Inside the fragment, the call's argument list rejects the `::`.
    assert_eq!(
        error("macro_rules! m {($e:expr)=>{}} m!(f(a::{}));"),
        "37: expected punctuation"
    );
}

#[test]
fn fragment_rest_patterns_parse_anywhere() {
    // Only AST lowering rejects a `..` outside a collection, and a
    // discarded fragment never reaches it.
    for text in [
        "macro_rules! m {($p:pat in $($t:tt)*)=>{}} m!(.. in a + 1);",
        "macro_rules! m {($p:pat => $($t:tt)*)=>{}} m!(.. | a => 1);",
        "macro_rules! m {($p:pat)=>{}} m!(&..);",
        "macro_rules! m {($e:expr)=>{}} m!(|..| 1);",
    ] {
        assert!(body(text)[0].ends_with("rule 0"), "{text}");
    }
}

#[test]
fn retained_records_stay_compact() {
    use super::{Capture, Invocation, Loc, Piece, TPiece};
    use std::mem::size_of;
    // A capture's boundary tokens follow from its positions while its
    // invocation is matched, so the retained record does not store them.
    // PA8 adds the syntax base and the forwarding flag, so a forwarded
    // opaque fragment shares its original syntax instead of reparsing.
    assert_eq!(size_of::<Capture>(), 48);
    assert_eq!(size_of::<Piece>(), 12);
    assert_eq!(size_of::<Invocation>(), 36);
    assert_eq!(size_of::<Loc>(), 20);
    assert_eq!(size_of::<TPiece>(), 28);
}

#[test]
fn split_token_rest_survives_memo_and_transcription() {
    // Follow sets are not checked across an iteration boundary, so the
    // second iteration's `tt` starts at the `>` left inside `>>` by the
    // first `ty`. The second rule reuses every capture of the first, and
    // the remainder transcribes as the one-byte token (rustc: `x >`).
    let lines = body(
        "macro_rules! m {($( $a:tt $t:ty )* ;)=>{}; ($( $a:tt $t:ty )*)=>{$($a)*}} \
         m!(x Vec<u8>> u16);",
    );
    assert_eq!(lines[0], "invocation 0 74 92 definition 0 rule 1");
    assert_eq!(
        &lines[1..8],
        [
            "capture 0 tt 0:0 1:0 \"x\" nodes 0",
            "capture 1 ty 1:0 4:1 \"Vec<u8>\" nodes 4",
            "capture 2 tt 4:1 5:0 \">\" nodes 0",
            "capture 3 ty 5:0 6:0 \"u16\" nodes 1",
            "token invocation identifier \"x\"",
            "token invocation punctuation \">\"",
            "end-invocation parser-calls 2",
        ]
    );
}

#[test]
fn fragment_parses_count_against_the_matcher_budget() {
    // Rule k skips k `1 +` pairs and parses the rest of the long sum as
    // one `expr`, then fails at the missing `;`. Each rule's parse starts
    // at a different position, so the memo cannot share them: 300 rules
    // would parse about 6M tokens, beyond 1,000,000 + 128 per input token,
    // while the frontier itself visits only about 100,000 states.
    let mut text = String::from("macro_rules! m {");
    for k in 0..300 {
        text.push('(');
        text.push_str(&"1 + ".repeat(k));
        text.push_str("$e:expr ;)=>{};");
    }
    text.push_str("}\nm!(");
    text.push_str(&"1 + ".repeat(9_999));
    text.push_str("1);");
    let at = text.rfind("m!(").expect("the invocation");
    assert_eq!(
        error(&text),
        format!("{at}: macro matching exceeds its work budget")
    );
    // With fewer rules the same input reports the ordinary failure.
    let few = text.replacen("macro_rules! m {", "macro_rules! m {(x)=>{};", 1);
    let few: String = {
        let start = few.find("(1 + ").expect("rule 1");
        let end = few.find("}\nm!(").expect("the definition end");
        format!("{}{}", &few[..start], &few[end..])
    };
    assert!(error(&few).ends_with("no macro rule matches this invocation"));
}

/// `--emit-expanded` of `text` as an `edition` crate: the records, or
/// `OFFSET: MESSAGE`.
fn run_in(text: &str, edition: crate::edition::Edition) -> Result<String, String> {
    let mut config = Config::course(&[]);
    config.edition = edition;
    let mut out = Vec::new();
    match emit_expanded(text.to_owned(), &config, &mut out) {
        Ok(()) => Ok(String::from_utf8(out).expect("UTF-8 records")),
        Err(EmitError::Source {
            offset, message, ..
        }) => Err(format!("{offset}: {message}")),
        Err(_) => panic!("unexpected output failure"),
    }
}

#[test]
fn pat_and_expr_fragments_follow_the_edition() {
    use crate::edition::Edition::{E2018, E2021, E2024};
    // Before 2021 `pat` is a `pat_param`: no top-level `|`, which may
    // follow it, and its records still name it `pat` (rustc 1.98).
    let single = "macro_rules! m {($a:pat)=>{}} m!(0 | 1);";
    assert!(
        run_in(single, E2018)
            .unwrap_err()
            .ends_with("no macro rule matches this invocation")
    );
    assert!(run_in(single, E2021).is_ok());
    let pair = "macro_rules! m {($a:pat | $b:pat)=>{}} m!(0 | 1);";
    let records = run_in(pair, E2018).expect("a pre-2021 pair");
    assert!(
        records.contains("capture 0 pat ") && records.contains("capture 1 pat "),
        "{records}"
    );
    assert_eq!(
        run_in(pair, E2021).unwrap_err(),
        "17: token is forbidden after this macro fragment"
    );
    // Before 2024 `expr` is an `expr_2021`: no `const` block or `_`.
    let block = "macro_rules! m {($e:expr)=>{}; (const $b:block)=>{}} m!(const { 1 });";
    assert!(
        run_in(block, E2021)
            .unwrap()
            .contains("definition 0 rule 1")
    );
    assert!(
        run_in(block, E2024)
            .unwrap()
            .contains("definition 0 rule 0")
    );
}
