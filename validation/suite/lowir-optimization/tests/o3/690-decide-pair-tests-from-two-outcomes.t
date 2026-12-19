# Batch 103: two branch outcomes about one pair of values decide a third
# test of the pair (not below and not equal is above), and two joined
# tests of one pair become a single compare (below or equal).

function @order(%value : u32, %key : u32) -> i32 [no_inline=yes] {
  block ^entry:
    %less = cmp ult u32 %value, %key
    branch %less, ^below, ^not_less

  block ^not_less:
    %equal = cmp eq u32 %key, %value
    branch %equal, ^same, ^rest

  block ^rest:
    %above = cmp ugt u32 %value, %key
    branch %above, ^over, ^never

  block ^below:
    return i32 1

  block ^same:
    return i32 2

  block ^over:
    return i32 3

  block ^never:
    return i32 4
}

function @signed_order(%value : i32, %key : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %more = cmp gt i32 %value, %key
    branch %more, ^over, ^not_more

  block ^not_more:
    %differ = cmp ne i32 %value, %key
    branch %differ, ^rest, ^same

  block ^rest:
    %less = cmp lt i32 %value, %key
    branch %less, ^below, ^never

  block ^below:
    return i32 1

  block ^same:
    return i32 2

  block ^over:
    return i32 3

  block ^never:
    return i32 4
}

function @mixed(%value : u32, %key : u32) -> i32 [no_inline=yes] {
  block ^entry:
    %less = cmp ult u32 %value, %key
    branch %less, ^below, ^not_less

  block ^not_less:
    %equal = cmp eq u32 %key, %value
    branch %equal, ^same, ^rest

  block ^rest:
    %above = cmp gt u32 %value, %key
    branch %above, ^over, ^other

  block ^below:
    return i32 1

  block ^same:
    return i32 2

  block ^over:
    return i32 3

  block ^other:
    return i32 5
}

function @search(%base : ptr, %count : i64, %key : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %more = cmp ugt i64 %count, 1
    branch %more, ^loop, ^done

  block ^loop:
    %size = phi i64 [^entry: %count, ^next: %rest]
    %low = phi i64 [^entry: 0, ^next: %pick]
    %half = binary udiv i64 %size, 2
    %mid = binary add i64 %half, %low
    %at = index u32 %base, %mid
    %value = load u32 %at
    %less = cmp ult u32 %value, %key
    branch %less, ^take, ^not_less

  block ^not_less:
    %equal = cmp eq u32 %key, %value
    branch %equal, ^take, ^greater

  block ^greater:
    %above = cmp ugt u32 %value, %key
    branch %above, ^keep, ^take

  block ^keep:
    jump ^next

  block ^take:
    jump ^next

  block ^next:
    %pick = phi i64 [^keep: %low, ^take: %mid]
    %rest = binary sub i64 %size, %half
    %again = cmp ugt i64 %rest, 1
    branch %again, ^loop, ^done

  block ^done:
    %result = phi i64 [^entry: 0, ^next: %pick]
    return i64 %result
}
