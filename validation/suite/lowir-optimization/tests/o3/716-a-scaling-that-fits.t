# The length of an array comes back from its two ends, and a test of its size
# in bytes is one of its length.

function @length(%first : ptr, %count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %bytes = binary mul nowrap i64 %count, 24
    %end = index inbounds u8 %first, %bytes
    %distance = binary sub ptr %end, %first
    %length = binary div exact i64 %distance, 24
    return i64 %length
}

function @words(%first : ptr, %count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %bytes = binary mul nowrap i64 %count, 24
    %end = index inbounds u8 %first, %bytes
    %distance = binary sub ptr %end, %first
    %words = binary shr exact i64 %distance, 3
    return i64 %words
}

function @is_empty(%count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %bytes = binary mul nowrap i64 %count, 24
    %none = cmp eq i64 %bytes, 0
    return i64 %none
}

# The product may wrap: 2^61 times 8 is zero.
function @wraps(%count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %bytes = binary mul i64 %count, 8
    %none = cmp eq i64 %bytes, 0
    return i64 %none
}

# 24 is no multiple of 16.
function @pairs(%count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %bytes = binary mul nowrap i64 %count, 24
    %pairs = binary shr i64 %bytes, 4
    return i64 %pairs
}

global @array : obj<240x8> [storage=readonly, binding=internal] = {
  zero 240
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %array = addr @array
    %l0 = call i64 @length(%array, 10)
    %l1 = call i64 @length(%array, 0)
    %w = call i64 @words(%array, 7)
    %e0 = call i64 @is_empty(0)
    %e1 = call i64 @is_empty(-1)
    %z = call i64 @wraps(2305843009213693952)
    %p = call i64 @pairs(3)
    %a0 = cmp eq i64 %l0, 10
    %a1 = cmp eq i64 %l1, 0
    %a2 = cmp eq i64 %w, 21
    %a3 = cmp eq i64 %e0, 1
    %a4 = cmp eq i64 %e1, 0
    %a5 = cmp eq i64 %z, 1
    %a6 = cmp eq i64 %p, 4
    %b0 = binary and i1 %a0, %a1
    %b1 = binary and i1 %a2, %a3
    %b2 = binary and i1 %a4, %a5
    %b3 = binary and i1 %b0, %b1
    %b4 = binary and i1 %b2, %a6
    %good = binary and i1 %b3, %b4
    branch %good, ^good, ^bad

  block ^good:
    return i32 0

  block ^bad:
    return i32 1
}
