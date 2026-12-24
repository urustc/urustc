# The running value is the second operand of the calculation that gives the
# next one. The result can take its register, so the loop copies nothing.
function @words(%from : ptr, %count : i64, %limit : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %start = copy i64 0
    jump ^loop
  block ^loop:
    %at = phi i64 [^entry: 0, ^next: %after]
    %sum = phi i64 [^entry: %start, ^next: %new]
    %place = index u32 %from, %at
    %id = load u32 %place
    %wide = convert zext i64 u32 %id
    %outside = cmp uge i64 %wide, %limit
    branch %outside, ^stop, ^next
  block ^next:
    %item = index v128 %from, %wide
    %first = load i64 %item
    %behind = index u8 %item, 16
    %second = load i64 %behind
    %both = binary add i64 %first, %second
    %new = binary add i64 %both, %sum
    %after = binary add i64 %at, 1
    %more = cmp ne i64 %after, %count
    branch %more, ^loop, ^done
  block ^done:
    return i64 %new
  block ^stop:
    return i64 %start
}

# The same for vectors, where the sum has no third register to go to.
function @lanes(%from : ptr, %count : i64, %limit : i64) -> v128 [no_inline=yes] {
  block ^entry:
    %start = vector pzero
    jump ^loop
  block ^loop:
    %at = phi i64 [^entry: 0, ^next: %after]
    %sum = phi v128 [^entry: %start, ^next: %new]
    %place = index u32 %from, %at
    %id = load u32 %place
    %wide = convert zext i64 u32 %id
    %outside = cmp uge i64 %wide, %limit
    branch %outside, ^stop, ^next
  block ^next:
    %item = index v128 %from, %wide
    %first = load v128 %item
    %behind = index u8 %item, 16
    %second = load v128 %behind
    %both = vector paddq %first, %second
    %new = vector paddq %both, %sum
    %after = binary add i64 %at, 1
    %more = cmp ne i64 %after, %count
    branch %more, ^loop, ^done
  block ^done:
    return v128 %new
  block ^stop:
    return v128 %start
}

# A difference is not the same the other way round.
function @turns(%from : ptr, %count : i64, %limit : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %start = copy i64 0
    jump ^loop
  block ^loop:
    %at = phi i64 [^entry: 0, ^next: %after]
    %sum = phi i64 [^entry: %start, ^next: %new]
    %place = index u32 %from, %at
    %id = load u32 %place
    %wide = convert zext i64 u32 %id
    %outside = cmp uge i64 %wide, %limit
    branch %outside, ^stop, ^next
  block ^next:
    %item = index v128 %from, %wide
    %first = load i64 %item
    %behind = index u8 %item, 16
    %second = load i64 %behind
    %both = binary sub i64 %first, %second
    %new = binary sub i64 %both, %sum
    %after = binary add i64 %at, 1
    %more = cmp ne i64 %after, %count
    branch %more, ^loop, ^done
  block ^done:
    return i64 %new
  block ^stop:
    return i64 %start
}

# The old sum is stored after the new one is known: it needs its register.
function @trace(%from : ptr, %count : i64, %out : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %at = phi i64 [^entry: 0, ^loop: %after]
    %sum = phi i64 [^entry: 0, ^loop: %new]
    %place = index i64 %from, %at
    %value = load i64 %place
    %new = binary add i64 %value, %sum
    %cell = index i64 %out, %at
    store volatile i64 %new, %cell
    store volatile i64 %sum, %cell
    %after = binary add i64 %at, 1
    %more = cmp ne i64 %after, %count
    branch %more, ^loop, ^done
  block ^done:
    return i64 %new
}

function @main() -> i32 [role=entry] {
  slot $data : obj<64x16>
  slot $out : obj<32x8>
  block ^entry:
    %data = addr $data
    %out = addr $out
    store i64 4294967298, %data
    %p1 = index i64 %data, 1
    store i64 0, %p1
    %p2 = index i64 %data, 2
    store i64 40, %p2
    %p3 = index i64 %data, 3
    store i64 500, %p3
    %p4 = index i64 %data, 4
    store i64 6000, %p4
    %p5 = index i64 %data, 5
    store i64 70000, %p5
    %p6 = index i64 %data, 6
    store i64 800000, %p6
    %p7 = index i64 %data, 7
    store i64 9000000, %p7
    %w = call i64 @words(%data, 3, 3)
    %w_bad = cmp ne i64 %w, 4295779378
    branch %w_bad, ^one, ^second
  block ^second:
    %v = call v128 @lanes(%data, 3, 3)
    %high = vector pshufd %v, 78
    %h = vector toi64 %high
    %h_bad = cmp ne i64 %h, 9141000
    branch %h_bad, ^two, ^third
  block ^third:
    %s = call i64 @turns(%data, 3, 3)
    %s_bad = cmp ne i64 %s, 4294179218
    branch %s_bad, ^three, ^fourth
  block ^fourth:
    %n = call i64 @trace(%p1, 4, %out)
    %n_bad = cmp ne i64 %n, 6540
    branch %n_bad, ^four, ^fifth
  block ^fifth:
    %last = index i64 %out, 3
    %old = load i64 %last
    %o_bad = cmp ne i64 %old, 540
    branch %o_bad, ^five, ^good
  block ^good:
    return i32 0
  block ^one:
    return i32 1
  block ^two:
    return i32 2
  block ^three:
    return i32 3
  block ^four:
    return i32 4
  block ^five:
    return i32 5
}
