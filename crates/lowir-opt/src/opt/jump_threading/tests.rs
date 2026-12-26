use super::{optimize, parse_program};
use crate::jump_threading_cpp::thread_jumps;
use crate::optimizer_h::OptimizerStats;
use crate::passes_h::with_function_context;

#[test]
fn skip_phi_threading_when_the_join_only_returns() {
    let mut program = parse_program(
        "
function @choose(%x : u32) -> u32 {
  block ^entry:
    %empty = cmp eq u32 %x, 0
    branch %empty, ^join, ^more
  block ^more:
    %other = binary xor u32 %x, 7
    jump ^join
  block ^join:
    %value = phi u32 [^entry: 19, ^more: %other]
    return u32 %value
}",
    );
    let mut stats = OptimizerStats::default();
    with_function_context(&mut program, 0, &mut stats, 3, |context| {
        assert!(!thread_jumps(context).unwrap());
        // Only constant-phi threading needs the instruction-to-block map.
        assert!(context.block_of.is_empty());
    });
}

// The control tag and the two payloads are merged in the same block.
// Both incoming edges select a known arm, each with its own payload.
const DIAMOND: &str = "
function @choose(%x : u32) -> i64 {
  block ^entry:
    %empty = cmp eq u32 %x, 0
    branch %empty, ^join, ^pack
  block ^pack:
    %other = binary xor u32 %x, 7
    %a = convert zext i64 u32 %x
    %b = convert zext i64 u32 %other
    %upper = binary shl i64 %b, 32
    %packed = binary or i64 %a, %upper
    jump ^join
  block ^join:
    %first = phi i64 [^entry: 19, ^pack: 0]
    %last = phi i64 [^entry: 11, ^pack: 0]
    %bits = phi i64 [^entry: 1, ^pack: %packed]
    %tag = phi i64 [^entry: 1, ^pack: 0]
    %ok = cmp eq i64 %tag, 0
    branch %ok, ^yes, ^no
  block ^no:
    %error = binary xor i64 %first, %last
    jump ^finish
  block ^yes:
    %low = convert trunc u32 i64 %bits
    %hi = binary ushr i64 %bits, 32
    %lo = convert zext i64 u32 %low
    %top = binary shl i64 %lo, 32
    %value = binary or i64 %hi, %top
    jump ^finish
  block ^finish:
    %answer = phi i64 [^no: %error, ^yes: %value]
    return i64 %answer
}";

#[test]
fn forward_each_payload_to_its_private_arm() {
    for source in [
        DIAMOND.to_owned(),
        DIAMOND
            .replace("cmp eq i64", "cmp ne i64")
            .replace("^yes, ^no", "^no, ^yes"),
    ] {
        let output = optimize(&source);
        assert!(
            output.contains("24") && !output.contains("ushr"),
            "{output}"
        );
    }
}

#[test]
fn thread_only_fully_determined_low_bits() {
    let packed = DIAMOND.replace(
        "phi i64 [^entry: 1, ^pack: 0]",
        "convert trunc u8 i64 %bits",
    );
    for (op, mask, partial, tag) in [("or", 255, 254, 255), ("and", -256, -255, 0)] {
        let make = |bits: i32| {
            packed
                .replace("or i64 %a, %upper", &format!("{op} i64 %a, {bits}"))
                .replace("cmp eq i64 %tag, 0", &format!("cmp eq u8 %tag, {tag}"))
        };
        let source = make(mask);
        let output = optimize(&source);
        assert_eq!(output.matches("branch ").count(), 1, "{output}");
        assert!(output.contains("24") && output.contains("shl"), "{output}");
        // The tag is still tested, by a branch or by a select.
        let output = optimize(&make(partial));
        let tests = output.matches("branch ").count() + output.matches("select ").count();
        assert_eq!(tests, 2, "{output}");
    }
}

#[test]
fn keep_values_used_after_the_diamond() {
    let source = DIAMOND.replace(
        "return i64 %answer",
        "%both = binary xor i64 %answer, %bits\n    return i64 %both",
    );
    let output = optimize(&source);
    assert!(output.contains("binary xor i64"), "{output}");
}

#[test]
fn propagate_shared_words_into_a_nested_tag_test() {
    let source = "
function @peek(%ok : u32, %a : i64, %b : i64, %c : i64) -> i64 {
  block ^entry:
    branch %ok, ^some, ^join
  block ^some:
    jump ^join
  block ^join:
    %bits = phi i64 [^some: %a, ^entry: %b]
    %last = phi i64 [^some: %b, ^entry: %c]
    %tag = phi i64 [^some: 0, ^entry: 1]
    %success = cmp eq i64 %tag, 0
    branch %success, ^test, ^err
  block ^test:
    %present = cmp eq i64 %bits, 1
    branch %present, ^value, ^empty
  block ^value:
    %v = binary add i64 %last, 7
    return i64 %v
  block ^empty:
    return i64 0
  block ^err:
    %error = binary xor i64 %bits, %last
    return i64 %error
}";
    let output = optimize(source);
    assert!(output.contains("binary xor i64 %b, %c"), "{output}");
    assert!(output.contains("binary add i64 %b, 7"), "{output}");
}

// The tag is known on two of the three edges, and the payload merged
// beside it is read in both arms and again after them, so no arm keeps
// it private.
const SHARED_PAYLOAD: &str = "
function @pick(%x : u32, %a : i64, %b : i64, %t : i64) -> i64 {
  block ^entry:
    %c = cmp ult u32 %x, 10
    branch %c, ^left, ^mid
  block ^mid:
    %d = cmp ult u32 %x, 20
    branch %d, ^right, ^other
  block ^left:
    %l = binary add i64 %a, 1
    jump ^join
  block ^right:
    %r = binary mul i64 %b, 3
    jump ^join
  block ^other:
    %o = binary xor i64 %a, %b
    jump ^join
  block ^join:
    %payload = phi i64 [^left: %l, ^right: %r, ^other: %o]
    %tag = phi i64 [^left: 0, ^right: 1, ^other: %t]
    %ok = cmp eq i64 %tag, 0
    branch %ok, ^yes, ^no
  block ^yes:
    %y = binary udiv i64 %payload, 5
    jump ^finish
  block ^no:
    %n = binary udiv i64 %payload, 7
    jump ^finish
  block ^finish:
    %answer = phi i64 [^yes: %y, ^no: %n]
    %both = binary xor i64 %answer, %payload
    return i64 %both
}";

fn merges_constants(output: &str) -> bool {
    output
        .lines()
        .any(|line| line.contains(" = phi ") && line.contains(": 0") && line.contains(": 1"))
}

#[test]
fn thread_constant_inputs_past_a_shared_payload() {
    let output = optimize(SHARED_PAYLOAD);
    // Both known edges reach their arm directly; only the unknown input
    // is still tested, and no merged tag is left.
    assert!(output.contains("cmp eq i64 %t, 0"), "{output}");
    assert_eq!(output.matches("branch ").count(), 3, "{output}");
    assert!(!merges_constants(&output), "{output}");
    assert_eq!(output.matches("udiv").count(), 2, "{output}");
}

#[test]
fn thread_constant_inputs_of_a_one_bit_flag() {
    let source = SHARED_PAYLOAD
        .replace(
            "%o = binary xor i64 %a, %b",
            "%o = binary xor i64 %a, %b\n    %w = cmp ult i64 %t, 9\n    %u = convert trunc i1 i64 %w",
        )
        .replace(
            "%tag = phi i64 [^left: 0, ^right: 1, ^other: %t]",
            "%tag = phi i1 [^left: 0, ^right: 1, ^other: %u]",
        );
    for test in [
        "branch %tag, ^yes, ^no",
        "%ok = cmp eq i1 %tag, 0\n    branch %ok, ^yes, ^no",
        "%ok = cmp ne i1 %tag, 0\n    branch %ok, ^yes, ^no",
    ] {
        let source = source.replace("%ok = cmp eq i64 %tag, 0\n    branch %ok, ^yes, ^no", test);
        let output = optimize(&source);
        assert_eq!(output.matches("branch ").count(), 3, "{output}");
        assert!(!merges_constants(&output), "{output}");
        assert_eq!(output.matches("udiv").count(), 2, "{output}");
    }
}

// A lookup whose result is a tag word and two payload words, the tag read
// as the pointer it holds each time it is tested. The result is merged
// with a cached one, tested, perhaps recomputed, merged again and tested
// again: each join's phis are what the next join's phis take from it.
const CHAINED_RESULT: &str = "
declare function @fill(%arg0 : ptr, %arg1 : ptr) -> void
function @lookup(%out : ptr, %m : ptr, %sel : u32) -> void {
  slot $r : obj<24x8>
  block ^entry:
    %rp = addr $r
    %c = cmp ne u32 %sel, 0
    branch %c, ^cached, ^probe
  block ^probe:
    call void @fill(%rp, %m)
    %tag = load i64 %rp
    %f1 = index u8 %rp, 8
    %a = load i64 %f1
    %f2 = index u8 %rp, 16
    %b = load i64 %f2
    %tp = copy ptr %tag
    %none = cmp eq ptr %tp, 0
    branch %none, ^miss, ^first
  block ^miss:
    jump ^merge
  block ^cached:
    %ca = load i64 %m
    %mf = index u8 %m, 8
    %cb = load i64 %mf
    jump ^merge
  block ^merge:
    %ma = phi i64 [^cached: %ca, ^miss: %a]
    %mb = phi i64 [^cached: %cb, ^miss: %b]
    jump ^first
  block ^first:
    %x = phi i64 [^merge: %ma, ^probe: %a]
    %y = phi i64 [^merge: %mb, ^probe: %b]
    %t = phi i64 [^merge: 0, ^probe: %tag]
    %tq = copy ptr %t
    %empty = cmp eq ptr %tq, 0
    branch %empty, ^work, ^second
  block ^work:
    %w = binary add i64 %x, %y
    %small = cmp ult i64 %w, 100
    branch %small, ^second, ^fail
  block ^fail:
    store i64 7, %out
    return void
  block ^second:
    %x2 = phi i64 [^work: %w, ^first: %x]
    %y2 = phi i64 [^work: 0, ^first: %y]
    %t2 = phi i64 [^work: 0, ^first: %t]
    %tr = copy ptr %t2
    %empty2 = cmp eq ptr %tr, 0
    branch %empty2, ^slow, ^found
  block ^found:
    store i64 %t2, %out
    %o1 = index u8 %out, 8
    store i64 %x2, %o1
    %o2 = index u8 %out, 16
    store i64 %y2, %o2
    return void
  block ^slow:
    %s2 = binary mul i64 %x2, 3
    store i64 0, %out
    %o3 = index u8 %out, 8
    store i64 %s2, %o3
    return void
}";

#[test]
fn thread_a_tag_read_as_a_pointer_past_chained_joins() {
    let output = optimize(CHAINED_RESULT);
    // The lookup's own test decides both later ones: a tag it found goes
    // straight to the stores of the result, a missing one meets the
    // cached result and never reaches the second test.
    assert_eq!(output.matches("cmp eq ptr").count(), 1, "{output}");
    assert_eq!(output.matches("branch ").count(), 3, "{output}");
    assert!(output.contains("branch %none, ^merge, ^found"), "{output}");
    assert!(output.contains("store i64 %tag, %out"), "{output}");
    // An integer test of the same word threads the same way.
    let plain = CHAINED_RESULT
        .replace(
            "%tp = copy ptr %tag\n    %none = cmp eq ptr %tp, 0",
            "%none = cmp eq i64 %tag, 0",
        )
        .replace(
            "%tq = copy ptr %t\n    %empty = cmp eq ptr %tq, 0",
            "%empty = cmp eq i64 %t, 0",
        )
        .replace(
            "%tr = copy ptr %t2\n    %empty2 = cmp eq ptr %tr, 0",
            "%empty2 = cmp eq i64 %t2, 0",
        );
    assert!(!plain.contains("copy ptr"), "{plain}");
    let output = optimize(&plain);
    assert_eq!(output.matches("cmp eq i64").count(), 1, "{output}");
    assert_eq!(output.matches("branch ").count(), 3, "{output}");
    // A cached tag that is not known keeps its own test, and nothing more:
    // the lookup's tag still passes it by, and its outcome still decides
    // the last one.
    let unknown = CHAINED_RESULT.replace(
        "%t = phi i64 [^merge: 0, ^probe: %tag]",
        "%t = phi i64 [^merge: %ma, ^probe: %tag]",
    );
    let output = optimize(&unknown);
    assert_eq!(output.matches("cmp eq ptr").count(), 2, "{output}");
    assert!(output.contains("%tq = copy ptr %ma"), "{output}");
    assert!(output.contains("branch %none, ^merge, ^found"), "{output}");
}

#[test]
fn keep_a_carried_value_apart_from_the_new_one() {
    // The element read last is carried around the loop in a phi and
    // compared with the next one. On the back edge the phi's input and the
    // other operand have one name, but the input is what the last pass
    // through the block read and the operand is what this pass reads.
    let output = optimize(
        "
function @any_dup(%p : ptr, %n : i64) -> u32 {
  block ^entry:
    %short = cmp ult i64 %n, 2
    branch %short, ^no, ^pre
  block ^pre:
    %first = load u32 %p
    jump ^head
  block ^head:
    %prev = phi u32 [^pre: %first, ^latch: %next]
    %q = phi ptr [^latch: %q1, ^pre: %p]
    %left = phi i64 [^latch: %left1, ^pre: %n]
    %np = index obj<8x4> %q, 1
    %next = load u32 %np
    %same = cmp eq u32 %prev, %next
    branch %same, ^yes, ^latch
  block ^latch:
    %left1 = binary sub i64 %left, 1
    %done = cmp ult i64 %left1, 2
    %q1 = index u8 %q, 8
    branch %done, ^no, ^head
  block ^yes:
    return u32 1
  block ^no:
    return u32 0
}",
    );
    assert!(
        output.contains("%prev = phi u32 [^pre: %first, ^latch: %next]"),
        "{output}"
    );
    assert!(
        output.contains("%same = cmp eq u32 %prev, %next"),
        "{output}"
    );
    assert!(output.contains("branch %done, ^no, ^head"), "{output}");
    // Two inputs that are one value on an edge still decide the test there.
    let output = optimize(
        "
function @same_inputs(%a : u32, %b : u32, %c : u32, %out : ptr) -> u32 {
  block ^entry:
    branch %c, ^left, ^right
  block ^left:
    store u32 1, %out
    jump ^join
  block ^right:
    store u32 2, %out
    jump ^join
  block ^join:
    %x = phi u32 [^left: %a, ^right: %a]
    %y = phi u32 [^left: %a, ^right: %b]
    %same = cmp eq u32 %x, %y
    branch %same, ^yes, ^no
  block ^yes:
    return u32 7
  block ^no:
    return u32 9
}",
    );
    assert_eq!(output.matches("cmp eq u32").count(), 1, "{output}");
    assert!(
        output.contains("store u32 1, %out\n    return u32 7"),
        "{output}"
    );
}

#[test]
fn hoisted_address_survives_an_exception_from_the_entry_block() {
    // Both arms use the same address. Threading the null edge must leave
    // that definition reachable even when the entry call never returns.
    let source = "
declare function @lookup() -> ptr
declare function @stop() -> void [return=noreturn]
declare function @mark() -> void
declare function @emit(%p : ptr, %n : i32) -> i32
global @data = {
  i32 9
}

function @report(%run : i32) -> i32 {
  block ^entry:
    eh_try ^handler
    call void @stop()
    unreachable
  block ^handler:
    branch %run, ^inspect, ^done
  block ^done:
    return i32 0
  block ^inspect:
    %p = call ptr @lookup()
    %ready = cmp ne ptr %p, 0
    branch %ready, ^setup, ^join
  block ^setup:
    call void @mark()
    jump ^join
  block ^join:
    %address = addr @data
    branch %p, ^yes, ^no
  block ^yes:
    %a = call i32 @emit(%address, 1)
    return i32 %a
  block ^no:
    %b = call i32 @emit(%address, 2)
    return i32 %b
}";
    let output = optimize(source);
    assert_eq!(output.matches("addr @data").count(), 1, "{output}");
    assert_eq!(output.matches("call i32 @emit(").count(), 2, "{output}");
}

const CHECKED_SCAN: &str = "
declare function @fail() -> u32
function @find(%src : ptr, %n : u32, %limit : u32) -> u32 {
  block ^entry:
    branch %n, ^scan, ^end
  block ^scan:
    %i = phi u32 [^entry: 0, ^advance: %next]
    %p = index u8 %src, %i
    %byte = load u8 %p
    branch %byte, ^found, ^advance
  block ^advance:
    %next = binary add u32 %i, 1
    %more = cmp ult u32 %next, %n
    branch %more, ^scan, ^end
  block ^found:
    %outside = cmp uge u32 %i, %n
    branch %outside, ^bad, ^ok
  block ^bad:
    %res = call u32 @fail()
    return u32 %res
  block ^ok:
    return u32 %i
  block ^end:
    return u32 %n
}
";

#[test]
fn every_edge_proves_the_index_below_the_same_bound() {
    let inverted = CHECKED_SCAN
        .replace("cmp ult u32 %next, %n", "cmp ule u32 %n, %next")
        .replace("branch %more, ^scan, ^end", "branch %more, ^end, ^scan")
        .replace("cmp uge u32 %i, %n", "cmp ule u32 %n, %i");
    let strict = CHECKED_SCAN
        .replace("cmp uge", "cmp ult")
        .replace("branch %outside, ^bad, ^ok", "branch %outside, ^ok, ^bad");
    for source in [CHECKED_SCAN, &inverted, &strict] {
        let output = optimize(source);
        assert!(!output.contains("call u32 @fail"), "{output}");
    }
}

#[test]
fn keep_the_check_if_an_incoming_index_can_be_outside() {
    let changing_bound = CHECKED_SCAN
        .replace(
            "    %p = index",
            "    %b = phi u32 [^entry: %n, ^advance: %limit]\n    %p = index",
        )
        .replace("cmp uge u32 %i, %n", "cmp uge u32 %i, %b")
        .replace("cmp ult u32 %next, %n", "cmp ult u32 %next, %b");
    for source in [
        changing_bound,
        CHECKED_SCAN.replace("entry: 0", "entry: 1"),
        CHECKED_SCAN.replace("branch %n", "branch %limit"),
        CHECKED_SCAN.replace("%next, %n", "%next, %limit"),
        CHECKED_SCAN.replace("cmp ult", "cmp ule"),
        CHECKED_SCAN.replace("cmp ult", "cmp lt"),
        CHECKED_SCAN.replace("branch %more, ^scan, ^end", "branch %more, ^end, ^scan"),
        CHECKED_SCAN.replace("branch %more, ^scan, ^end", "branch %more, ^scan, ^scan"),
    ] {
        let output = optimize(&source);
        assert!(output.contains("call u32 @fail"), "{source}\n{output}");
    }
}

#[test]
fn strict_bounds_prove_the_remainder_nonempty() {
    let source = "
declare function @invalid() -> void

function @first(%n : i64, %i : i64) -> i64 {
  block ^entry:
    %in = cmp ult i64 %i, %n
    branch %in, ^slice, ^past
  block ^slice:
    %left = binary sub i64 %n, %i
    %nonempty = cmp uge i64 %left, 1
    branch %nonempty, ^body, ^empty
  block ^body:
    return i64 7
  block ^empty:
    call void @invalid()
    return i64 91
  block ^past:
    return i64 0
}";
    for op in ["sub", "xor"] {
        let input = source.replace("binary sub", &format!("binary {op}"));
        for (test, inverted) in [("uge", false), ("ult", true), ("ugt", false), ("ule", true)] {
            let bound = i32::from(matches!(test, "uge" | "ult"));
            let mut case = input.replace("uge i64 %left, 1", &format!("{test} i64 %left, {bound}"));
            if inverted {
                case = case.replace("^body, ^empty", "^empty, ^body");
            }
            let result = optimize(&case);
            assert!(!result.contains("call void @invalid"), "{case}\n{result}");
            assert!(
                result.contains("cmp ult") && result.contains("7"),
                "{result}"
            );
        }
    }
    for case in [
        source.replace("return i64 7", "return i64 %left"),
        source
            .replace("return i64 7", "return i64 %left")
            .replace("uge i64 %left, 1", "ule i64 1, %left"),
    ] {
        let result = optimize(&case);
        assert!(!result.contains("call void @invalid"), "{case}\n{result}");
        assert!(result.contains("binary sub"), "{result}");
    }
    for case in [
        source.replace("cmp ult", "cmp ule"),
        source.replace("%left, 1", "%left, 2"),
        source.replace("cmp uge", "cmp ge"),
        source.replace("binary sub", "binary add"),
        source
            .replace("%i : i64", "%i : i64, %j : i64")
            .replace("sub i64 %n, %i", "sub i64 %n, %j"),
    ] {
        let result = optimize(&case);
        assert!(result.contains("call void @invalid"), "{case}\n{result}");
    }
}
