# A scalar field stays live on the fast path. The visitor may modify
# the local copy, but it must never receive the original record.
global @saved : ptr = 0

function @choose(%row : ptr, %visit : ptr) -> i64 [no_inline=yes] {
  slot $copy : obj<16x8>
  block ^entry:
    %a = load i64 %row
    %high = index u8 %row, 8
    %b = load i64 %high
    %p = addr $copy
    store i64 %a, %p
    %q = index u8 %p, 8
    store i64 %b, %q
    %field = index u8 %p, 12
    %tag = load u8 %field
    %hit = cmp eq u8 %tag, 7
    branch %hit, ^take, ^skip
  block ^take:
    %result = call i64 %visit(%p) as (%arg : ptr) -> i64
    return i64 %result
  block ^skip:
    %index = index u8 %p, 10
    %n = load u16 %index
    %clear = cmp eq u16 %n, 0
    %r = select i64 %clear, %a, 0
    return i64 %r
}

# The first call saves the local address. The second iteration skips
# the call, but the final load must still see the second record.
function @observe(%rows : ptr, %visit : ptr, %limit : i64) -> i64 [no_inline=yes] {
  slot $copy : obj<16x8>
  block ^entry:
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^latch: %next]
    %row = index u8 %rows, %i
    %a = load i64 %row
    %high = index u8 %row, 8
    %b = load i64 %high
    %p = addr $copy
    store i64 %a, %p
    %q = index u8 %p, 8
    store i64 %b, %q
    %field = index u8 %p, 12
    %tag = load u8 %field
    %hit = cmp eq u8 %tag, 7
    branch %hit, ^take, ^latch
  block ^take:
    %result = call i64 %visit(%p) as (%arg : ptr) -> i64
    jump ^latch
  block ^latch:
    %next = binary add i64 %i, 16
    %again = cmp ult i64 %next, %limit
    branch %again, ^loop, ^exit
  block ^exit:
    %last = load ptr @saved
    %seen = load i64 %last
    %sum = binary add i64 %a, %seen
    return i64 %sum
}

function @visit(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    store ptr %p, @saved
    %v = load i64 %p
    store i64 99, %p
    %result = binary add i64 %v, 1
    return i64 %result
}

function @main() -> i32 [role=entry] {
  slot $rows : obj<32x8>
  block ^entry:
    %p = addr $rows
    %hi = index u8 %p, 8
    %tag = index u8 %p, 12
    %q = index u8 %p, 16
    %end = index u8 %p, 24
    store i64 11, %p
    store i64 0, %hi
    store u8 7, %tag
    store i64 23, %q
    store i64 0, %end
    %fn = addr @visit
    %taken = call i64 @choose(%p, %fn)
    %other = call i64 @choose(%q, %fn)
    %observed = call i64 @observe(%p, %fn, 32)
    %original = load i64 %p
    %a = cmp eq i64 %taken, 12
    %b = cmp eq i64 %other, 23
    %c = cmp eq i64 %observed, 46
    %d = cmp eq i64 %original, 11
    %ab = binary and i64 %a, %b
    %cd = binary and i64 %c, %d
    %ok = binary and i64 %ab, %cd
    %exit = select i32 %ok, 0, 1
    return i32 %exit
}
