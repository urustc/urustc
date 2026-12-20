# Pre-inline drop-ladder tail merging collapses repeated early-return
# destructor chains (both scalar and indirect-result) to O(N) before inlining
# expands leaf destructors.

global @freed_sum : i64 [binding=internal] = 0

function @record_free(%tag : i64) -> void [no_inline=yes] {
  block ^entry:
    %cur = load i64 @freed_sum
    %next = binary add i64 %cur, %tag
    store i64 %next, @freed_sum
    return void
}

function @drop_slot(%p : ptr) -> void [binding=internal, inline_hint=yes] {
  block ^entry:
    %cap_p = index u8 %p, 8
    %cap = load i64 %cap_p
    %nz = cmp ne i64 %cap, 0
    branch %nz, ^do_free, ^done
  block ^do_free:
    %tag = load i64 %p
    call void @record_free(%tag)
    jump ^done
  block ^done:
    return void
}

function @init_step(%p : ptr, %tag : i64, %fail_at : i64) -> i64 [no_inline=yes] {
  block ^entry:
    store i64 %tag, %p
    %cap_p = index u8 %p, 8
    store i64 1, %cap_p
    %eq = cmp eq i64 %tag, %fail_at
    branch %eq, ^fail, ^ok
  block ^fail:
    return i64 1
  block ^ok:
    return i64 0
}

function @scalar_ladder(%fail_at : i64) -> i64 [no_inline=yes] {
  slot $v1 : obj<16x8>
  slot $v2 : obj<16x8>
  slot $v3 : obj<16x8>
  slot $r1 : i64
  slot $r2 : i64
  slot $r3 : i64
  slot $r4 : i64
  block ^entry:
    %p1 = addr $v1
    %s1 = call i64 @init_step(%p1, 10, %fail_at)
    %c1 = cmp ne i64 %s1, 0
    branch %c1, ^e1, ^n1
  block ^n1:
    %p2 = addr $v2
    %s2 = call i64 @init_step(%p2, 20, %fail_at)
    %c2 = cmp ne i64 %s2, 0
    branch %c2, ^e2, ^n2
  block ^n2:
    %p3 = addr $v3
    %s3 = call i64 @init_step(%p3, 30, %fail_at)
    %c3 = cmp ne i64 %s3, 0
    branch %c3, ^e3, ^ok
  block ^ok:
    store i64 99, $r4
    %ok3 = addr $v3
    call void @drop_slot(%ok3)
    %ok2 = addr $v2
    call void @drop_slot(%ok2)
    %ok1 = addr $v1
    call void @drop_slot(%ok1)
    %rv4 = load i64 $r4
    return i64 %rv4
  block ^e3:
    store i64 3, $r3
    %e33 = addr $v3
    call void @drop_slot(%e33)
    %e32 = addr $v2
    call void @drop_slot(%e32)
    %e31 = addr $v1
    call void @drop_slot(%e31)
    %rv3 = load i64 $r3
    return i64 %rv3
  block ^e2:
    store i64 2, $r2
    %e22 = addr $v2
    call void @drop_slot(%e22)
    %e21 = addr $v1
    call void @drop_slot(%e21)
    %rv2 = load i64 $r2
    return i64 %rv2
  block ^e1:
    store i64 1, $r1
    %e11 = addr $v1
    call void @drop_slot(%e11)
    %rv1 = load i64 $r1
    return i64 %rv1
}

function @indirect_ladder(%out : ptr [pass=indirect_result], %fail_at : i64) -> void [no_inline=yes] {
  slot $v1 : obj<16x8>
  slot $v2 : obj<16x8>
  slot $v3 : obj<16x8>
  slot $r1 : obj<24x8>
  slot $r2 : obj<24x8>
  slot $r3 : obj<24x8>
  block ^entry:
    %p1 = addr $v1
    %s1 = call i64 @init_step(%p1, 100, %fail_at)
    %c1 = cmp ne i64 %s1, 0
    branch %c1, ^e1, ^n1
  block ^n1:
    %p2 = addr $v2
    %s2 = call i64 @init_step(%p2, 200, %fail_at)
    %c2 = cmp ne i64 %s2, 0
    branch %c2, ^e2, ^n2
  block ^n2:
    %p3 = addr $v3
    %s3 = call i64 @init_step(%p3, 300, %fail_at)
    store i64 %s3, $r3
    %a3 = addr $v3
    call void @drop_slot(%a3)
    %a2 = addr $v2
    call void @drop_slot(%a2)
    %a1 = addr $v1
    call void @drop_slot(%a1)
    %src3 = addr $r3
    copyobj 24x8 %src3, %out
    return void
  block ^e2:
    store i64 2, $r2
    %b2 = addr $v2
    call void @drop_slot(%b2)
    %b1 = addr $v1
    call void @drop_slot(%b1)
    %src2 = addr $r2
    copyobj 24x8 %src2, %out
    return void
  block ^e1:
    store i64 1, $r1
    %c1a = addr $v1
    call void @drop_slot(%c1a)
    %src1 = addr $r1
    copyobj 24x8 %src1, %out
    return void
}

function @main() -> i32 {
  slot $out : obj<24x8>
  block ^entry:
    %a = call i64 @scalar_ladder(10)
    %b = call i64 @scalar_ladder(20)
    %c = call i64 @scalar_ladder(30)
    %d = call i64 @scalar_ladder(0)
    %op = addr $out
    call void @indirect_ladder(%op, 100)
    %i1 = load i64 %op
    call void @indirect_ladder(%op, 200)
    %i2 = load i64 %op
    call void @indirect_ladder(%op, 0)
    %i3 = load i64 %op
    %f = load i64 @freed_sum
    # scalar_ladder: (1+2+3+99)=105, freed: 10 + 30 + 60 + 60 = 160
    # indirect_ladder: (1+2+0)=3, freed: 100 + 300 + 600 = 1000
    %s1 = binary add i64 %a, %b
    %s2 = binary add i64 %s1, %c
    %s3 = binary add i64 %s2, %d
    %s4 = binary add i64 %s3, %i1
    %s5 = binary add i64 %s4, %i2
    %s6 = binary add i64 %s5, %i3
    %ok1 = cmp eq i64 %s6, 108
    %ok2 = cmp eq i64 %f, 1160
    %both = binary and i64 %ok1, %ok2
    %good = cmp ne i64 %both, 0
    branch %good, ^pass, ^fail
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
