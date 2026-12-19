# Batch 105: a latch that ends in a branch takes its own copy of the header's
# test, for up to eight latches of one loop (a filter with a handful of
# early `continue`s), in outer loops as well as innermost ones: `@sum_rows`
# is an outer loop whose latch is the exit of its inner loop.

function @on_keep(%n : i64, %acc : ptr) -> void [no_inline=yes] {
  block ^entry:
    %cur = load i64 %acc
    %s = binary add i64 %cur, %n
    store i64 %s, %acc
    return void
}

function @filter_few(%base : ptr, %end : ptr, %acc : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^header
  block ^header:
    %p = phi ptr [^entry: %base, ^c0: %p_next, ^c1: %p_next, ^c2: %p_next, ^c3: %p_next, ^keep: %p_next]
    %n = phi i64 [^entry: 0, ^c0: %n0, ^c1: %n1, ^c2: %n2, ^c3: %n3, ^keep: %kept]
    %done = cmp eq ptr %p, %end
    branch %done, ^exit, ^c0
  block ^c0:
    %p_next = index u8 %p, 16
    %a0 = index u8 %p, 0
    %t0 = load u8 %a0
    %n0 = binary add i64 %n, 2
    %s0 = cmp eq u8 %t0, 1
    branch %s0, ^header, ^c1
  block ^c1:
    %a1 = index u8 %p, 1
    %t1 = load u8 %a1
    %n1 = binary add i64 %n, 3
    %s1 = cmp eq u8 %t1, 2
    branch %s1, ^header, ^c2
  block ^c2:
    %a2 = index u8 %p, 2
    %t2 = load u8 %a2
    %n2 = binary add i64 %n, 4
    %s2 = cmp eq u8 %t2, 3
    branch %s2, ^header, ^c3
  block ^c3:
    %a3 = index u8 %p, 3
    %t3 = load u8 %a3
    %n3 = binary add i64 %n, 5
    %s3 = cmp eq u8 %t3, 4
    branch %s3, ^header, ^keep
  block ^keep:
    %kept = binary add i64 %n, 1
    call void @on_keep(%kept, %acc)
    jump ^header
  block ^exit:
    return i64 %n
}

function @filter_many(%base : ptr, %end : ptr, %acc : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^header
  block ^header:
    %p = phi ptr [^entry: %base, ^c0: %p_next, ^c1: %p_next, ^c2: %p_next, ^c3: %p_next, ^c4: %p_next, ^c5: %p_next, ^c6: %p_next, ^c7: %p_next, ^c8: %p_next, ^keep: %p_next]
    %n = phi i64 [^entry: 0, ^c0: %n0, ^c1: %n1, ^c2: %n2, ^c3: %n3, ^c4: %n4, ^c5: %n5, ^c6: %n6, ^c7: %n7, ^c8: %n8, ^keep: %kept]
    %done = cmp eq ptr %p, %end
    branch %done, ^exit, ^c0
  block ^c0:
    %p_next = index u8 %p, 16
    %a0 = index u8 %p, 0
    %t0 = load u8 %a0
    %n0 = binary add i64 %n, 2
    %s0 = cmp eq u8 %t0, 1
    branch %s0, ^header, ^c1
  block ^c1:
    %a1 = index u8 %p, 1
    %t1 = load u8 %a1
    %n1 = binary add i64 %n, 3
    %s1 = cmp eq u8 %t1, 2
    branch %s1, ^header, ^c2
  block ^c2:
    %a2 = index u8 %p, 2
    %t2 = load u8 %a2
    %n2 = binary add i64 %n, 4
    %s2 = cmp eq u8 %t2, 3
    branch %s2, ^header, ^c3
  block ^c3:
    %a3 = index u8 %p, 3
    %t3 = load u8 %a3
    %n3 = binary add i64 %n, 5
    %s3 = cmp eq u8 %t3, 4
    branch %s3, ^header, ^c4
  block ^c4:
    %a4 = index u8 %p, 4
    %t4 = load u8 %a4
    %n4 = binary add i64 %n, 6
    %s4 = cmp eq u8 %t4, 5
    branch %s4, ^header, ^c5
  block ^c5:
    %a5 = index u8 %p, 5
    %t5 = load u8 %a5
    %n5 = binary add i64 %n, 7
    %s5 = cmp eq u8 %t5, 6
    branch %s5, ^header, ^c6
  block ^c6:
    %a6 = index u8 %p, 6
    %t6 = load u8 %a6
    %n6 = binary add i64 %n, 8
    %s6 = cmp eq u8 %t6, 7
    branch %s6, ^header, ^c7
  block ^c7:
    %a7 = index u8 %p, 7
    %t7 = load u8 %a7
    %n7 = binary add i64 %n, 9
    %s7 = cmp eq u8 %t7, 8
    branch %s7, ^header, ^c8
  block ^c8:
    %a8 = index u8 %p, 8
    %t8 = load u8 %a8
    %n8 = binary add i64 %n, 10
    %s8 = cmp eq u8 %t8, 9
    branch %s8, ^header, ^keep
  block ^keep:
    %kept = binary add i64 %n, 1
    call void @on_keep(%kept, %acc)
    jump ^header
  block ^exit:
    return i64 %n
}

function @sum_rows(%p : ptr, %rows : i64, %cols : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^outer_h
  block ^outer_h:
    %i = phi i64 [^entry: 0, ^outer_l: %i1]
    %odone = cmp eq i64 %i, %rows
    branch %odone, ^exit, ^inner_h
  block ^inner_h:
    %j = phi i64 [^outer_h: 0, ^inner_b: %j1]
    %idone = cmp eq i64 %j, %cols
    branch %idone, ^outer_l, ^inner_b
  block ^inner_b:
    call void @on_keep(3, %p)
    %j1 = binary add i64 %j, 1
    jump ^inner_h
  block ^outer_l:
    %i1 = binary add i64 %i, 1
    %v = load i64 %p
    %stop = cmp eq i64 %v, 42
    branch %stop, ^exit, ^outer_h
  block ^exit:
    %r = phi i64 [^outer_h: %i, ^outer_l: %i1]
    return i64 %r
}

function @main() -> i32 {
  slot $recs : obj<64x8>
  slot $acc : i64
  slot $cell : i64
  block ^entry:
    %rp = addr $recs
    zeroinit 64x8 %rp
    store u8 1, %rp
    %r1 = index u8 %rp, 16
    store u8 9, %r1
    %r1b = index u8 %rp, 17
    store u8 2, %r1b
    %r2 = index u8 %rp, 32
    store u8 9, %r2
    %r2b = index u8 %rp, 33
    store u8 9, %r2b
    %r2c = index u8 %rp, 34
    store u8 9, %r2c
    %r2d = index u8 %rp, 35
    store u8 9, %r2d
    %r3 = index u8 %rp, 48
    store u8 9, %r3
    %r3b = index u8 %rp, 49
    store u8 9, %r3b
    %r3c = index u8 %rp, 50
    store u8 3, %r3c
    %rend = index u8 %rp, 64
    %ap = addr $acc
    store i64 0, %ap
    %few = call i64 @filter_few(%rp, %rend, %ap)
    %kept_few = load i64 %ap
    store i64 0, %ap
    %many = call i64 @filter_many(%rp, %rend, %ap)
    %kept_many = load i64 %ap
    %cp = addr $cell
    store i64 0, %cp
    %rows = call i64 @sum_rows(%cp, 4, 5)
    %cell_all = load i64 %cp
    store i64 0, %cp
    %early = call i64 @sum_rows(%cp, 10, 7)
    %cell_early = load i64 %cp
    %e0 = cmp ne i64 %few, 10
    %e1 = cmp ne i64 %kept_few, 6
    %e2 = cmp ne i64 %many, 10
    %e3 = cmp ne i64 %kept_many, 6
    %e4 = cmp ne i64 %rows, 4
    %e5 = cmp ne i64 %cell_all, 60
    %e6 = cmp ne i64 %early, 2
    %e7 = cmp ne i64 %cell_early, 42
    %o0 = binary or i1 %e0, %e1
    %o1 = binary or i1 %e2, %e3
    %o2 = binary or i1 %o0, %o1
    %o3 = binary or i1 %e4, %e5
    %o4 = binary or i1 %e6, %e7
    %o5 = binary or i1 %o3, %o4
    %err = binary or i1 %o2, %o5
    %rc = convert zext i32 i1 %err
    return i32 %rc
}
