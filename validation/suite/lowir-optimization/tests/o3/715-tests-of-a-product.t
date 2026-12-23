# An allocation for %count records of 24 bytes tests that the size fits in 64
# bits, by the high half of the product, and that it is at most 2^63 - 8. Both
# are tests of the count, and the second leaves nothing for the first to do.

function @size(%count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %wide = convert zext i128 i64 %count
    %product = binary mul i128 %wide, 24
    %above = binary ushr i128 %product, 64
    %high = convert trunc i64 i128 %above
    %low = binary mul i64 %count, 24
    branch unlikely %high, ^failed, ^narrow

  block ^narrow:
    %large = cmp ugt i64 %low, 9223372036854775800
    branch %large, ^failed, ^fits

  block ^fits:
    %none = cmp eq i64 %low, 0
    branch %none, ^empty, ^some

  block ^empty:
    return i64 1

  block ^some:
    return i64 %low

  block ^failed:
    return i64 -1
}

# Each test says which one failed, so both stay.
function @which(%count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %first = cmp ugt i64 %count, 1000
    branch %first, ^failed, ^second

  block ^second:
    %large = cmp ugt i64 %count, 10
    branch %large, ^failed, ^fits

  block ^fits:
    return i64 %count

  block ^failed:
    %which = phi i64 [^entry: -1, ^second: -2]
    return i64 %which
}

# Without the first test the product may wrap, and says nothing of the count.
function @wrapped(%count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %low = binary mul i64 %count, 24
    %large = cmp ugt i64 %low, 9223372036854775800
    branch %large, ^failed, ^fits

  block ^fits:
    return i64 %low

  block ^failed:
    return i64 -1
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %s0 = call i64 @size(0)
    %s1 = call i64 @size(3)
    %s2 = call i64 @size(384307168202282325)
    %s3 = call i64 @size(384307168202282326)
    %s4 = call i64 @size(768614336404564651)
    %s5 = call i64 @size(-1)
    %a0 = cmp eq i64 %s0, 1
    %a1 = cmp eq i64 %s1, 72
    %a2 = cmp eq i64 %s2, 9223372036854775800
    %a3 = cmp eq i64 %s3, -1
    %a4 = cmp eq i64 %s4, -1
    %a5 = cmp eq i64 %s5, -1
    %b0 = binary and i1 %a0, %a1
    %b1 = binary and i1 %a2, %a3
    %b2 = binary and i1 %a4, %a5
    %b3 = binary and i1 %b0, %b1
    %sizes = binary and i1 %b2, %b3
    branch %sizes, ^others, ^bad

  block ^others:
    %w0 = call i64 @which(1001)
    %w1 = call i64 @which(1000)
    %w2 = call i64 @which(10)
    %w3 = call i64 @wrapped(768614336404564651)
    %w4 = call i64 @wrapped(768614336404564650)
    %c0 = cmp eq i64 %w0, -1
    %c1 = cmp eq i64 %w1, -2
    %c2 = cmp eq i64 %w2, 10
    %c3 = cmp eq i64 %w3, 8
    %c4 = cmp eq i64 %w4, -1
    %d0 = binary and i1 %c0, %c1
    %d1 = binary and i1 %c2, %c3
    %d2 = binary and i1 %d0, %d1
    %rest = binary and i1 %d2, %c4
    branch %rest, ^good, ^bad

  block ^good:
    return i32 0

  block ^bad:
    return i32 1
}
