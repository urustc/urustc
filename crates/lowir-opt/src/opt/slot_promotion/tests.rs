use super::{body_of, optimize};

#[test]
fn share_slots_enables_tail_merge_and_widens_trunc_branch_select() {
    let source = r#"
function @fill_tmp(%dst : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=72], %v : i64) -> void [no_inline=yes] {
  block ^entry:
    zeroinit 72x8 %dst
    store i64 %v, %dst
    return void
}

declare function @drop_guard(%g : ptr) -> void

function @share_then_tail_merge(%out : ptr, %tag : i32) -> void {
  slot $g : obj<16x8>
  slot $s0 : obj<72x8>
  slot $s1 : obj<72x8>
  slot $s2 : obj<72x8>
  block ^entry:
    %gp = addr $g
    zeroinit 16x8 %gp
    %p0 = addr $s0
    %p1 = addr $s1
    %p2 = addr $s2
    switch %tag, ^arm2, 0:^arm0, 1:^arm1
  block ^arm0:
    call void @fill_tmp(%p0, 10)
    call void @drop_guard(%gp)
    copyobj 72x8 %p0, %out
    return void
  block ^arm1:
    call void @fill_tmp(%p1, 20)
    call void @drop_guard(%gp)
    copyobj 72x8 %p1, %out
    return void
  block ^arm2:
    call void @fill_tmp(%p2, 30)
    call void @drop_guard(%gp)
    copyobj 72x8 %p2, %out
    return void
}

function @branch_and_select_on_trunc_pmovmskb(%v : v128, %a : i32, %b : i32) -> i32 {
  block ^entry:
    %m32 = vector pmovmskb %v
    %m16 = convert trunc u16 i32 %m32
    %sel = select i32 %m16, %a, %b
    branch %m16, ^yes, ^no
  block ^yes:
    %inc = binary add i32 %sel, 1
    return i32 %inc
  block ^no:
    return i32 %sel
}
"#;
    let output = optimize(source);

    let tail_fn = output
        .split("function @share_then_tail_merge")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert_eq!(
        tail_fn.matches("call void @drop_guard").count(),
        1,
        "expected SHARE_NONESCAPING_SLOTS before TAIL_MERGE to collapse 3 drop+copy tails into 1:\n{tail_fn}"
    );
    assert_eq!(
        tail_fn.matches("copyobj 72x8").count(),
        1,
        "expected shared sret copyobj tail:\n{tail_fn}"
    );

    let br_fn = output
        .split("function @branch_and_select_on_trunc_pmovmskb")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        !br_fn.contains("convert trunc u16"),
        "expected trunc u16 feeding branch and select to be widened away:\n{br_fn}"
    );
}

#[test]
fn the_two_slots_of_a_move_are_one_slot() {
    // A block copy whose source is not read again is a move, and slot
    // sharing gives the two slots of a move one slot: the copy then copies
    // nothing and goes.  @chain makes a value, moves it to a slot that is
    // read and on one path to a third that is changed and copied out.
    // @either moves one of two values into the slot that is read.  A source
    // read after the copy, a source made again while the copy is still read
    // and a destination read between the source being made and the copy
    // each keep two slots and the copy.
    let source = r#"
function @make(%out : ptr, %seed : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    store i64 %seed, %out
    %q = index i64 %out, 39
    %t = binary add i64 %seed, 39
    store i64 %t, %q
    return void
}

function @sum(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %q = index i64 %p, 39
    %b = load i64 %q
    %s = binary add i64 %a, %b
    return i64 %s
}

function @chain(%seed : i64, %out : ptr) -> i64 [binding=strong, object=chain, no_inline=yes] {
  slot $made : obj<320x8>
  slot $param : obj<320x8>
  slot $local : obj<320x8>
  block ^entry:
    %a = addr $made
    call void @make(%a, %seed)
    %b = addr $param
    copyobj 320x8 %a, %b
    %early = call i64 @sum(%b)
    %z = cmp eq i64 %seed, 0
    branch %z, ^none, ^some
  block ^none:
    return i64 %early
  block ^some:
    %c = addr $local
    copyobj 320x8 %b, %c
    store i64 7, %c
    %late = call i64 @sum(%c)
    copyobj 320x8 %c, %out
    return i64 %late
}

function @either(%seed : i64) -> i64 [binding=strong, object=either, no_inline=yes] {
  slot $left : obj<320x8>
  slot $right : obj<320x8>
  slot $both : obj<320x8>
  block ^entry:
    %d = addr $both
    %z = cmp ult i64 %seed, 10
    branch %z, ^low, ^high
  block ^low:
    %a = addr $left
    call void @make(%a, %seed)
    copyobj 320x8 %a, %d
    jump ^join
  block ^high:
    %b = addr $right
    call void @make(%b, 77)
    copyobj 320x8 %b, %d
    jump ^join
  block ^join:
    %r = call i64 @sum(%d)
    return i64 %r
}

function @kept(%seed : i64) -> i64 [binding=strong, object=kept, no_inline=yes] {
  slot $first : obj<320x8>
  slot $second : obj<320x8>
  block ^entry:
    %a = addr $first
    call void @make(%a, %seed)
    %b = addr $second
    copyobj 320x8 %a, %b
    store i64 1000, %b
    %x = call i64 @sum(%a)
    %y = call i64 @sum(%b)
    %r = binary mul i64 %x, %y
    return i64 %r
}

function @remade(%seed : i64) -> i64 [binding=strong, object=remade, no_inline=yes] {
  slot $first : obj<320x8>
  slot $second : obj<320x8>
  block ^entry:
    %a = addr $first
    call void @make(%a, %seed)
    %b = addr $second
    copyobj 320x8 %a, %b
    call void @make(%a, 500)
    %y = call i64 @sum(%b)
    %x = call i64 @sum(%a)
    %r = binary mul i64 %x, %y
    return i64 %r
}

function @between(%seed : i64) -> i64 [binding=strong, object=between, no_inline=yes] {
  slot $first : obj<320x8>
  slot $second : obj<320x8>
  block ^entry:
    %b = addr $second
    call void @make(%b, 9)
    %a = addr $first
    call void @make(%a, %seed)
    %x = call i64 @sum(%b)
    copyobj 320x8 %a, %b
    %y = call i64 @sum(%b)
    %r = binary mul i64 %x, %y
    return i64 %r
}


"#;
    let output = optimize(source);
    let chain = body_of(&output, "chain");
    assert_eq!(chain.matches("  slot ").count(), 1, "{chain}");
    assert_eq!(chain.matches("copyobj").count(), 1, "{chain}");
    assert!(chain.contains(", %out\n"), "{chain}");
    let either = body_of(&output, "either");
    assert_eq!(either.matches("  slot ").count(), 1, "{either}");
    assert_eq!(either.matches("copyobj").count(), 0, "{either}");
    assert_eq!(either.matches("call void @make").count(), 2, "{either}");
    for name in ["kept", "remade", "between"] {
        let body = body_of(&output, name);
        assert_eq!(body.matches("  slot ").count(), 2, "{name}:\n{body}");
        assert_eq!(body.matches("copyobj").count(), 1, "{name}:\n{body}");
    }
}

#[test]
fn a_slot_indexed_by_a_value_keeps_what_it_holds() {
    // An index of a slot by a value makes a pointer into the slot; it does
    // not let the slot's address out.  A store through a pointer that was
    // not made from the address cannot reach the slot, so what the slot
    // holds is still known after it.  A store through the indexed pointer,
    // a join of it with another pointer, and a call that may keep it each
    // leave the slot to be read again.  An array iterator that keeps its
    // position in the slot beside the bytes it copies out is a counted
    // loop once the position is known, and unrolls to one store.
    let source = r#"
declare function @keep(%p : ptr) -> void [unwind=no, linkage=c, binding=strong, object=keep]

function @kept(%out : i64, %i : i64, %v : i64) -> i64 [binding=strong, object=kept, no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    store i64 %v, %p
    %d = index i8 %p, 8
    store i64 7, %d
    %at = index u8 %d, %i
    %b = load u8 %at
    %o = copy ptr %out
    store u8 %b, %o
    %r = load i64 %p
    return i64 %r
}

function @written(%i : i64, %v : i64) -> i64 [binding=strong, object=written, no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    store i64 %v, %p
    %d = index i8 %p, 8
    store i64 7, %d
    %at = index u8 %p, %i
    store u8 1, %at
    %r = load i64 %p
    return i64 %r
}

function @joined(%out : ptr, %i : i64, %v : i64, %c : i64) -> i64 [binding=strong, object=joined, no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    store i64 %v, %p
    %d = index i8 %p, 8
    store i64 7, %d
    %at = index u8 %p, %i
    %k = cmp eq i64 %c, 0
    branch %k, ^a, ^b
  block ^a:
    jump ^b
  block ^b:
    %q = phi ptr [^entry: %at, ^a: %out]
    store u8 1, %q
    %r = load i64 %p
    return i64 %r
}

function @handed(%out : i64, %i : i64, %v : i64) -> i64 [binding=strong, object=handed, no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    store i64 %v, %p
    %d = index i8 %p, 8
    store i64 7, %d
    %at = index u8 %p, %i
    call void @keep(%at)
    store i64 %v, %p
    %o = copy ptr %out
    store u8 1, %o
    %r = load i64 %p
    return i64 %r
}

function @word(%o128 : i128, %len : i64, %value : u32) -> i64 [binding=strong, object=word, no_inline=yes] {
  slot $it : obj<24x8>
  block ^entry:
    %oi = convert trunc i64 i128 %o128
    %out = copy ptr %oi
    %p = addr $it
    store i64 0, %p
    %e = index i8 [projection=field] %p, 8
    store i64 4, %e
    %d = index i8 [projection=field] %p, 16
    %z = convert zext i64 u32 %value
    store i64 %z, %d
    %data = index u8 %p, 16
    jump ^loop
  block ^loop:
    %n = phi i64 [^loop: %n1, ^entry: %len]
    %i = phi i64 [^loop: %next, ^entry: 0]
    %i1 = binary add i64 %i, 1
    store i64 %i1, %p
    %at = index u8 %data, %i
    %b = load u8 %at
    %o = index u8 %out, %n
    store u8 %b, %o
    %n1 = binary add i64 %n, 1
    %next = load i64 %p
    %c = cmp ne i64 %next, 4
    branch %c, ^loop, ^done
  block ^done:
    return i64 %n1
}
"#;
    let output = optimize(source);
    let body = |name: &str| {
        output
            .split(&format!("function @{name}("))
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .unwrap_or_else(|| panic!("{output}"))
            .to_string()
    };
    let kept = body("kept");
    assert!(
        !kept.contains("load i64") && kept.contains("return i64 %v"),
        "{output}"
    );
    for name in ["written", "joined", "handed"] {
        assert_eq!(body(name).matches("load i64").count(), 1, "{output}");
    }
    let word = body("word");
    assert!(
        !word.contains("branch") && !word.contains("store u8") && !word.contains("load"),
        "{output}"
    );
    assert_eq!(word.matches("store u32 %value").count(), 1, "{output}");
}

#[test]
fn eh_moves_share_one_slot_and_handler_live_slots_stay_apart() {
    let source = r#"
declare function @may_panic(%x : i64) -> void
declare function @drop_other(%p : ptr) -> void
declare function @abort_cleanup() -> void [return=noreturn, unwind=no]
declare function @resume_ex(%e : ptr) -> void [return=noreturn]

function @make(%out : ptr, %seed : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    store i64 %seed, %out
    %q = index i64 %out, 39
    %t = binary add i64 %seed, 39
    store i64 %t, %q
    return void
}

function @bump(%p : ptr) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %b = binary add i64 %a, 1
    store i64 %b, %p
    return void
}

function @sum(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %q = index i64 %p, 39
    %b = load i64 %q
    %s = binary add i64 %a, %b
    return i64 %s
}

function @eh_move_chain(%seed : i64) -> i64 [binding=strong, object=eh_move_chain, no_inline=yes] {
  slot $s0 : obj<320x8>
  slot $s1 : obj<320x8>
  slot $s2 : obj<320x8>
  slot $other : obj<8x8>
  slot $ex : ptr
  block ^entry:
    %a0 = addr $s0
    call void @make(%a0, %seed)
    %ao = addr $other
    store i64 %seed, %ao
    eh_cleanup ^land1
    call void @may_panic(%seed)
    eh_end
    call void @bump(%a0)
    %a1 = addr $s1
    copyobj 320x8 %a0, %a1
    eh_cleanup ^land2
    call void @may_panic(%seed)
    eh_end
    call void @bump(%a1)
    %a2 = addr $s2
    copyobj 320x8 %a1, %a2
    %r = call i64 @sum(%a2)
    call void @drop_other(%ao)
    return i64 %r
  block ^land1:
    eh_cleanup
    %e1 = exception ptr
    eh_end
    store ptr %e1, $ex
    jump ^clean1
  block ^land2:
    eh_cleanup
    %e2 = exception ptr
    eh_end
    store ptr %e2, $ex
    jump ^clean2
  block ^clean1:
    eh_try ^stop1
    call void @drop_other(%ao)
    eh_end
    jump ^res
  block ^clean2:
    eh_try ^stop2
    call void @drop_other(%ao)
    eh_end
    jump ^res
  block ^stop1:
    eh_catch_all, 1
    %se1 = exception ptr
    jump ^abort
  block ^stop2:
    eh_catch_all, 1
    %se2 = exception ptr
    jump ^abort
  block ^abort:
    call void @abort_cleanup()
    unreachable
  block ^res:
    %re = load ptr $ex
    call void @resume_ex(%re)
    unreachable
}

function @eh_dead_after_throw(%seed : i64) -> i64 [binding=strong, object=eh_dead_after_throw, no_inline=yes] {
  slot $first : obj<320x8>
  slot $second : obj<320x8>
  slot $ex : ptr
  block ^entry:
    %a = addr $first
    call void @make(%a, %seed)
    eh_cleanup ^land1
    call void @may_panic(%seed)
    eh_end
    %b = addr $second
    copyobj 320x8 %a, %b
    call void @bump(%b)
    %r = call i64 @sum(%b)
    return i64 %r
  block ^land1:
    eh_cleanup
    %e1 = exception ptr
    eh_end
    store ptr %e1, $ex
    %d = call i64 @sum(%a)
    call void @may_panic(%d)
    %re = load ptr $ex
    call void @resume_ex(%re)
    unreachable
}

function @eh_handler_reads_source(%seed : i64) -> i64 [binding=strong, object=eh_handler_reads_source, no_inline=yes] {
  slot $first : obj<320x8>
  slot $second : obj<320x8>
  slot $ex : ptr
  block ^entry:
    %a = addr $first
    call void @make(%a, %seed)
    %b = addr $second
    copyobj 320x8 %a, %b
    store i64 999, %b
    eh_cleanup ^land1
    call void @may_panic(%seed)
    eh_end
    %r = call i64 @sum(%b)
    return i64 %r
  block ^land1:
    eh_cleanup
    %e1 = exception ptr
    eh_end
    store ptr %e1, $ex
    %d = call i64 @sum(%a)
    call void @may_panic(%d)
    %re = load ptr $ex
    call void @resume_ex(%re)
    unreachable
}

function @eh_overwritten_after_throw(%seed : i64) -> i64 [binding=strong, object=eh_overwritten_after_throw, no_inline=yes] {
  slot $first : obj<320x8>
  slot $other : obj<320x8>
  slot $ex : ptr
  block ^entry:
    %a = addr $first
    call void @make(%a, %seed)
    %b = addr $other
    call void @make(%b, 50)
    eh_cleanup ^land1
    call void @may_panic(%seed)
    eh_end
    zeroinit 320x8 %a
    store i64 7, %a
    %x = call i64 @sum(%a)
    %y = call i64 @sum(%b)
    %r = binary add i64 %x, %y
    return i64 %r
  block ^land1:
    eh_cleanup
    %e1 = exception ptr
    eh_end
    store ptr %e1, $ex
    %d = call i64 @sum(%a)
    call void @may_panic(%d)
    %re = load ptr $ex
    call void @resume_ex(%re)
    unreachable
}

function @fill_or_throw(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=320], %seed : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    call void @may_panic(%seed)
    zeroinit 320x8 %out
    store i64 7, %out
    return void
}

function @eh_throwing_write(%seed : i64) -> i64 [binding=strong, object=eh_throwing_write, no_inline=yes] {
  slot $first : obj<320x8>
  slot $other : obj<320x8>
  slot $moved : obj<320x8>
  slot $ex : ptr
  block ^entry:
    %a = addr $first
    call void @make(%a, %seed)
    %b = addr $other
    call void @make(%b, 50)
    %c = addr $moved
    copyobj 320x8 %b, %c
    call void @bump(%c)
    %y = call i64 @sum(%c)
    eh_cleanup ^land1
    call void @fill_or_throw(%a, %seed)
    eh_end
    %x = call i64 @sum(%a)
    %r = binary add i64 %x, %y
    return i64 %r
  block ^land1:
    eh_cleanup
    %e1 = exception ptr
    eh_end
    store ptr %e1, $ex
    %d = call i64 @sum(%a)
    call void @may_panic(%d)
    %re = load ptr $ex
    call void @resume_ex(%re)
    unreachable
}
"#;
    let output = optimize(source);
    let chain = body_of(&output, "eh_move_chain");
    assert_eq!(chain.matches("obj<320x8>").count(), 1, "{chain}");
    assert_eq!(chain.matches("copyobj").count(), 0, "{chain}");
    let dead = body_of(&output, "eh_dead_after_throw");
    assert_eq!(dead.matches("obj<320x8>").count(), 1, "{dead}");
    assert_eq!(dead.matches("copyobj").count(), 0, "{dead}");
    let reads = body_of(&output, "eh_handler_reads_source");
    assert_eq!(reads.matches("obj<320x8>").count(), 2, "{reads}");
    assert_eq!(reads.matches("copyobj").count(), 1, "{reads}");
    for name in ["eh_overwritten_after_throw", "eh_throwing_write"] {
        let body = body_of(&output, name);
        assert_eq!(body.matches("obj<320x8>").count(), 2, "{body}");
        assert!(!body.contains("copyobj"), "{body}");
    }
}

#[test]
fn empty_pointer_barrier_keeps_the_argument_private_to_its_own_slot() {
    let source = r#"
assembly @barrier intel readwrite 1 0 0 1 {
  operand ptr 0 -1 1 0 0 {
    alternative 1 0 -1 {
      group (rax:0)
      group (rcx:0)
    }
  }
}

declare function @may_panic(%seed : i64) -> void

function @fill(%p : ptr, %v : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    store i64 %v, %p
    %q = index i64 %p, 39
    store i64 11, %q
    return void
}

function @sum(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %q = index i64 %p, 39
    %b = load i64 %q
    %r = binary add i64 %a, %b
    return i64 %r
}

function @shift(%input : ptr, %v : i64) -> i64 {
  slot $before : obj<320x8>
  slot $after : obj<320x8>
  block ^entry:
    %a = addr $before
    call void @fill(%a, %v)
    asm @barrier(%input)
    eh_cleanup ^handler
    call void @may_panic(%v)
    eh_end
    %b = addr $after
    copyobj 320x8 %a, %b
    %r = call i64 @sum(%b)
    return i64 %r
  block ^handler:
    resume
}
"#;
    let output = optimize(source);
    let shift = body_of(&output, "shift");
    assert!(shift.contains("asm @barrier("), "{shift}");
    assert!(!shift.contains("copyobj 320x8"), "{shift}");

    for control in [
        source.replace("@barrier(%input)", "@barrier(%a)"),
        source.replace(
            "asm @barrier(%input)",
            "%field = index i64 %a, 2\n    asm @barrier(%field)",
        ),
        source.replacen("\n}", "\n  text \"nop\"\n}", 1),
    ] {
        let output = optimize(&control);
        let shift = body_of(&output, "shift");
        assert!(shift.contains("asm @barrier("), "{shift}");
        assert!(shift.contains("copyobj 320x8"), "{shift}");
    }
}

#[test]
fn borrow_a_checked_sum_after_the_loop() {
    let src = r#"
declare function @record(%value : ptr) -> i64
declare function @bounds(%id : i64) -> void [return=noreturn]
declare function @cleanup() -> void [unwind=no]

function @checked_total(%rows : ptr, %ids : ptr, %count : i64) -> i64 {
  slot $total : i64
  block ^entry:
    store i64 0, $total
    %empty = cmp eq i64 %count, 0
    branch %empty, ^exit, ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^valid: %next]
    %p = index i64 %ids, %i
    %id = load i64 %p
    eh_cleanup ^drop
    %base = load ptr %rows
    %lp = index u8 %rows, 8
    %len = load i64 %lp
    %ok = cmp ult i64 %id, %len
    branch %ok, ^valid, ^fail
  block ^fail:
    call void @bounds(%id)
    unreachable
  block ^valid:
    %q = index i64 %base, %id
    %item = load i64 %q
    eh_end
    %old = load i64 $total
    %sum = binary add i64 %old, %item
    store i64 %sum, $total
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, %count
    branch %more, ^loop, ^exit
  block ^exit:
    %ptr = addr $total
    %val = call i64 @record(%ptr)
    return i64 %val
  block ^drop:
    call void @cleanup()
    resume
}

"#;
    let out = optimize(src);
    let sum = body_of(&out, "checked_total");
    assert_eq!(sum.matches("store i64").count(), 1, "{sum}");
    assert!(!sum.contains("load i64 $total"), "{sum}");
    assert!(sum.contains("call i64 @record"), "{sum}");
    assert!(sum.contains("call void @bounds"), "{sum}");

    // A handler merged into the entry by inlining cannot observe the borrow.
    let before = src
        .replace(
            "declare function @record",
            "declare function @prep() -> void\ndeclare function @record",
        )
        .replace(
            "  block ^entry:",
            r#"  block ^start:
    eh_cleanup ^before
    call void @prep()
    eh_end
    jump ^entry
  block ^before:
    %ex = exception ptr
    eh_end
    %ok_before = cmp eq ptr %ex, 0
    branch %ok_before, ^entry, ^panic_before
  block ^panic_before:
    call void @bounds(0)
    unreachable
  block ^entry:"#,
        );
    let out = optimize(&before);
    let sum = body_of(&out, "checked_total");
    assert_eq!(sum.matches("store i64").count(), 1, "{sum}");

    // A cleanup after the callback must see the replacement value.
    let after_throw = src
        .replace("    %ptr = addr", "    eh_cleanup ^after\n    %ptr = addr")
        .replace(
            "    return i64 %val",
            r#"    eh_end
    return i64 %val
  block ^after:
    %seen = load i64 $total
    call void @bounds(%seen)
    unreachable"#,
        );
    let out = optimize(&after_throw);
    let sum = body_of(&out, "checked_total");
    assert!(sum.contains("load i64 $total"), "{sum}");

    // The callback can overwrite the integer. A subsequent read must see it.
    let after = src.replace("return i64 %val", "%v = load i64 $total\n    return i64 %v");
    let out = optimize(&after);
    let sum = body_of(&out, "checked_total");
    let (_, tail) = sum.split_once("call i64 @record").unwrap();
    assert!(tail.contains("load i64"), "{sum}");

    // Escaping before the loop makes aliases from other calls possible.
    let early = src.replace("    %ptr = addr $total\n", "").replace(
        "    %empty =",
        "    %ptr = addr $total\n    %unused = call i64 @record(%ptr)\n    %empty =",
    );
    let out = optimize(&early);
    let sum = body_of(&out, "checked_total");
    assert_eq!(sum.matches("call i64 @record").count(), 2, "{sum}");
    assert!(sum.contains("load i64 $total"), "{sum}");
}

#[test]
fn shared_cleanup_needs_the_value_at_each_throw_site() {
    let source = r#"
declare function @may_throw(%x : i64) -> void
declare function @observe(%value : i64, %tag : i64) -> void [unwind=no]
declare function @resume_ex(%e : ptr) -> void [return=noreturn]

function @choose(%x : i64) -> void {
  slot $value : i64
  slot $tag : i64
  block ^entry:
    store i64 0, $value
    store i64 42, $tag
    %test = cmp eq i64 %x, 1
    branch %test, ^one, ^two
  block ^one:
    store i64 1, $value
    eh_cleanup ^land
    call void @may_throw(%x)
    eh_end
    return void
  block ^two:
    store i64 2, $value
    eh_cleanup ^land
    call void @may_throw(%x)
    eh_end
    return void
  block ^land:
    eh_cleanup
    %exc = exception ptr
    eh_end
    %v = load i64 $value
    %t = load i64 $tag
    call void @observe(%v, %t)
    call void @resume_ex(%exc)
    unreachable
}
"#;
    for level in 1..=3 {
        let output = super::optimize_at_level(source, false, level);
        let body = body_of(&output, "choose");
        let slot = body
            .lines()
            .find_map(|line| line.trim().strip_prefix("%v = load i64 "))
            .unwrap_or_else(|| panic!("-O{level}: {body}"));
        for value in [1, 2] {
            assert!(
                body.contains(&format!("store i64 {value}, {slot}")),
                "-O{level}: {body}"
            );
        }
        assert!(body.contains("@observe(%v, 42)"), "-O{level}: {body}");
    }
}
