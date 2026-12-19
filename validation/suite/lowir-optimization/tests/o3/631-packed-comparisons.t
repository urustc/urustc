# These three tests cover exactly one word on each side.
function @equal(%p : ptr, %q : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %b = load i64 %q
    %a0 = binary and i64 %a, 255
    %b0 = binary and i64 %b, 255
    %first = cmp eq i64 %a0, %b0
    branch %first, ^next, ^done
  block ^next:
    %a8 = binary ushr i64 %a, 8
    %b8 = binary ushr i64 %b, 8
    %a1 = binary and i64 %a8, 255
    %b1 = binary and i64 %b8, 255
    %second = cmp ne i64 %b1, %a1
    branch %second, ^done, ^last
  block ^last:
    %a2 = binary ushr i64 %a, 16
    %b2 = binary ushr i64 %b, 16
    %high = cmp eq i64 %a2, %b2
    jump ^done
  block ^done:
    %result = phi i64 [^entry: 0, ^next: 0, ^last: %high]
    return i64 %result
}

# Either half differing takes the same exit.
function @different(%a : u32, %b : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %x = binary and u32 %a, 65535
    %y = binary and u32 %b, 65535
    %low = cmp ne u32 %x, %y
    branch %low, ^yes, ^check
  block ^check:
    %u = binary ushr u32 %a, 16
    %v = binary ushr u32 %b, 16
    %high = cmp eq u32 %u, %v
    branch %high, ^no, ^yes
  block ^yes:
    return u32 %a
  block ^no:
    return u32 0
}

# The second byte is reserved and must not affect equality.
function @gap(%a : i64, %b : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %x = binary and i64 %a, 255
    %y = binary and i64 %b, 255
    %same = cmp eq i64 %x, %y
    branch %same, ^check, ^done
  block ^check:
    %u = binary ushr i64 %a, 16
    %v = binary ushr i64 %b, 16
    %high = cmp eq i64 %u, %v
    jump ^done
  block ^done:
    %r = phi i64 [^entry: 0, ^check: %high]
    return i64 %r
}

# The observed bit of each right shift is a copy of the sign bit.
function @sign(%a : i16, %b : i16) -> i64 [no_inline=yes] {
  block ^entry:
    %x = binary and i16 %a, 255
    %y = binary and i16 %b, 255
    %same = cmp eq i16 %x, %y
    branch %same, ^check, ^done
  block ^check:
    %u = binary shr i16 %a, 4
    %v = binary shr i16 %b, 4
    %p = binary and i16 %u, 16384
    %q = binary and i16 %v, 16384
    %high = cmp eq i16 %p, %q
    jump ^done
  block ^done:
    %r = phi i64 [^entry: 0, ^check: %high]
    return i64 %r
}

# The first field that differs determines the value at the common exit.
function @score(%a : i64, %b : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %x = binary and i64 %a, 255
    %y = binary and i64 %b, 255
    %same = cmp eq i64 %x, %y
    branch %same, ^check, ^done
  block ^check:
    %u = binary ushr i64 %a, 8
    %v = binary ushr i64 %b, 8
    %high = cmp eq i64 %u, %v
    branch %high, ^yes, ^done
  block ^yes:
    return i64 0
  block ^done:
    %r = phi i64 [^entry: 1, ^check: 2]
    return i64 %r
}

# The write may run only when the low bytes match.
function @guarded(%a : i64, %b : i64, %p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %x = binary and i64 %a, 255
    %y = binary and i64 %b, 255
    %same = cmp eq i64 %x, %y
    branch %same, ^check, ^done
  block ^check:
    store volatile i64 7, %p
    %u = binary ushr i64 %a, 8
    %v = binary ushr i64 %b, 8
    %high = cmp eq i64 %u, %v
    jump ^done
  block ^done:
    %r = phi i64 [^entry: 0, ^check: %high]
    return i64 %r
}

# Rust can pass the first comparison, cast to bool, on its false edge.
function @low40(%a : i64, %b : i64) -> i1 [no_inline=yes] {
  block ^entry:
    %x = convert trunc u32 i64 %a
    %y = convert trunc u32 i64 %b
    %same = cmp eq u32 %x, %y
    %first = convert trunc i1 i64 %same
    branch %same, ^check, ^done
  block ^check:
    %u = binary ushr i64 %a, 32
    %v = binary ushr i64 %b, 32
    %c = convert trunc u8 i64 %u
    %d = convert trunc u8 i64 %v
    %eq = cmp eq u8 %c, %d
    %second = convert trunc i1 i64 %eq
    jump ^done
  block ^done:
    %r = phi i1 [^entry: %first, ^check: %second]
    return i1 %r
}

# The same incoming predicate is false on one edge and true on the next.
function @retained(%a : i64, %b : i64) -> i1 [no_inline=yes] {
  block ^entry:
    %a0 = binary and i64 %a, 255
    %b0 = binary and i64 %b, 255
    %first = cmp eq i64 %a0, %b0
    %saved = convert trunc i1 i64 %first
    branch %first, ^next, ^done
  block ^next:
    %a1 = binary and i64 %a, 65280
    %b1 = binary and i64 %b, 65280
    %second = cmp eq i64 %a1, %b1
    branch %second, ^last, ^done
  block ^last:
    %a2 = binary ushr i64 %a, 16
    %b2 = binary ushr i64 %b, 16
    %high = cmp eq i64 %a2, %b2
    %last_result = convert trunc i1 i64 %high
    jump ^done
  block ^done:
    %result = phi i1 [^entry: %saved, ^next: %saved, ^last: %last_result]
    return i1 %result
}

function @main() -> i32 [role=entry] {
  slot $a : i64
  slot $b : i64
  block ^entry:
    %p = addr $a
    %q = addr $b
    store i64 -1, %p
    store i64 -1, %q
    %same = call i64 @equal(%p, %q)
    store i64 -2, %q
    %first = call i64 @equal(%p, %q)
    store i64 -257, %q
    %second = call i64 @equal(%p, %q)
    store i64 -65537, %q
    %third = call i64 @equal(%p, %q)
    %gap = call i64 @gap(5, 261)
    %lo = call i64 @score(1, 2)
    %hi = call i64 @score(1, 257)
    store i64 3, %q
    %skip = call i64 @guarded(1, 2, %q)
    %old = load i64 %q
    %take = call i64 @guarded(1, 1, %q)
    %new = load i64 %q
    %x = call u32 @different(1, 1)
    %y = call u32 @different(1, 2)
    %z = call u32 @different(1, 65537)
    %a = binary or i64 %first, %second
    %b = binary or i64 %third, %skip
    %c = binary or i64 %a, %b
    %d = cmp eq i64 %c, 0
    %e = binary and i64 %same, %gap
    %f = binary and i64 %take, %lo
    %g = cmp eq i64 %hi, 2
    %h = cmp eq i64 %old, 3
    %i = cmp eq i64 %new, 7
    %j = binary and i64 %d, %e
    %k = binary and i64 %f, %g
    %l = binary and i64 %h, %i
    %m = binary and i64 %j, %k
    %n = binary and i64 %l, %m
    %large = convert trunc u32 i64 %n
    %both = binary and u32 %y, %z
    %r = binary and u32 %large, %both
    %zero = cmp eq u32 %x, 0
    %ok = binary and u32 %zero, %r
    %ignored = call i1 @low40(0, 1099511627776)
    %diff = call i1 @low40(0, 549755813888)
    %true = cmp eq i1 %ignored, 1
    %false = cmp eq i1 %diff, 0
    %correct = binary and i64 %true, %false
    %ret = call i1 @retained(1, 257)
    %first_bad = call i1 @retained(1, 2)
    %one = cmp eq i1 %ret, 1
    %none = cmp eq i1 %first_bad, 0
    %retained = binary and i64 %one, %none
    %all = binary and i64 %retained, %correct
    %sign_diff = call i64 @sign(-32768, 0)
    %sign_match = call i64 @sign(-32768, -32512)
    %negative = cmp eq i64 %sign_diff, 0
    %signed_ok = binary and i64 %negative, %sign_match
    %complete = binary and i64 %all, %signed_ok
    %narrow = convert trunc u32 i64 %complete
    %final = binary and u32 %ok, %narrow
    %rc = select i32 %final, 0, 1
    return i32 %rc
}
