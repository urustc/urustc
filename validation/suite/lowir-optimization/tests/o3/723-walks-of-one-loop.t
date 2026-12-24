# A loop copies %count pairs. %left counts down from %count and is tested,
# %from walks to %end, which is as many pairs away, and %at counts up from
# zero. Where %left is not zero, %from is not at %end and %at is below
# %count. The product fits because of the test in front.
function @copied(%first : ptr, %count : i64, %to : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %fits = cmp ule i64 %count, 1152921504606846975
    branch %fits, ^start, ^failed

  block ^start:
    %bytes = binary mul i64 %count, 16
    %end = index inbounds u8 %first, %bytes
    jump ^test

  block ^test:
    %from = phi ptr [^start: %first, ^next: %from_next]
    %left = phi i64 [^start: %count, ^next: %left_next]
    %at = phi i64 [^start: 0, ^next: %at_next]
    branch %left, ^more, ^done

  block ^more:
    %empty = cmp eq ptr %end, %from
    branch %empty, ^done, ^body

  block ^body:
    %outside = cmp uge i64 %at, %count
    branch %outside, ^failed, ^next

  block ^next:
    %value = load i64 %from
    %place = index i64 %to, %at
    store i64 %value, %place
    %from_next = index inbounds u8 %from, 16
    %left_next = binary sub i64 %left, 1
    %at_next = binary add i64 %at, 1
    jump ^test

  block ^done:
    return i64 %at

  block ^failed:
    return i64 -1
}

# Here the test of the loop looks at the pointer.
function @by_end(%first : ptr, %count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %end = index inbounds i64 %first, %count
    jump ^test

  block ^test:
    %from = phi ptr [^entry: %first, ^next: %from_next]
    %at = phi i64 [^entry: 0, ^next: %at_next]
    %sum = phi i64 [^entry: 0, ^next: %sum_next]
    %over = cmp eq ptr %from, %end
    branch %over, ^done, ^body

  block ^body:
    %inside = cmp ult i64 %at, %count
    branch %inside, ^next, ^failed

  block ^next:
    %value = load i64 %from
    %sum_next = binary add i64 %sum, %value
    %from_next = index inbounds i64 %from, 1
    %at_next = binary add i64 %at, 1
    jump ^test

  block ^done:
    return i64 %sum

  block ^failed:
    return i64 -1
}

# The pointer takes two numbers at a time and is at its end first.
function @two_at_a_time(%first : ptr, %count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %end = index inbounds i64 %first, %count
    jump ^test

  block ^test:
    %from = phi ptr [^entry: %first, ^next: %from_next]
    %left = phi i64 [^entry: %count, ^next: %left_next]
    branch %left, ^body, ^done

  block ^body:
    %empty = cmp eq ptr %from, %end
    branch %empty, ^done, ^next

  block ^next:
    %from_next = index inbounds i64 %from, 2
    %left_next = binary sub i64 %left, 1
    jump ^test

  block ^done:
    return i64 %left
}

# Nothing says that the product fits. For a count of 2^61 it is zero, and the
# pointer starts at its end.
function @product_wraps(%first : ptr, %count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %bytes = binary mul i64 %count, 24
    %end = index inbounds u8 %first, %bytes
    jump ^test

  block ^test:
    %from = phi ptr [^entry: %first, ^next: %from_next]
    %left = phi i64 [^entry: %count, ^next: %left_next]
    branch %left, ^body, ^done

  block ^body:
    %empty = cmp eq ptr %from, %end
    branch %empty, ^done, ^next

  block ^next:
    %from_next = index inbounds u8 %from, 24
    %left_next = binary sub i64 %left, 1
    jump ^test

  block ^done:
    return i64 %left
}

# The limit is another one in every round, so %at can step over it.
function @limit_moves(%cell : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^test

  block ^test:
    %at = phi i64 [^entry: 0, ^next: %at_next]
    %limit = load i64 %cell
    %going = cmp ne i64 %at, %limit
    branch %going, ^body, ^done

  block ^body:
    %above = cmp ugt i64 %at, %limit
    branch %above, ^passed, ^next

  block ^next:
    %less = binary sub i64 %limit, 2
    store i64 %less, %cell
    %at_next = binary add i64 %at, 1
    jump ^test

  block ^done:
    return i64 %at

  block ^passed:
    return i64 -1
}

global @pairs : obj<48x8> [binding=internal] = {
  i64 5
  i64 1
  i64 6
  i64 2
  i64 7
  i64 3
}

global @room : obj<32x8> [binding=internal] = {
  zero 32
}

function @main() -> i32 [role=entry] {
  slot $limit : i64
  block ^entry:
    %pairs = addr @pairs
    %room = addr @room
    %limit = addr $limit
    store i64 4, $limit
    %c0 = call i64 @copied(%pairs, 0, %room)
    %c3 = call i64 @copied(%pairs, 3, %room)
    %third_at = index i64 %room, 2
    %third = load i64 %third_at
    %fourth_at = index i64 %room, 3
    %fourth = load i64 %fourth_at
    %e4 = call i64 @by_end(%pairs, 4)
    %t2 = call i64 @two_at_a_time(%pairs, 2)
    %w2 = call i64 @product_wraps(%pairs, 2)
    %wide = call i64 @product_wraps(%pairs, 2305843009213693952)
    %l4 = call i64 @limit_moves(%limit)
    %a0 = cmp eq i64 %c0, 0
    %a1 = cmp eq i64 %c3, 3
    %a2 = cmp eq i64 %third, 7
    %a3 = cmp eq i64 %fourth, 0
    %a4 = cmp eq i64 %e4, 14
    %a5 = cmp eq i64 %t2, 1
    %a6 = cmp eq i64 %w2, 0
    %a7 = cmp eq i64 %wide, 2305843009213693952
    %a8 = cmp eq i64 %l4, -1
    %b0 = binary and i1 %a0, %a1
    %b1 = binary and i1 %a2, %a3
    %b2 = binary and i1 %a4, %a5
    %b3 = binary and i1 %a6, %a7
    %c0b = binary and i1 %b0, %b1
    %c1b = binary and i1 %b2, %b3
    %d0 = binary and i1 %c0b, %c1b
    %good = binary and i1 %d0, %a8
    branch %good, ^good, ^bad

  block ^good:
    return i32 0

  block ^bad:
    return i32 1
}
