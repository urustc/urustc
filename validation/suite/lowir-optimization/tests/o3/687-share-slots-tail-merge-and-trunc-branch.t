# Batch 99: run SHARE_NONESCAPING_SLOTS (with entry Addr dedup) before
# TAIL_MERGE so disjoint per-arm slots collapse into shared drop/copy tails,
# and widen narrow Trunc conditions on Branch and Select when upper source
# bits are already known zero.

function @fill_tmp(%dst : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=72], %v : i64) -> void [no_inline=yes] {
  block ^entry:
    zeroinit 72x8 %dst
    store i64 %v, %dst
    return void
}

function @drop_guard(%g : ptr) -> void [no_inline=yes] {
  block ^entry:
    %cur = load i64 %g
    %next = binary add i64 %cur, 1
    store i64 %next, %g
    return void
}

function @share_then_tail_merge(%out : ptr, %tag : i32) -> void [no_inline=yes] {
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

function @branch_and_select_on_trunc_pmovmskb(%v : v128, %a : i32, %b : i32) -> i32 [no_inline=yes] {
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

function @main() -> i32 {
  slot $out : obj<72x8>
  slot $buf : obj<16x16>
  block ^entry:
    %op = addr $out
    call void @share_then_tail_merge(%op, 0)
    %v0 = load i64 %op
    call void @share_then_tail_merge(%op, 1)
    %v1 = load i64 %op
    call void @share_then_tail_merge(%op, 2)
    %v2 = load i64 %op
    %bp = addr $buf
    zeroinit 16x16 %bp
    %b3 = index u8 %bp, 3
    store u8 128, %b3
    %v = load v128 %bp
    %z = vector pzero
    %t0 = call i32 @branch_and_select_on_trunc_pmovmskb(%v, 10, 20)
    %t1 = call i32 @branch_and_select_on_trunc_pmovmskb(%z, 10, 20)
    %c0 = cmp ne i64 %v0, 10
    %c1 = cmp ne i64 %v1, 20
    %c2 = cmp ne i64 %v2, 30
    %c3 = cmp ne i32 %t0, 11
    %c4 = cmp ne i32 %t1, 20
    %e0 = binary or i1 %c0, %c1
    %e1 = binary or i1 %c2, %c3
    %e2 = binary or i1 %e0, %e1
    %err = binary or i1 %e2, %c4
    %rc = convert zext i32 i1 %err
    return i32 %rc
}
