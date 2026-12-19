# Option<Ordering> uses -2 for None. A strict integer comparison
# always returns Some, including when the two inputs are equal.
function @missing(%a : i32, %b : i32) -> i64 [no_inline=yes] {
  block ^entry:
    %lt = cmp lt i32 %a, %b
    %gt = cmp gt i32 %a, %b
    %order = binary sub i64 %gt, %lt
    %tag = convert trunc i8 i64 %order
    %none = cmp eq i8 %tag, -2
    return i64 %none
}

# Check the sign via an unsigned byte comparison. The strict
# comparisons have opposite operand order and separate literals.
function @edition(%x : u8) -> i64 [no_inline=yes] {
  block ^entry:
    %lt = cmp ult u8 %x, 2
    %gt = cmp ult u8 2, %x
    %order = binary sub i64 %gt, %lt
    %tag = convert trunc i8 i64 %order
    %modern = cmp ult i8 %tag, -128
    return i64 %modern
}

function @earlier(%a : i32, %b : i32) -> i64 [no_inline=yes] {
  block ^entry:
    %lt = cmp lt i32 %a, %b
    %gt = cmp lt i32 %b, %a
    %order = binary sub i64 %gt, %lt
    %tag = convert trunc i8 i64 %order
    %before = cmp eq i8 %tag, -1
    return i64 %before
}

# The tag itself is still observable, even when the test simplifies.
function @save(%a : i32, %b : i32, %p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %lt = cmp lt i32 %a, %b
    %gt = cmp gt i32 %a, %b
    %order = binary sub i64 %gt, %lt
    %tag = convert trunc i8 i64 %order
    store volatile i8 %tag, %p
    %equal = cmp eq i8 %tag, 0
    return i64 %equal
}

# Neither pair establishes an ordering of the same two values.
function @mixed(%a : i32, %b : i32) -> i64 [no_inline=yes] {
  block ^entry:
    %lt = cmp lt i32 %a, %b
    %gt = cmp ugt i32 %a, %b
    %order = binary sub i64 %gt, %lt
    %tag = convert trunc i8 i64 %order
    %zero = cmp eq i8 %tag, 0
    return i64 %zero
}

function @other(%a : i32, %b : i32, %c : i32) -> i64 [no_inline=yes] {
  block ^entry:
    %lt = cmp lt i32 %a, %b
    %gt = cmp gt i32 %a, %c
    %order = binary sub i64 %gt, %lt
    %positive = cmp gt i64 %order, 0
    return i64 %positive
}

function @main() -> i32 [role=entry] {
  slot $value : obj<1x1>
  block ^entry:
    %p = addr $value
    %a = call i64 @missing(-2147483648, 2147483647)
    %b = call i64 @missing(4, 4)
    %c = call i64 @missing(4, 2)
    %d = call i64 @edition(1)
    %e = call i64 @edition(2)
    %f = call i64 @edition(255)
    %g = call i64 @earlier(-2147483648, 2147483647)
    %h = call i64 @earlier(2147483647, -2147483648)
    %i = call i64 @earlier(42, 42)
    %j = call i64 @save(-7, 1, %p)
    %stored = load volatile i8 %p
    %k = cmp eq i8 %stored, -1
    %l = call i64 @save(9, 9, %p)
    %m = call i64 @mixed(-1, 0)
    %n = call i64 @other(3, 2, 4)
    %o = call i64 @other(3, 3, 2)
    %ab = binary or i64 %a, %b
    %cd = binary or i64 %c, %d
    %hi = binary or i64 %h, %i
    %jn = binary or i64 %j, %n
    %abcd = binary or i64 %ab, %cd
    %hijn = binary or i64 %hi, %jn
    %bad = binary or i64 %abcd, %hijn
    %clear = cmp eq i64 %bad, 0
    %ef = binary and i64 %e, %f
    %gk = binary and i64 %g, %k
    %lm = binary and i64 %l, %m
    %ok1 = binary and i64 %o, %clear
    %left = binary and i64 %ef, %gk
    %right = binary and i64 %lm, %ok1
    %ok = binary and i64 %left, %right
    branch %ok, ^yes, ^no
  block ^yes:
    return i32 0
  block ^no:
    return i32 1
}
