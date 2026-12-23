# %at counts up from zero while %left counts down from %count, and the loop
# goes on while %left is not zero. Then %at is less than %count in the body.

function @filled(%to : ptr, %count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^test

  block ^test:
    %at = phi i64 [^entry: 0, ^next: %at_next]
    %left = phi i64 [^entry: %count, ^next: %left_next]
    branch %left, ^body, ^done

  block ^body:
    %outside = cmp uge i64 %at, %count
    branch %outside, ^failed, ^next

  block ^next:
    %place = index u8 %to, %at
    store u8 7, %place
    %at_next = binary add i64 %at, 1
    %left_next = binary sub i64 %left, 1
    jump ^test

  block ^done:
    return i64 %at

  block ^failed:
    return i64 -1
}

# The same counters with the loop's test the other way around.
function @below(%count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^test

  block ^test:
    %left = phi i64 [^entry: %count, ^next: %left_next]
    %at = phi i64 [^entry: 0, ^next: %at_next]
    %sum = phi i64 [^entry: 0, ^next: %sum_next]
    %none = cmp eq i64 %left, 0
    branch %none, ^done, ^next

  block ^next:
    %inside = cmp ugt i64 %count, %at
    %one = convert zext i64 i1 %inside
    %sum_next = binary add i64 %sum, %one
    %left_next = binary add i64 %left, -1
    %at_next = binary add i64 %at, 1
    jump ^test

  block ^done:
    return i64 %sum
}

# Here %left goes down by two, passes zero for an odd %count, and %at reaches
# the end first.
function @by_two(%count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^test

  block ^test:
    %at = phi i64 [^entry: 0, ^next: %at_next]
    %left = phi i64 [^entry: %count, ^next: %left_next]
    branch %left, ^body, ^done

  block ^body:
    %outside = cmp uge i64 %at, %count
    branch %outside, ^failed, ^next

  block ^next:
    %at_next = binary add i64 %at, 1
    %left_next = binary sub i64 %left, 2
    jump ^test

  block ^done:
    return i64 %at

  block ^failed:
    return i64 -1
}

# The test of %left comes after the step, so the first round runs with none
# left.
function @tested_late(%count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^body

  block ^body:
    %at = phi i64 [^entry: 0, ^next: %at_next]
    %left = phi i64 [^entry: %count, ^next: %left_next]
    %outside = cmp uge i64 %at, %count
    branch %outside, ^failed, ^next

  block ^next:
    %at_next = binary add i64 %at, 1
    %left_next = binary sub i64 %left, 1
    branch %left_next, ^body, ^done

  block ^done:
    return i64 %at_next

  block ^failed:
    return i64 -1
}

# Zero left does not end this loop. %left wraps in the round after, where %at
# is one more than %count.
function @goes_on(%count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^test

  block ^test:
    %at = phi i64 [^entry: 0, ^next: %at_next]
    %left = phi i64 [^entry: %count, ^next: %left_next]
    branch %left, ^body, ^next

  block ^body:
    %outside = cmp uge i64 %at, %count
    branch %outside, ^done, ^next

  block ^next:
    %at_next = binary add i64 %at, 1
    %left_next = binary sub i64 %left, 1
    jump ^test

  block ^done:
    return i64 %at
}

global @bytes : obj<8x1> [binding=internal] = {
  zero 8
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %bytes = addr @bytes
    %f0 = call i64 @filled(%bytes, 0)
    %f5 = call i64 @filled(%bytes, 5)
    %fifth_at = index u8 %bytes, 4
    %fifth = load u8 %fifth_at
    %sixth_at = index u8 %bytes, 5
    %sixth = load u8 %sixth_at
    %t4 = call i64 @by_two(4)
    %t3 = call i64 @by_two(3)
    %l0 = call i64 @tested_late(0)
    %l3 = call i64 @tested_late(3)
    %g2 = call i64 @goes_on(2)
    %b6 = call i64 @below(6)
    %a0 = cmp eq i64 %f0, 0
    %a1 = cmp eq i64 %f5, 5
    %a2 = cmp eq u8 %fifth, 7
    %a3 = cmp eq u8 %sixth, 0
    %a4 = cmp eq i64 %t4, 2
    %a5 = cmp eq i64 %t3, -1
    %a6 = cmp eq i64 %l0, -1
    %a7 = cmp eq i64 %l3, 3
    %a8 = cmp eq i64 %g2, 3
    %a9 = cmp eq i64 %b6, 6
    %b0 = binary and i1 %a0, %a1
    %b1 = binary and i1 %a2, %a3
    %b2 = binary and i1 %a4, %a5
    %b3 = binary and i1 %a6, %a7
    %c0 = binary and i1 %b0, %b1
    %c1 = binary and i1 %b2, %b3
    %c2 = binary and i1 %c0, %c1
    %c3 = binary and i1 %a8, %a9
    %good = binary and i1 %c2, %c3
    branch %good, ^good, ^bad

  block ^good:
    return i32 0

  block ^bad:
    return i32 1
}
