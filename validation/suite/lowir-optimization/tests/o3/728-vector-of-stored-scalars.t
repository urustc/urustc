# A program writes the lanes of an array one by one and loads the array as a
# vector. The load would wait for all the stores before it.

# Two lanes of eight bytes; their sum.
function @pair(%a : i64, %b : i64) -> i64 [no_inline=yes] {
  slot $lanes : obj<16x16>

  block ^entry:
    %low = addr $lanes
    %high = index i8 %low, 8
    store i64 %b, %high
    store i64 %a, %low
    %both = load v128 %low
    %twice = vector paddq %both, %both
    %swapped = vector pshufd %twice, 78
    %sums = vector paddq %twice, %swapped
    %sum = vector toi64 %sums
    return i64 %sum
}

# Four floats, stored in no order; the sum of their squares.
function @squares(%a : f32, %b : f32, %c : f32, %d : f32) -> f32 [no_inline=yes] {
  slot $lanes : obj<16x4>

  block ^entry:
    %first = addr $lanes
    %second = index f32 %first, 1
    %third = index f32 %first, 2
    %fourth = index f32 %first, 3
    store f32 %d, %fourth
    store f32 %b, %second
    store f32 %a, %first
    store f32 %c, %third
    %all = load v128 %first
    %squared = vector mulps %all, %all
    %upper = vector movhlps %squared, %squared
    %pairs = vector addps %squared, %upper
    %odd = vector pshufd %pairs, 1
    %sum = vector addss %pairs, %odd
    %result = vector tof32 %sum
    return f32 %result
}

# The lanes are known: one constant.
function @reversed(%words : ptr) -> i32 [no_inline=yes] {
  slot $picks : obj<16x4>

  block ^entry:
    %first = addr $picks
    %second = index i32 %first, 1
    %half = index i64 %first, 1
    store u32 1000, %first
    store i32 -7, %second
    store i64 42949672980, %half
    %weights = load v128 %first
    %values = load v128 %words
    %sums = vector paddd %weights, %values
    %last = vector pshufd %sums, 3
    %high = vector toi32 %last
    %next = vector pshufd %sums, 1
    %low = vector toi32 %next
    %result = binary mul i32 %high, %low
    return i32 %result
}

# One lane is written again: the last value counts.
function @again(%a : i64, %b : i64, %c : u32) -> i64 [no_inline=yes] {
  slot $lanes : obj<16x16>

  block ^entry:
    %low = addr $lanes
    %high = index i8 %low, 8
    %odd = index i8 %low, 4
    store i64 %a, %low
    store i64 %b, %high
    store u32 %c, %odd
    %both = load v128 %low
    %swapped = vector pshufd %both, 78
    %sums = vector paddq %both, %swapped
    %sum = vector toi64 %sums
    return i64 %sum
}

# The callee can write the lanes, so the vector is what memory holds.
function @seen(%a : i64, %b : i64) -> i64 [no_inline=yes] {
  slot $lanes : obj<16x16>

  block ^entry:
    %low = addr $lanes
    %high = index i8 %low, 8
    store i64 %a, %low
    store i64 %b, %high
    call void @negated(%low)
    %both = load v128 %low
    %swapped = vector pshufd %both, 78
    %sums = vector paddq %both, %swapped
    %sum = vector toi64 %sums
    return i64 %sum
}

function @negated(%lanes : ptr) -> void [no_inline=yes] {
  block ^entry:
    %a = load i64 %lanes
    %b = binary sub i64 0, %a
    store i64 %b, %lanes
    return void
}

global @words : obj<16x4> [binding=internal] = {
  i32 1
  i32 2
  i32 3
  i32 4
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %words = addr @words
    %pair = call i64 @pair(5000000000, -7)
    %squares = call f32 @squares(1.0, -2.0, 3.0, 0.5)
    %reversed = call i32 @reversed(%words)
    %again = call i64 @again(-1, 1, 2)
    %seen = call i64 @seen(3, 10)
    %a0 = cmp eq i64 %pair, 9999999986
    %a1 = cmp eq f32 %squares, 14.25
    %a2 = cmp eq i32 %reversed, -70
    %a3 = cmp eq i64 %again, 12884901888
    %a4 = cmp eq i64 %seen, 7
    %b0 = binary and i1 %a0, %a1
    %b1 = binary and i1 %a2, %a3
    %c0 = binary and i1 %b0, %b1
    %good = binary and i1 %c0, %a4
    branch %good, ^good, ^bad

  block ^good:
    return i32 0

  block ^bad:
    return i32 1
}
