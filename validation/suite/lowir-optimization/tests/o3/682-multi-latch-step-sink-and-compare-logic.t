# Multi-latch induction steps sink out of the loop header into continuation
# latches, boolean/i64 comparison OR/AND identities fold to single compares,
# and dynamic object-array adjacent 32-bit loads merge into a 64-bit word test.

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

function @scan_multi_latch(%base : ptr, %end : ptr, %acc : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %empty = cmp eq ptr %base, %end
    branch %empty, ^done, ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^fast_latch: %inext, ^slow_latch: %inext]
    %p = phi ptr [^entry: %base, ^fast_latch: %pnext, ^slow_latch: %pnext]
    %inext = binary add i64 %i, 1
    %pnext = index u8 %p, 8
    %tag = load u8 %p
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
    %res = phi i64 [^entry: 0, ^slow_latch: %inext, ^fast_latch: %inext]
    return i64 %res
}

function @cmp_or_and_fold(%a : u32, %b : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %lt = cmp ult u32 %a, %b
    %lt1 = convert trunc i1 i64 %lt
    %eq = cmp eq u32 %b, %a
    %eq1 = convert trunc i1 i64 %eq
    %le1 = binary or i1 %lt1, %eq1
    %le = convert zext i64 i1 %le1
    %gt = cmp ugt u32 %a, %b
    %ne = binary or i64 %lt, %gt
    %le_raw = cmp ule u32 %a, %b
    %ne_rev = cmp ne u32 %b, %a
    %lt_and = binary and i64 %le_raw, %ne_rev
    %ge_raw = cmp uge u32 %a, %b
    %eq_and = binary and i64 %le_raw, %ge_raw
    %s1 = binary shl i64 %le, 0
    %s2 = binary shl i64 %ne, 1
    %s3 = binary shl i64 %lt_and, 2
    %s4 = binary shl i64 %eq_and, 3
    %t1 = binary add i64 %s1, %s2
    %t2 = binary add i64 %s3, %s4
    %sum = binary add i64 %t1, %t2
    return i64 %sum
}

function @array_elem_packed_eq(%arr : ptr, %idx : i64, %key : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %elem = index obj<40x8> %arr, %idx
    %m0 = load u32 %elem
    %k0 = convert trunc u32 i64 %key
    %c0 = cmp eq u32 %m0, %k0
    branch %c0, ^hi, ^no
  block ^hi:
    %p4 = index u8 %elem, 4
    %m1 = load u32 %p4
    %ks = binary ushr i64 %key, 32
    %k1 = convert trunc u32 i64 %ks
    %c1 = cmp eq u32 %m1, %k1
    branch %c1, ^yes, ^no
  block ^yes:
    return i64 1
  block ^no:
    return i64 0
}

function @main() -> i32 {
  slot $buf : obj<40x8>
  slot $arr : obj<120x8>
  slot $acc : obj<8x8>
  block ^entry:
    %base = addr $buf
    %accp = addr $acc
    store i64 0, %accp
    %end0 = index u8 %base, 0
    %r0 = call i64 @scan_multi_latch(%base, %end0, %accp)
    %ok0 = cmp eq i64 %r0, 0
    branch %ok0, ^init_buf, ^fail
  block ^init_buf:
    %b0 = index u8 %base, 0
    store u8 1, %b0
    %b1 = index u8 %base, 8
    store u8 3, %b1
    %b2 = index u8 %base, 16
    store u8 2, %b2
    %b3 = index u8 %base, 24
    store u8 3, %b3
    %b4 = index u8 %base, 32
    store u8 9, %b4
    %end5 = index u8 %base, 40
    %r5 = call i64 @scan_multi_latch(%base, %end5, %accp)
    %acv = load i64 %accp
    %ok1a = cmp eq i64 %r5, 5
    %ok1b = cmp eq i64 %acv, 10
    %ok1 = binary and i64 %ok1a, %ok1b
    %c1 = cmp ne i64 %ok1, 0
    branch %c1, ^test_cmp, ^fail
  block ^test_cmp:
    %clt = call i64 @cmp_or_and_fold(4, 9)
    %ceq = call i64 @cmp_or_and_fold(7, 7)
    %cgt = call i64 @cmp_or_and_fold(12, 5)
    %ok2a = cmp eq i64 %clt, 7
    %ok2b = cmp eq i64 %ceq, 9
    %ok2c = cmp eq i64 %cgt, 2
    %ok2ab = binary and i64 %ok2a, %ok2b
    %ok2 = binary and i64 %ok2ab, %ok2c
    %c2 = cmp ne i64 %ok2, 0
    branch %c2, ^test_arr, ^fail
  block ^test_arr:
    %ap = addr $arr
    %e1 = index obj<40x8> %ap, 1
    store u32 305419896, %e1
    %e1_4 = index u8 %e1, 4
    store u32 2596069104, %e1_4
    %e2 = index obj<40x8> %ap, 2
    store u32 305419896, %e2
    %e2_4 = index u8 %e2, 4
    store u32 1111111, %e2_4
    %hi_key = binary shl i64 2596069104, 32
    %key = binary or i64 %hi_key, 305419896
    %m_hit = call i64 @array_elem_packed_eq(%ap, 1, %key)
    %m_miss = call i64 @array_elem_packed_eq(%ap, 2, %key)
    %ok3a = cmp eq i64 %m_hit, 1
    %ok3b = cmp eq i64 %m_miss, 0
    %ok3 = binary and i64 %ok3a, %ok3b
    %c3 = cmp ne i64 %ok3, 0
    branch %c3, ^pass, ^fail
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
