declare function @abort() -> void [return=noreturn, unwind=no]
declare function @memset(%dst : ptr, %ch : i32, %n : i64) -> ptr [unwind=no]

global @saved_ptr : ptr [binding=internal] = zero

function @cold_leaf() -> void [binding=internal, no_inline=yes, cold=yes] {
  block ^entry:
    return void
}

function @cold_wrapper(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    call void @cold_leaf()
    %r = binary add i64 %x, 1
    return i64 %r
}

function @warm_caller(%flag : i1, %x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    branch %flag, ^slow, ^fast
  block ^slow:
    call void @cold_leaf()
    jump ^fast
  block ^fast:
    %r = binary add i64 %x, 2
    return i64 %r
}

function @branch_to_cold_wrapper(%flag : i1, %x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    branch %flag, ^slow, ^fast
  block ^slow:
    %c = call i64 @cold_wrapper(%x)
    return i64 %c
  block ^fast:
    return i64 %x
}

function @branch_to_warm_caller(%flag : i1, %x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    branch %flag, ^other, ^fast
  block ^other:
    %w = call i64 @warm_caller(0, %x)
    return i64 %w
  block ^fast:
    return i64 %x
}

function @merge_abort_tails(%a : i64, %b : i64, %c : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %ba = cmp lt i64 %a, 0
    branch %ba, ^trap1, ^ok1
  block ^trap1:
    call void @abort()
    unreachable
  block ^ok1:
    %bb = cmp lt i64 %b, 0
    branch %bb, ^trap2, ^ok2
  block ^trap2:
    call void @abort()
    unreachable
  block ^ok2:
    %bc = cmp lt i64 %c, 0
    branch %bc, ^trap3, ^ok3
  block ^trap3:
    call void @abort()
    unreachable
  block ^ok3:
    %s1 = binary add i64 %a, %b
    %s2 = binary add i64 %s1, %c
    return i64 %s2
}

function @fill_and_sum(%dst : ptr, %v : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %ign = call ptr @memset(%dst, 0, 64)
    store i64 %v, %dst
    %p8 = index u8 %dst, 8
    %w = binary add i64 %v, 3
    store i64 %w, %p8
    %a = load i64 %dst
    %b = load i64 %p8
    %s = binary add i64 %a, %b
    return i64 %s
}

function @capture_ptr(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    store ptr %p, @saved_ptr
    %v = load i64 %p
    return i64 %v
}

function @share_nonescaping_slots(%x : i64) -> i64 [no_inline=yes] {
  slot $a : obj<64x8>
  slot $b : obj<64x8>
  slot $c : obj<64x8>
  block ^entry:
    %pa = addr $a
    %r0 = call i64 @fill_and_sum(%pa, %x)
    %pb = addr $b
    %r1 = call i64 @fill_and_sum(%pb, %r0)
    %pc = addr $c
    %r2 = call i64 @fill_and_sum(%pc, %r1)
    return i64 %r2
}

function @keep_overlapping_slots(%x : i64) -> i64 [no_inline=yes] {
  slot $a : obj<64x8>
  slot $b : obj<64x8>
  block ^entry:
    %pa = addr $a
    %pb = addr $b
    %r0 = call i64 @fill_and_sum(%pa, %x)
    %r1 = call i64 @fill_and_sum(%pb, %r0)
    %va = load i64 %pa
    %vb = load i64 %pb
    %s = binary add i64 %va, %vb
    %t = binary add i64 %s, %r1
    return i64 %t
}

function @keep_escaped_slots(%x : i64) -> i64 [no_inline=yes] {
  slot $a : obj<64x8>
  slot $b : obj<64x8>
  block ^entry:
    %pa = addr $a
    store i64 %x, %pa
    %r0 = call i64 @capture_ptr(%pa)
    %pb = addr $b
    store i64 %r0, %pb
    %r1 = call i64 @capture_ptr(%pb)
    %s = binary add i64 %r0, %r1
    return i64 %s
}

function @wide_loop_literals(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %empty = cmp le i64 %n, 0
    branch %empty, ^done, ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %ni]
    %acc = phi i64 [^entry: 0, ^loop: %nacc]
    %off = binary mul i64 %i, 8
    %ep = index u8 %p, %off
    %v = load i64 %ep
    %m0 = binary and i64 %v, 9187201950435737471
    %m1 = binary add i64 %m0, 9187201950435737471
    %m2 = binary or i64 %v, %m1
    %m3 = unary bitnot i64 %m2
    %m4 = binary and i64 %m3, -9187201950435737472
    %m5 = binary xor i64 %m4, -9187201950435737472
    %nacc = binary add i64 %acc, %m5
    %ni = binary add i64 %i, 1
    %more = cmp lt i64 %ni, %n
    branch %more, ^loop, ^done
  block ^done:
    %out = phi i64 [^entry: 0, ^loop: %nacc]
    return i64 %out
}

function @join_load_word_compare(%p : ptr [object_bytes=8], %word : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %lo_mem = load u32 %p
    %lo_w = convert trunc u32 i64 %word
    %eq0 = cmp eq u32 %lo_mem, %lo_w
    branch %eq0, ^hi, ^miss
  block ^hi:
    %p4 = index u8 %p, 4
    %hi_mem = load u32 %p4
    %shr = binary ushr i64 %word, 32
    %hi_w = convert trunc u32 i64 %shr
    %eq1 = cmp eq u32 %hi_mem, %hi_w
    branch %eq1, ^hit, ^miss
  block ^hit:
    return i32 1
  block ^miss:
    return i32 0
}

function @main() -> i32 [role=entry] {
  slot $buf : obj<16x8>
  block ^entry:
    %c0 = call i64 @cold_wrapper(4)
    %b0 = cmp ne i64 %c0, 5
    branch %b0, ^fail, ^t1
  block ^t1:
    %c1 = call i64 @branch_to_cold_wrapper(0, 4)
    %c1b = call i64 @branch_to_warm_caller(1, %c1)
    %b1 = cmp ne i64 %c1b, 6
    branch %b1, ^fail, ^t2
  block ^t2:
    %c2 = call i64 @merge_abort_tails(1, 2, 3)
    %b2 = cmp ne i64 %c2, 6
    branch %b2, ^fail, ^t3
  block ^t3:
    %c3 = call i64 @share_nonescaping_slots(1)
    %b3 = cmp ne i64 %c3, 29
    branch %b3, ^fail, ^t4
  block ^t4:
    %c4 = call i64 @keep_overlapping_slots(1)
    %b4 = cmp ne i64 %c4, 19
    branch %b4, ^fail, ^t5
  block ^t5:
    %c5 = call i64 @keep_escaped_slots(7)
    %b5 = cmp ne i64 %c5, 14
    branch %b5, ^fail, ^t6
  block ^t6:
    %bp = addr $buf
    store i64 0, %bp
    %bp8 = index u8 %bp, 8
    store i64 4294967297, %bp8
    %w0 = call i64 @wide_loop_literals(%bp, 2)
    %b6 = cmp eq i64 %w0, 0
    branch %b6, ^fail, ^t7
  block ^t7:
    %m0 = call i32 @join_load_word_compare(%bp8, 4294967297)
    %b7 = cmp ne i32 %m0, 1
    branch %b7, ^fail, ^t8
  block ^t8:
    %m1 = call i32 @join_load_word_compare(%bp8, 8589934593)
    %b8 = cmp ne i32 %m1, 0
    branch %b8, ^fail, ^pass
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
