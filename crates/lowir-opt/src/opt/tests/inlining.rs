use super::optimize;

#[test]
fn closing_wave_absorbs_private_bodies_with_one_call_left() {
    use std::fmt::Write;

    // Each body is far past the once cap, and so is the caller, so no
    // small side lets the once wave combine them. Only the private body
    // with a single call can move: the shared one would be copied, and
    // the exported one stays for outside callers.
    let big = |name: &str, attributes: &str| {
        let mut text = format!(
            "function @{name}(%p : ptr) -> i64{attributes} {{\n  block ^entry:\n    %s0 = load volatile i64 %p\n"
        );
        for i in 1..=1300 {
            let _ = writeln!(text, "    %l{i} = load volatile i64 %p");
            let _ = writeln!(text, "    %s{i} = binary add i64 %s{}, %l{i}", i - 1);
        }
        text.push_str("    return i64 %s1300\n}\n\n");
        text
    };
    let mut source = big("lone", " [binding=internal]");
    source.push_str(&big("shared", " [binding=internal]"));
    source.push_str(&big("exported", ""));
    source.push_str(
        "function @first(%p : ptr) -> i64 [no_inline=yes] {\n  block ^entry:\n    %s0 = load volatile i64 %p\n",
    );
    for i in 1..=1300 {
        let _ = writeln!(source, "    %l{i} = load volatile i64 %p");
        let _ = writeln!(source, "    %s{i} = binary add i64 %s{}, %l{i}", i - 1);
    }
    source.push_str(
        r#"    %a = call i64 @lone(%p)
    %b = call i64 @shared(%p)
    %c = call i64 @exported(%p)
    %ab = binary add i64 %a, %b
    %abc = binary add i64 %ab, %c
    %all = binary add i64 %abc, %s1300
    return i64 %all
}

function @second(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %b = call i64 @shared(%p)
    return i64 %b
}
"#,
    );

    let output = optimize(&source);
    assert!(
        !output.contains("@lone"),
        "the lone body should be absorbed"
    );
    assert_eq!(output.matches("call i64 @shared").count(), 2);
    assert_eq!(output.matches("call i64 @exported").count(), 1);
}

#[test]
fn closing_wave_leaves_a_caller_that_would_pass_its_cap() {
    use std::fmt::Write;

    // The same private body with one call, far past the once cap. A caller
    // of a few thousand instructions takes it; one that would pass twenty
    // thousand with it keeps the call.
    let chain = |text: &mut String, count: usize| {
        text.push_str("  block ^entry:\n    %s0 = load volatile i64 %p\n");
        for i in 1..=count {
            let _ = writeln!(text, "    %l{i} = load volatile i64 %p");
            let _ = writeln!(text, "    %s{i} = binary add i64 %s{}, %l{i}", i - 1);
        }
    };
    let program = |caller: usize| {
        let mut source = String::from("function @lone(%p : ptr) -> i64 [binding=internal] {\n");
        chain(&mut source, 1300);
        source.push_str("    return i64 %s1300\n}\n\n");
        source.push_str("function @first(%p : ptr) -> i64 [no_inline=yes] {\n");
        chain(&mut source, caller);
        let _ = writeln!(source, "    %a = call i64 @lone(%p)");
        let _ = writeln!(source, "    %all = binary add i64 %a, %s{caller}");
        source.push_str("    return i64 %all\n}\n");
        source
    };
    let small = optimize(&program(1300));
    assert!(!small.contains("@lone"), "the lone body should be absorbed");
    let large = optimize(&program(9000));
    assert_eq!(large.matches("call i64 @lone").count(), 1);
    assert!(large.contains("function @lone("));
}

#[test]
fn a_callee_given_constants_by_an_inlined_wrapper_is_folded_and_goes_inline() {
    use std::fmt::Write;

    // @fill is one block: a volatile load and sixty operations on its two
    // number parameters, too many to go inline as they stand and with no
    // path to cut for a partial copy. @wrap hands it one constant. Once
    // @wrap is inline in @user both numbers are constants and the sixty
    // operations are one literal; in @other and @third one number is still
    // unknown and the calls stay.
    let mut source = String::from(
        "global @seed : obj<8x8> [binding=internal] = {\n  i64 7\n}\n\n\
         function @fill(%out : ptr, %count : i64, %kind : i64) -> void [binding=internal] {\n  \
         block ^entry:\n    %v = load volatile i64 @seed\n    %x0 = binary mul i64 %count, %kind\n",
    );
    for i in 1..=60 {
        let op = ["add", "xor", "mul"][i % 3];
        let other = if i % 2 == 0 { "%count" } else { "%kind" };
        let _ = writeln!(source, "    %y{i} = binary {op} i64 %x{}, {other}", i - 1);
        let _ = writeln!(source, "    %x{i} = binary add i64 %y{i}, {}", i * 7 + 1);
    }
    source.push_str(
        r#"    %r = binary add i64 %v, %x60
    store i64 %r, %out
    return void
}

function @wrap(%out : ptr, %count : i64) -> void [binding=internal] {
  block ^entry:
    call void @fill(%out, %count, 8)
    return void
}

function @user(%out : ptr) -> void [no_inline=yes] {
  block ^entry:
    call void @wrap(%out, 4)
    return void
}

function @other(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    call void @wrap(%out, %n)
    return void
}

function @third(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 1
    call void @wrap(%out, %m)
    return void
}
"#,
    );
    let output = optimize(&source);
    let body = |name: &str| {
        output
            .split(&format!("function @{name}("))
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .unwrap()
            .to_owned()
    };
    let user = body("user");
    assert!(!user.contains("call"), "{output}");
    assert!(!user.contains("binary mul"), "{output}");
    assert_eq!(
        user.matches("load volatile i64 @seed").count(),
        1,
        "{output}"
    );
    // The sixty operations stay in one function that both other callers
    // call, whichever of the two names it keeps.
    assert_eq!(body("other").matches("call void @").count(), 1, "{output}");
    assert_eq!(body("third").matches("call void @").count(), 1, "{output}");
    assert_eq!(
        output.matches("load volatile i64 @seed").count(),
        2,
        "{output}"
    );
}

#[test]
fn a_folded_copy_that_failed_is_remembered_and_not_made_again() {
    use std::fmt::Write;

    // @fill multiplies by %kind sixty times. With kind 0 every product is
    // zero and the body is a store; with kind 8 nothing folds and the copy
    // is too large to use. Twenty callers pass 8: the first attempt is
    // remembered, so the others cost nothing and do not use up the attempts
    // the callee may fail in a wave. The callers that pass 0, one before
    // the twenty and one after, both get their folded copy.
    let mut source = String::from(
        "function @fill(%out : ptr, %count : i64, %kind : i64) -> void [binding=internal] {\n  \
         block ^entry:\n    %v = load volatile i64 %out\n    %x0 = binary mul i64 %count, %kind\n",
    );
    for i in 1..=60 {
        let _ = writeln!(source, "    %y{i} = binary mul i64 %x{}, %kind", i - 1);
        let _ = writeln!(source, "    %x{i} = binary add i64 %y{i}, %count");
    }
    source.push_str(
        "    %r = binary add i64 %v, %x60\n    store i64 %r, %out\n    return void\n}\n\n",
    );
    let caller = |text: &mut String, name: &str, step: usize, kind: u32| {
        let _ = writeln!(
            text,
            "function @{name}(%out : ptr, %n : i64) -> void [no_inline=yes] {{\n  \
             block ^entry:\n    %m = binary add i64 %n, {step}\n    \
             call void @fill(%out, %m, {kind})\n    return void\n}}\n"
        );
    };
    caller(&mut source, "first", 100, 0);
    for i in 1..=20 {
        caller(&mut source, &format!("mid{i}"), i, 8);
    }
    caller(&mut source, "last", 200, 0);
    let output = optimize(&source);
    let body = |name: &str| {
        output
            .split(&format!("function @{name}("))
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .unwrap()
            .to_owned()
    };
    assert!(!body("first").contains("call"), "{output}");
    assert!(!body("last").contains("call"), "{output}");
    assert_eq!(
        body("mid7").matches("call void @fill").count(),
        1,
        "{output}"
    );
    assert_eq!(output.matches("call void @fill").count(), 20, "{output}");
}

#[test]
fn inliner_keeps_callful_callees_in_giant_nonloop_callers_and_rotation_takes_outer_loops() {
    use std::fmt::Write;

    let mut source = String::from(
        r#"
declare function @ext_free(%p : ptr, %n : i64) -> void

function @drop_helper(%p : ptr, %n : i64) -> void {
  block ^entry:
    %v = load i64 %p
    %nz = cmp ne i64 %v, 0
    branch %nz, ^do_free, ^done
  block ^do_free:
    %n1 = binary add i64 %n, 1
    %n2 = binary mul i64 %n1, 3
    store i64 %n2, %p
    call void @ext_free(%p, %n2)
    jump ^done
  block ^done:
    return void
}

function @leaf_helper(%x : i64) -> i64 {
  block ^entry:
    %a = binary mul i64 %x, 3
    %b = binary add i64 %a, 7
    return i64 %b
}

function @small_caller(%p : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    call void @drop_helper(%p, %n)
    return void
}

function @giant_caller(%p : ptr, %q : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %s0 = load volatile i64 %p
"#,
    );
    for i in 1..=1050 {
        let _ = writeln!(source, "    %l{i} = load volatile i64 %p");
        let _ = writeln!(source, "    %s{i} = binary add i64 %s{}, %l{i}", i - 1);
    }
    source.push_str(
        r#"    call void @drop_helper(%q, %n)
    call void @drop_helper(%p, %n)
    %leaf = call i64 @leaf_helper(%s1050)
    jump ^loop_h
  block ^loop_h:
    %i = phi i64 [^entry: 0, ^loop_b: %i1]
    %lt = cmp lt i64 %i, %n
    branch %lt, ^loop_b, ^done
  block ^loop_b:
    call void @drop_helper(%p, %i)
    %i1 = binary add i64 %i, 1
    jump ^loop_h
  block ^done:
    return i64 %leaf
}

function @outer_cond_latch(%p : ptr, %n : i64, %m : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^outer_h
  block ^outer_h:
    %i = phi i64 [^entry: 0, ^outer_l: %i1]
    %acc = phi i64 [^entry: 0, ^outer_l: %acc_in]
    %odone = cmp eq i64 %i, %n
    branch %odone, ^exit, ^inner_h
  block ^inner_h:
    %j = phi i64 [^outer_h: 0, ^inner_b: %j1]
    %acc_in = phi i64 [^outer_h: %acc, ^inner_b: %acc1]
    %idone = cmp eq i64 %j, %m
    branch %idone, ^outer_l, ^inner_b
  block ^inner_b:
    %v = load volatile i64 %p
    %acc1 = binary add i64 %acc_in, %v
    %j1 = binary add i64 %j, 1
    jump ^inner_h
  block ^outer_l:
    %i1 = binary add i64 %i, 1
    %stop = cmp eq i64 %acc_in, 42
    branch %stop, ^exit, ^outer_h
  block ^exit:
    return i64 %acc
}
"#,
    );

    let output = optimize(&source);

    let small_fn = output
        .split("function @small_caller")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        !small_fn.contains("@drop_helper") && small_fn.contains("@ext_free"),
        "small caller should still inline @drop_helper:\n{small_fn}"
    );

    let giant_fn = output
        .split("function @giant_caller")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    let giant_entry = giant_fn
        .split("block ^entry:")
        .nth(1)
        .unwrap()
        .split("block ^")
        .next()
        .unwrap();
    // Batch 101 refused a callee that itself calls at a giant caller's
    // straight-line sites; measured against the same sources that costs
    // cycles, so the site is judged by its (divided) allowance again.
    assert!(
        !giant_entry.contains("call void @drop_helper"),
        "giant caller non-loop site should inline callful @drop_helper:\n{giant_entry}"
    );
    assert!(
        !giant_fn.contains("@leaf_helper"),
        "giant caller should still inline leaf @leaf_helper"
    );
    assert!(
        giant_fn.contains("@ext_free"),
        "giant caller loop site should still inline @drop_helper"
    );

    let outer_fn = output
        .split("function @outer_cond_latch")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    // Batch 101 left a loop whose latch is the exit of an inner loop
    // unrotated; in paired runs of the same sources the rotation costs
    // no cycles and removes a jump from every pass of the outer loop.
    assert!(
        outer_fn.contains("^split_"),
        "outer conditional-latch loop should be rotated at -O3:\n{outer_fn}"
    );
}

#[test]
fn repeated_upper_words_share_one_specialization_each() {
    use super::{ByteString, parse_program, write_program};
    use crate::interprocedural_cpp::specialize_arguments;
    let source = "
function @upper(%pair : i128) -> i64 [binding=internal] {
  block ^entry:
    %word = binary ushr i128 %pair, 64
    %n = convert trunc i64 i128 %word
    return i64 %n
}
function @test(%x : i64, %y : i64) -> i64 {
  block ^entry:
    %a = convert zext i128 i64 %x
    %b = convert zext i128 i64 %y
    %x1 = binary or i128 %a, 18446744073709551616
    %y1 = binary or i128 %b, 18446744073709551616
    %x2 = binary or i128 %a, 36893488147419103232
    %y2 = binary or i128 %b, 36893488147419103232
    %p = call i64 @upper(%x1)
    %q = call i64 @upper(%y1)
    %r = call i64 @upper(%x2)
    %s = call i64 @upper(%y2)
    %l = binary add i64 %p, %q
    %h = binary add i64 %r, %s
    %result = binary sub i64 %l, %h
    return i64 %result
}
";
    let specialize = |source: &str| {
        let mut program = parse_program(source);
        specialize_arguments(
            true,
            &mut program,
            &mut Default::default(),
            |_, _, _| Ok(()),
        )
        .unwrap();
        let mut text = ByteString::new();
        write_program(&program, &mut text).unwrap();
        String::from_utf8(text.as_bytes().to_vec()).unwrap()
    };
    let result = specialize(source);
    assert_eq!(result.matches("call i64 @upper(").count(), 2, "{result}");
    assert!(
        result.contains("copy i128 1") && result.contains("copy i128 2"),
        "{result}"
    );
    // A sign extension contributes unknown upper bits. So does an
    // unrecognized call site, even if the other calls all agree.
    for varied in [
        source.replace("zext", "sext"),
        source.replace("@upper(%x1)", "@upper(%a)"),
    ] {
        assert_eq!(specialize(&varied).matches("call i64 @upper(").count(), 4);
    }
}
