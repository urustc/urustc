# Rotated multi-latch induction steps with nowrap flags sink into latches,
# (p != 0) && (p == nonnull_target) folds away the redundant null test,
# and 9-byte unaligned i64 aggregate slots promote cleanly without stack loads.

function @sink_hit(%acc : ptr, %idx : i64, %p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %cur = load i64 %acc
    %tag = load u8 %p
    %tag64 = convert zext i64 u8 %tag
    %s1 = binary add i64 %cur, %idx
    %s2 = binary add i64 %s1, %tag64
    store i64 %s2, %acc
    return void
}

function @scan_rotated_body(%base : ptr, %end : ptr, %acc : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %empty = cmp eq ptr %base, %end
    branch %empty, ^done, ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^fast_latch: %inext, ^slow_latch: %inext]
    %p = phi ptr [^entry: %base, ^fast_latch: %pnext, ^slow_latch: %pnext]
    %tag = load u8 %p
    %is_zero = cmp eq u8 %tag, 0
    branch %is_zero, ^done, ^body
  block ^body:
    %inext = binary add nowrap i64 %i, 1
    %pnext = index u8 %p, 8
    %is_hit = cmp eq u8 %tag, 3
    branch %is_hit, ^slow_latch, ^fast_latch
  block ^slow_latch:
    call void @sink_hit(%acc, %i, %p)
    %more_s = cmp ne ptr %pnext, %end
    branch %more_s, ^loop, ^done
  block ^fast_latch:
    %more_f = cmp ne ptr %pnext, %end
    branch %more_f, ^loop, ^done
  block ^done:
    %res = phi i64 [^entry: 0, ^loop: %i, ^slow_latch: %inext, ^fast_latch: %inext]
    return i64 %res
}

function @find_nonnull_entry(%entries : ptr, %n : i64, %target_raw : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %target = copy nonnull ptr %target_raw
    %empty = cmp eq i64 %n, 0
    branch %empty, ^miss, ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^cont: %ni]
    %ep = index ptr %entries, %i
    %p = load ptr %ep
    %is_null = cmp eq ptr %p, 0
    branch %is_null, ^cont, ^check_eq
  block ^check_eq:
    %p_nn = copy nonnull ptr %p
    %eq = cmp eq ptr %p_nn, %target
    branch %eq, ^hit, ^cont
  block ^cont:
    %ni = binary add nowrap i64 %i, 1
    %more = cmp ult i64 %ni, %n
    branch %more, ^loop, ^miss
  block ^hit:
    return i64 %i
  block ^miss:
    return i64 -1
}

function @option_unaligned_word(%x : i64) -> i64 [no_inline=yes] {
  slot $opt : obj<9x1>
  block ^entry:
    %base = addr $opt
    store i64 0, %base
    %p1 = index u8 %base, 1
    store i64 %x, %p1
    %w0 = load i64 %base
    %tag = convert trunc u8 i64 %w0
    %bad = cmp ne u8 %tag, 0
    branch %bad, ^fail, ^ok
  block ^ok:
    %lo = binary ushr i64 %w0, 8
    %p8 = index u8 %base, 8
    %hi8 = load u8 %p8
    %hi64 = convert zext i64 u8 %hi8
    %hi = binary shl i64 %hi64, 56
    %val = binary or i64 %lo, %hi
    return i64 %val
  block ^fail:
    return i64 0
}

function @main() -> i32 {
  slot $buf : obj<40x8>
  slot $acc : obj<8x8>
  slot $ptrs : obj<32x8>
  slot $a : obj<8x8>
  slot $b : obj<8x8>
  block ^entry:
    %base = addr $buf
    %accp = addr $acc
    store i64 0, %accp
    %b0 = index u8 %base, 0
    store u8 1, %b0
    %b1 = index u8 %base, 8
    store u8 3, %b1
    %b2 = index u8 %base, 16
    store u8 3, %b2
    %b3 = index u8 %base, 24
    store u8 0, %b3
    %b4 = index u8 %base, 32
    store u8 3, %b4
    %end5 = index u8 %base, 40
    %r1 = call i64 @scan_rotated_body(%base, %end5, %accp)
    %acv = load i64 %accp
    %ok1a = cmp eq i64 %r1, 3
    %ok1b = cmp eq i64 %acv, 9
    %ok1 = binary and i64 %ok1a, %ok1b
    branch %ok1, ^test_ptr, ^fail
  block ^test_ptr:
    %arr = addr $ptrs
    %pa = addr $a
    %pb = addr $b
    %e0 = index ptr %arr, 0
    store ptr 0, %e0
    %e1 = index ptr %arr, 1
    store ptr %pa, %e1
    %e2 = index ptr %arr, 2
    store ptr 0, %e2
    %e3 = index ptr %arr, 3
    store ptr %pb, %e3
    %f1 = call i64 @find_nonnull_entry(%arr, 4, %pb)
    %f2 = call i64 @find_nonnull_entry(%arr, 4, %pa)
    %f3 = call i64 @find_nonnull_entry(%arr, 4, %accp)
    %ok2a = cmp eq i64 %f1, 3
    %ok2b = cmp eq i64 %f2, 1
    %ok2c = cmp eq i64 %f3, -1
    %ok2ab = binary and i64 %ok2a, %ok2b
    %ok2 = binary and i64 %ok2ab, %ok2c
    branch %ok2, ^test_opt, ^fail
  block ^test_opt:
    %in_val = binary or i64 81985529216486895, -9223372036854775808
    %got = call i64 @option_unaligned_word(%in_val)
    %ok3 = cmp eq i64 %got, %in_val
    branch %ok3, ^pass, ^fail
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
