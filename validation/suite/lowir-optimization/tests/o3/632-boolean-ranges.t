# The two alphabetic ranges differ by one bit throughout. Keep the
# separate digit range and the single underscore in the result.
function @name(%x : u8) -> i1 [no_inline=yes] {
  block ^entry:
    %l0 = cmp uge u8 %x, 48
    %h0 = cmp ule u8 %x, 57
    %a0 = convert trunc i1 i64 %l0
    %b0 = convert trunc i1 i64 %h0
    %d = binary and i1 %a0, %b0
    %digit = select i1 %d, 1, 0
    %l1 = cmp uge u8 %x, 65
    %h1 = cmp ule u8 %x, 90
    %a1 = convert trunc i1 i64 %l1
    %b1 = convert trunc i1 i64 %h1
    %u = binary and i1 %a1, %b1
    %upper = select i1 %u, 1, 0
    %first = binary or i1 %digit, %upper
    %l2 = cmp uge u8 %x, 97
    %h2 = cmp ule u8 %x, 122
    %a2 = convert trunc i1 i64 %l2
    %b2 = convert trunc i1 i64 %h2
    %l = binary and i1 %a2, %b2
    %lower = select i1 %l, 1, 0
    %any = binary or i1 %first, %lower
    %eq = cmp eq u8 %x, 95
    %other = convert trunc i1 i64 %eq
    %ok = select i1 %any, %any, %other
    return i1 %ok
}

# Signed bounds in reverse order. The interval contains zero.
function @window(%x : i32) -> i1 [no_inline=yes] {
  block ^entry:
    %hi = cmp le i32 %x, 42
    %lo = cmp gt i32 %x, -24
    %h = convert trunc i1 i64 %hi
    %l = convert trunc i1 i64 %lo
    %both = binary and i1 %h, %l
    %result = select i1 %both, 1, 0
    return i1 %result
}

# The starts 6 and 14 differ by one bit, but the ends 9 and 17 do not.
function @cross(%x : u8) -> i1 [no_inline=yes] {
  block ^entry:
    %p = binary sub u8 %x, 6
    %q = binary sub u8 %x, 14
    %u = cmp ule u8 %p, 3
    %v = cmp ule u8 %q, 3
    %a = convert trunc i1 i64 %u
    %b = convert trunc i1 i64 %v
    %either = binary or i1 %a, %b
    return i1 %either
}

# A nonzero wider condition need not have its low bit set.
function @wide(%x : i64) -> i1 [no_inline=yes] {
  block ^entry:
    %ok = select i1 %x, 1, 0
    return i1 %ok
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %even = call i1 @wide(2)
    %small = call i1 @window(-2147483648)
    %large = call i1 @window(2147483647)
    %bad = binary or i1 %small, %large
    %none = cmp eq i1 %bad, 0
    %yes = cmp eq i1 %even, 1
    %ok = binary and i64 %none, %yes
    branch %ok, ^loop, ^fail
  block ^loop:
    %i = phi i32 [^entry: 0, ^step: %next]
    %x = convert trunc u8 i32 %i
    %s = binary sub i32 %i, 128
    %n = call i1 @name(%x)
    %w = call i1 @window(%s)
    %c = call i1 @cross(%x)
    %upper = binary and u8 %x, 223
    %letter = binary sub u8 %upper, 65
    %digit = binary sub u8 %x, 48
    %a = cmp ult u8 %letter, 26
    %b = cmp ult u8 %digit, 10
    %d = cmp eq u8 %x, 95
    %ab = binary or i64 %a, %b
    %abc = binary or i64 %ab, %d
    %expect_n = convert trunc i1 i64 %abc
    %diff = binary sub i32 %i, 105
    %in = cmp ult i32 %diff, 66
    %expect_w = convert trunc i1 i64 %in
    %base = binary sub u8 %x, 6
    %clear = binary and u8 %base, 247
    %near = cmp ult u8 %clear, 4
    %expect_c = convert trunc i1 i64 %near
    %one = cmp eq i1 %n, %expect_n
    %two = cmp eq i1 %w, %expect_w
    %three = cmp eq i1 %c, %expect_c
    %pair = binary and i64 %one, %two
    %all = binary and i64 %pair, %three
    branch %all, ^step, ^fail
  block ^step:
    %next = binary add i32 %i, 1
    %more = cmp ult i32 %next, 256
    branch %more, ^loop, ^pass
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
