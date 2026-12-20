use super::*;
use crate::compat::byte_string::ByteString;
use crate::lowir_text_reader_cpp::read_program_text;
use crate::lowir_text_writer_cpp::write_program;
use crate::optimizer_h::{OptimizerOptions, optimize_program};

fn parse(source: &str) -> Program {
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"merge.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}\n{source}",
        String::from_utf8_lossy(error.as_bytes())
    );
    program
}

fn emit(program: &Program) -> String {
    let mut text = ByteString::new();
    assert!(write_program(program, &mut text).is_ok());
    String::from_utf8(text.as_bytes().to_vec()).unwrap()
}

fn fold(source: &str, expected: u32) -> String {
    let mut program = parse(source);
    let mut stats = OptimizerStats::default();
    let removed = merge_identical_functions(&mut program, &mut stats).unwrap();
    assert_eq!(removed, expected, "{source}");
    #[cfg(not(feature = "telemetry-off"))]
    assert_eq!(stats.functions_merged, expected as u64);
    emit(&program)
}

const TWINS: &str = "
function @first(%a : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^start:
    %v = binary add i32 %a, 1
    return i32 %v
}
function @second(%b : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %w = binary add i32 %b, 1
    return i32 %w
}
function @root(%n : i32) -> i32 {
  block ^entry:
    %x = call i32 @first(%n)
    %y = call i32 @second(%x)
    return i32 %y
}
";

#[test]
fn stable_rewrite_and_budget_counts() {
    let once = fold(TWINS, 1);
    assert_eq!(once.matches("call i32 @first").count(), 2);
    assert!(!once.contains("@second"));
    assert_eq!(fold(TWINS, 1), once);
    assert_eq!(fold(&once, 0), once);
    for (level, enabled) in [(0, true), (1, false), (1, true), (2, false), (2, true)] {
        let mut program = parse(TWINS);
        let opts = OptimizerOptions {
            level,
            merge_functions: enabled,
            verify_passes: true,
            ..Default::default()
        };
        let mut stats = OptimizerStats::default();
        assert!(optimize_program(&mut program, &opts, Some(&mut stats)).is_ok());
        let merged = enabled && level > 0;
        assert_eq!(!emit(&program).contains("@second"), merged);
        assert_eq!(stats.instructions_in, 7);
        #[cfg(not(feature = "telemetry-off"))]
        assert_eq!(stats.instructions_merged, if merged { 2 } else { 0 });
    }
}

#[test]
fn recursion_and_transitive_splits() {
    let mut recursive = String::new();
    let mut chain = String::new();
    for i in 1..=2 {
        recursive.push_str(&format!("
function @f{i}() -> i32 [binding=internal] {{ block ^e: %n = call i32 @g{i}() return i32 %n }}
function @g{i}() -> i32 [binding=internal] {{ block ^e: %n = call i32 @f{i}() %m = binary add i32 %n, 1 return i32 %m }}
"));
        chain.push_str(&format!(
            "
function @a{i}() -> i32 [binding=internal] {{ block ^e: %n = call i32 @b{i}() return i32 %n }}
function @b{i}() -> i32 [binding=internal] {{ block ^e: %n = call i32 @c{i}() return i32 %n }}
function @c{i}() -> i32 [binding=internal] {{ block ^e: return i32 {i} }}
"
        ));
    }
    let text = fold(&recursive, 2);
    assert!(text.contains("@f1") && text.contains("@g1"));
    fold(&chain, 0);
    fold(&chain.replace("binding=internal", "binding=strong"), 0);
    let strong = chain.replace("return i32 2", "return i32 1").replace(
        "i32 [binding=internal] { block ^e: return",
        "i32 [binding=strong] { block ^e: return",
    );
    fold(&strong, 2);
    fold(
        &strong.replace("binding=strong", "binding=weak, replaceable=yes"),
        0,
    );
}

#[test]
fn observations_choose_the_survivor() {
    let second = format!("{TWINS}\nglobal @p : ptr = addr @second\n");
    let emitted = fold(&second, 1);
    assert_eq!(emitted.matches("call i32 @second").count(), 2);
    assert!(!emitted.contains("@first"));
    let both = format!("{second}global @q : ptr = addr @first\n");
    fold(&both, 0);
    fold(&TWINS.replace("internal", "weak"), 1);
    fold(&TWINS.replace("internal", "weak, replaceable=yes"), 0);
    fold(&TWINS.replace("internal", "strong"), 0);
    fold(&TWINS.replacen("internal", "weak", 1), 0);
}

#[test]
fn metadata_and_literal_bits_participate() {
    for source in [
        TWINS.replace("%b, 1", "%b, 2"),
        TWINS.replacen("no_inline=yes", "no_inline=yes, section=other", 1),
        TWINS.replacen("no_inline=yes", "no_inline=yes, cold=yes", 1),
        TWINS
            .split("function @root")
            .next()
            .unwrap()
            .replacen("i32", "i64", 4),
        "function @a(%x : ptr [alias=noalias]) -> void [binding=internal] { block ^e: return void }
         function @b(%x : ptr) -> void [binding=internal] { block ^e: return void }"
            .into(),
        "declare function @p() -> void
         declare function @q() -> void
         function @a() -> void [binding=internal] { block ^e: call void @p() return void }
         function @b() -> void [binding=internal] { block ^e: call void @q() return void }"
            .into(),
    ] {
        fold(&source, 0);
    }
}

#[test]
fn special_entries_are_retained() {
    let alias = fold(&format!("{TWINS}\nalias object alias_name = @second\n"), 1);
    assert!(alias.contains("@second") && !alias.contains("@first"));
    fold(&format!("{TWINS}\nequivalent_entry @first = @second\n"), 0);
    fold(
        &TWINS.replacen("no_inline=yes", "no_inline=yes, object=_ZTh4test", 1),
        0,
    );
    fold(
        &TWINS.replace("block ^start:", "code_label @label = ^start block ^start:"),
        0,
    );
}

#[test]
fn non_call_operands_keep_symbol_identity() {
    let source = "
function @a() -> void [binding=internal] { block ^e: return void }
function @b() -> void [binding=internal] { block ^e: return void }
declare function @consume(%p : ptr) -> void
function @left() -> void [binding=internal] { block ^e: call void @consume(@a) return void }
function @right() -> void [binding=internal] { block ^e: call void @consume(@b) return void }
";
    fold(source, 0);
    let mut program = parse(TWINS);
    let mut graph = CallGraph::default();
    build_call_graph(&program, &mut graph, false).unwrap();
    program.jump_thunks.push(crate::lowir_program_h::JumpThunk {
        symbol: graph.functions[0],
        target: graph.functions[1],
        this_index: 0,
        adjustment: 1,
        vcall_offset: 0,
    });
    assert_eq!(
        merge_identical_functions(&mut program, &mut OptimizerStats::default()).unwrap(),
        0
    );
}

#[test]
fn literal_indices_are_local_to_each_function() {
    let mut program = parse(TWINS);
    let body = program.functions[1].body.get_mut().unwrap();
    let first = body.instructions[0].ops[1];
    let value = body.literals[first.index as usize];
    body.literals.push(value);
    body.instructions[0].ops[1].index = body.literals.len() as u32 - 1;
    body.literals[first.index as usize].high = 1;
    assert_eq!(
        merge_identical_functions(&mut program, &mut OptimizerStats::default()).unwrap(),
        1
    );
}

#[test]
#[cfg(not(feature = "telemetry-off"))]
fn retained_duplicates_are_counted_once() {
    let globals = "global @p : ptr = addr @first\nglobal @q : ptr = addr @second\n";
    let mut program = parse(&format!("{TWINS}{globals}"));
    let mut stats = OptimizerStats::default();
    merge_identical_functions(&mut program, &mut stats).unwrap();
    assert_eq!(
        (stats.duplicates_observed, stats.duplicates_retained_binding),
        (1, 0)
    );
    let mut strong = parse(&TWINS.replace("internal", "strong"));
    merge_identical_functions(&mut strong, &mut stats).unwrap();
    assert_eq!(
        (stats.duplicates_observed, stats.duplicates_retained_binding),
        (1, 1)
    );
}

#[test]
fn explicit_flags_override_level_defaults() {
    for level in 0..=3 {
        for choice in [None, Some(false), Some(true)] {
            let mut options = OptimizerOptions {
                level,
                ..Default::default()
            };
            options.configure_function_merging(choice);
            assert_eq!(options.merge_functions, choice.unwrap_or(level >= 2));
        }
    }
}

const LATE_TWINS: &str = "
global @seed : obj<8x8> [binding=internal] = {
  i64 7
}
global @first : obj<8x8> [binding=internal] = {
  ptr addr @seen_one
}
global @second : obj<8x8> [binding=internal] = {
  ptr addr @seen_two
}
function @one(%x : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = binary add i64 %x, 5
    %b = binary add i64 %a, 0
    return i64 %b
}
function @two(%x : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = binary add i64 %x, 5
    return i64 %a
}
function @other(%x : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = binary add i64 %x, 6
    return i64 %a
}
function @seen_one(%x : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = binary sub i64 %x, 3
    %b = binary or i64 %a, 0
    return i64 %b
}
function @seen_two(%x : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = binary sub i64 %x, 3
    return i64 %a
}
function @root() -> i64 {
  block ^entry:
    %x = load volatile i64 @seed
    %r0 = call i64 @one(%x)
    %r1 = call i64 @two(%x)
    %r2 = call i64 @other(%x)
    %f0 = load volatile ptr @first
    %f1 = load volatile ptr @second
    %r3 = call i64 %f0(%x) as (%x : i64) -> i64
    %r4 = call i64 %f1(%x) as (%x : i64) -> i64
    %s0 = binary add i64 %r0, %r1
    %s1 = binary add i64 %r2, %r3
    %s2 = binary add i64 %s0, %s1
    %s3 = binary add i64 %s2, %r4
    return i64 %s3
}
";

#[test]
fn copies_that_optimization_makes_identical_fold_afterwards() {
    // @one and @two differ as written (an added zero) and are the same
    // code once simplified: only the fold after optimization sees that.
    // @other adds another literal and stays. @seen_one and @seen_two are
    // the same code too, but each has its address stored: both stay.
    assert!(fold(LATE_TWINS, 0).contains("function @two("));
    let optimized = |merge: bool| {
        let mut program = parse(LATE_TWINS);
        let options = OptimizerOptions {
            level: 3,
            merge_functions: merge,
            verify_passes: true,
            ..Default::default()
        };
        optimize_program(&mut program, &options, None).unwrap();
        emit(&program)
    };
    let kept = optimized(false);
    assert!(kept.contains("function @one("), "{kept}");
    assert!(kept.contains("function @two("), "{kept}");
    let folded = optimized(true);
    assert!(folded.contains("function @one("), "{folded}");
    assert!(!folded.contains("@two"), "{folded}");
    assert_eq!(folded.matches("call i64 @one(").count(), 2, "{folded}");
    for name in ["other", "seen_one", "seen_two"] {
        assert!(folded.contains(&format!("function @{name}(")), "{folded}");
    }
}
