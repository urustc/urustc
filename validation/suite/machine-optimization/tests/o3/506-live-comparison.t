# The comparison feeds the branch and a one-bit store on each arm.
function @check(%v : u32, %limit : u32, %p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %c = cmp ult u32 %v, %limit
    branch %c, ^take, ^other
  block ^take:
    store volatile i1 %c, %p
    return i32 5
  block ^other:
    store volatile i1 %c, %p
    return i32 3
}
# Keep the full comparison result as well as the branch. A zero
# extension of the byte from SETcc leaves the original flags intact.
function @wide(%v : i64, %limit : i64, %p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %c = cmp gt i64 %v, %limit
    branch %c, ^take, ^other
  block ^take:
    store volatile i64 %c, %p
    return i64 5
  block ^other:
    store volatile i64 %c, %p
    return i64 3
}

# A raw byte needs normalization. A second comparison can replace
# the flags from the first, but the branch still tests the first.
function @different(%x : u8, %y : u8, %p : ptr) -> u8 [no_inline=yes] {
  block ^entry:
    store volatile i1 %x, %p
    %left = cmp ult u8 %x, 100
    %right = cmp ult u8 %y, 100
    branch %left, ^take, ^other
  block ^take:
    %pair = binary add u8 %right, %left
    %a = binary add u8 %pair, 4
    return u8 %a
  block ^other:
    %b = binary add u8 %right, 3
    return u8 %b
}

function @main() -> i32 [role=entry] {
  slot $s : i64
  block ^entry:
    %p = addr $s
    %r = call i32 @check(3, 6, %p)
    %a = load volatile i1 %p
    %u = call i32 @check(6, 3, %p)
    %b = load volatile i1 %p
    %first = cmp eq i32 %r, 5
    %second = cmp eq i32 %u, 3
    %both = binary and i1 %first, %second
    %clear = cmp eq i1 %b, 0
    %bits = binary and i1 %a, %clear
    %ok = binary and i1 %both, %bits
    %m = call i64 @wide(1, -1, %p)
    %x = load volatile i64 %p
    %n = call i64 @wide(-1, -1, %p)
    %y = load volatile i64 %p
    %i = call u8 @different(254, 1, %p)
    %raw = load volatile u8 %p
    %j = call u8 @different(3, 200, %p)
    %raw2 = load volatile u8 %p
    %k1 = cmp eq i64 %m, 5
    %k2 = cmp eq i64 %n, 3
    %k3 = cmp eq i64 %x, 1
    %k4 = cmp eq i64 %y, 0
    %k5 = cmp eq u8 %i, 4
    %k6 = cmp eq u8 %j, 5
    %k7 = cmp eq u8 %raw, 0
    %k8 = cmp eq u8 %raw2, 1
    %q1 = binary and i1 %k1, %k2
    %q2 = binary and i1 %k3, %k4
    %q3 = binary and i1 %k5, %k6
    %q4 = binary and i1 %k7, %k8
    %qa = binary and i1 %q1, %q2
    %qb = binary and i1 %q3, %q4
    %qc = binary and i1 %qa, %qb
    %all = binary and i1 %ok, %qc
    %code = select i32 %all, 0, 1
    return i32 %code
}
