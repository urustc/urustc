function @slice_pair_inline(%p0 : ptr, %p1 : i64) -> i128 [binding=internal] {
  slot $s0 : obj<16x8>
  slot $s1 : obj<16x8>
  block ^entry:
    %nn = copy nonnull ptr %p0
    store ptr %nn, $s0
    %a0 = addr $s0
    %hi0 = index u8 %a0, 8
    store i64 %p1, %hi0
    %a1 = addr $s1
    copyobj 16x8 %a0, %a1
    %res = load i128 $s1
    return i128 %res
}

function @call_slice_pair(%p0 : ptr, %p1 : i64) -> i64 [no_inline=yes] {
  slot $r0 : obj<16x8>
  slot $r1 : obj<16x8>
  slot $r2 : obj<16x8>
  block ^entry:
    %w0 = call i128 @slice_pair_inline(%p0, %p1)
    store i128 %w0, $r0
    %ptr0 = load ptr $r0
    %a0 = addr $r0
    %hi0 = index u8 %a0, 8
    %len0 = load i64 %hi0
    %n0 = cmp eq ptr %ptr0, nullptr
    branch %n0, ^bad, ^ok0
  block ^ok0:
    %v0 = load i64 %ptr0
    %s1 = binary add i64 %v0, %len0
    %w1 = call i128 @slice_pair_inline(%p0, %s1)
    store i128 %w1, $r1
    %ptr1 = load ptr $r1
    %a1 = addr $r1
    %hi1 = index u8 %a1, 8
    %len1 = load i64 %hi1
    %n1 = cmp eq ptr %ptr1, nullptr
    branch %n1, ^bad, ^ok1
  block ^ok1:
    %v1 = load i64 %ptr1
    %s2 = binary add i64 %v1, %len1
    %w2 = call i128 @slice_pair_inline(%p0, %s2)
    store i128 %w2, $r2
    %ptr2 = load ptr $r2
    %a2 = addr $r2
    %hi2 = index u8 %a2, 8
    %len2 = load i64 %hi2
    %v2 = load i64 %ptr2
    %out = binary add i64 %v2, %len2
    return i64 %out
  block ^bad:
    return i64 -1
}

function @repack_passthrough(%p0 : i128) -> i128 [no_inline=yes] {
  slot $s0 : obj<16x8>
  slot $s1 : obj<16x8>
  block ^entry:
    store i128 %p0, $s0
    %lo = load ptr $s0
    %a0 = addr $s0
    %hi0 = index u8 %a0, 8
    %hi = load i64 %hi0
    store ptr %lo, $s1
    %a1 = addr $s1
    %hi1 = index u8 %a1, 8
    store i64 %hi, %hi1
    %out = load i128 $s1
    return i128 %out
}

function @select_wide_inline(%c : i1, %a : i128, %b : i128) -> i128 [binding=internal] {
  block ^entry:
    branch %c, ^left, ^right
  block ^left:
    return i128 %a
  block ^right:
    return i128 %b
}

function @call_select_wide(%c0 : i1, %c1 : i1, %a : i128, %b : i128) -> i64 [no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    %x = call i128 @select_wide_inline(%c0, %a, %b)
    %y = call i128 @select_wide_inline(%c1, %x, %a)
    %z = call i128 @select_wide_inline(%c0, %y, %b)
    store i128 %z, $s
    %lo = load i64 $s
    %as = addr $s
    %hp = index u8 %as, 8
    %hi = load i64 %hp
    %sum = binary add i64 %lo, %hi
    return i64 %sum
}

function @volatile_wide_kept(%v : i128) -> i64 [no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    store volatile i128 %v, $s
    %a = addr $s
    %hi = index u8 %a, 8
    %lo = load volatile i64 $s
    %up = load volatile i64 %hi
    %sum = binary add i64 %lo, %up
    return i64 %sum
}

function @main() -> i32 [role=entry] {
  slot $cell : i64
  slot $pair : obj<16x8>
  block ^entry:
    store i64 10, $cell
    %cp = addr $cell
    %r0 = call i64 @call_slice_pair(%cp, 5)
    %b0 = cmp ne i64 %r0, 35
    branch %b0, ^fail, ^c1
  block ^c1:
    store i64 17, $pair
    %ap = addr $pair
    %hp = index u8 %ap, 8
    store i64 25, %hp
    %w = load i128 $pair
    %w2 = call i128 @repack_passthrough(%w)
    store i128 %w2, $pair
    %l2 = load i64 $pair
    %h2 = load i64 %hp
    %s2 = binary add i64 %l2, %h2
    %b1 = cmp ne i64 %s2, 42
    branch %b1, ^fail, ^c2
  block ^c2:
    %lo_b = convert zext i128 i64 100
    %hi_b = convert zext i128 i64 200
    %hi_bs = binary shl i128 %hi_b, 64
    %wb = binary or i128 %lo_b, %hi_bs
    %s3 = call i64 @call_select_wide(1, 0, %w, %wb)
    %b2 = cmp ne i64 %s3, 42
    branch %b2, ^fail, ^c3
  block ^c3:
    %s4 = call i64 @call_select_wide(0, 1, %w, %wb)
    %b3 = cmp ne i64 %s4, 300
    branch %b3, ^fail, ^c4
  block ^c4:
    %s5 = call i64 @volatile_wide_kept(%wb)
    %b4 = cmp ne i64 %s5, 300
    branch %b4, ^fail, ^ok
  block ^ok:
    return i32 0
  block ^fail:
    return i32 1
}
