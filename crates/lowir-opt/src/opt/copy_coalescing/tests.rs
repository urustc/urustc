use super::{body_of, optimize};

#[test]
fn exclusive_result_named_across_unkept_calls_and_post_copy_cleanup() {
    let source = r#"
declare function @extern_drop(%p : ptr) -> void
declare function @may_panic(%x : i64) -> void
declare function @extern_capture(%p : ptr) -> void
declare function @resume_ex(%e : ptr) -> void [return=noreturn]

function @init_big(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %v : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    zeroinit 560x8 %out
    store i64 %v, %out
    return void
}

function @bump_big(%p : ptr) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %b = binary add i64 %a, 1
    store i64 %b, %p
    return void
}

function @chain_and_deferred_drop(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %v : i64, %cond : i1) -> void [binding=strong, object=chain_and_deferred_drop, no_inline=yes] {
  slot $s0 : obj<560x8>
  slot $s1 : obj<560x8>
  slot $s2 : obj<560x8>
  slot $other : obj<8x8>
  slot $ex : ptr
  block ^entry:
    %a0 = addr $s0
    call void @init_big(%a0, %v)
    %ao = addr $other
    store i64 %v, %ao
    eh_cleanup ^land1
    call void @may_panic(%v)
    eh_end
    call void @bump_big(%a0)
    %a1 = addr $s1
    copyobj 560x8 %a0, %a1
    call void @bump_big(%a1)
    %a2 = addr $s2
    copyobj 560x8 %a1, %a2
    branch %cond, ^left, ^right
  block ^left:
    copyobj 560x8 %a2, %out
    call void @extern_drop(%ao)
    return void
  block ^right:
    copyobj 560x8 %a2, %out
    call void @extern_drop(%ao)
    return void
  block ^land1:
    eh_cleanup
    %e1 = exception ptr
    eh_end
    store ptr %e1, $ex
    call void @extern_drop(%ao)
    %re = load ptr $ex
    call void @resume_ex(%re)
    unreachable
}

function @captured_before_drop(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %v : i64) -> void [binding=strong, object=captured_before_drop, no_inline=yes] {
  slot $s0 : obj<560x8>
  slot $other : obj<8x8>
  block ^entry:
    %a0 = addr $s0
    call void @init_big(%a0, %v)
    call void @extern_capture(%a0)
    %ao = addr $other
    store i64 %v, %ao
    copyobj 560x8 %a0, %out
    call void @extern_drop(%ao)
    return void
}

function @partial_return_skips_copy(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %v : i64, %cond : i1) -> void [binding=strong, object=partial_return_skips_copy, no_inline=yes] {
  slot $s0 : obj<560x8>
  slot $other : obj<8x8>
  block ^entry:
    %a0 = addr $s0
    call void @init_big(%a0, %v)
    %ao = addr $other
    store i64 %v, %ao
    branch %cond, ^do_copy, ^skip_copy
  block ^do_copy:
    copyobj 560x8 %a0, %out
    call void @extern_drop(%ao)
    return void
  block ^skip_copy:
    call void @extern_drop(%ao)
    return void
}

function @handler_reads_slot_after_copy(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %v : i64) -> void [binding=strong, object=handler_reads_slot_after_copy, no_inline=yes] {
  slot $s0 : obj<560x8>
  slot $ex : ptr
  block ^entry:
    %a0 = addr $s0
    call void @init_big(%a0, %v)
    copyobj 560x8 %a0, %out
    eh_cleanup ^land1
    call void @may_panic(%v)
    eh_end
    return void
  block ^land1:
    eh_cleanup
    %e1 = exception ptr
    eh_end
    store ptr %e1, $ex
    call void @bump_big(%a0)
    %re = load ptr $ex
    call void @resume_ex(%re)
    unreachable
}
"#;
    let output = optimize(source);
    let ok = body_of(&output, "chain_and_deferred_drop");
    assert_eq!(ok.matches("obj<560x8>").count(), 0, "{ok}");
    assert_eq!(ok.matches("copyobj").count(), 0, "{ok}");
    assert!(ok.contains("call void @init_big(%out, %v)"), "{ok}");
    assert_eq!(ok.matches("call void @bump_big(%out)").count(), 2, "{ok}");
    for name in [
        "captured_before_drop",
        "partial_return_skips_copy",
        "handler_reads_slot_after_copy",
    ] {
        let body = body_of(&output, name);
        assert_eq!(body.matches("obj<560x8>").count(), 1, "{name}:\n{body}");
        assert_eq!(body.matches("copyobj 560x8").count(), 1, "{name}:\n{body}");
    }
}

#[test]
fn a_builtin_return_can_still_alias_the_local_after_the_result_copy() {
    let output = optimize(
        r#"
declare function @memchr(%p : ptr, %ch : i32, %len : i64) -> ptr [unwind=no, linkage=c, binding=strong, object=memchr]

function @make(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %n : i64) -> void [binding=strong, object=make, no_inline=yes] {
  slot $s : obj<560x8>
  block ^entry:
    %p = addr $s
    zeroinit 560x8 %p
    %q = call ptr @memchr(%p, 0, %n)
    copyobj 560x8 %p, %out
    store volatile i8 42, %q
    return void
}
"#,
    );
    assert!(output.contains("copyobj 560x8 %p, %out"), "{output}");
}
