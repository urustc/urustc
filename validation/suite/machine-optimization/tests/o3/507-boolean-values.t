function @classify(%x : u32, %limit : u32, %p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %c = cmp ult u32 %x, %limit
    %bit = convert trunc i1 i64 %c
    %r = select i32 %c, 5, 3
    store volatile i1 %bit, %p
    return i32 %r
}

function @mark(%x : u32, %limit : u32, %p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %c = cmp ult u32 %x, %limit
    %bit = convert trunc i1 i64 %c
    %r = convert trunc i32 i64 %c
    store volatile i1 %bit, %p
    return i32 %r
}

function @inc(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %r = binary add u32 %x, 3
    return u32 %r
}

# A comparison can still read the register chosen for its result.
function @tested(%x : u32, %limit : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %v = call u32 @inc(%x)
    %c = cmp ult u32 %v, %limit
    return i64 %c
}

function @main() -> i32 [role=entry] {
  slot $p : u8
  block ^entry:
    %p = addr $p
    %a = call i32 @classify(2, 3, %p)
    %i = load volatile u8 %p
    %b = call i32 @classify(3, 2, %p)
    %j = load volatile u8 %p
    %c = call i32 @mark(0, 1, %p)
    %k = load volatile u8 %p
    %d = call i32 @mark(1, 1, %p)
    %l = load volatile u8 %p
    %e = call i64 @tested(7, 10)
    %f = call i64 @tested(6, 10)
    %a1 = cmp eq i32 %a, 5
    %b1 = cmp eq i32 %b, 3
    %c1 = cmp eq i32 %c, 1
    %d1 = cmp eq i32 %d, 0
    %e1 = cmp eq i64 %e, 0
    %f1 = cmp eq i64 %f, 1
    %i1 = cmp eq u8 %i, 1
    %j1 = cmp eq u8 %j, 0
    %k1 = cmp eq u8 %k, 1
    %l1 = cmp eq u8 %l, 0
    %s1 = binary and i1 %a1, %b1
    %s2 = binary and i1 %c1, %d1
    %s3 = binary and i1 %e1, %f1
    %s4 = binary and i1 %i1, %j1
    %s5 = binary and i1 %k1, %l1
    %r1 = binary and i1 %s1, %s2
    %r2 = binary and i1 %s3, %s4
    %r3 = binary and i1 %r1, %r2
    %ok = binary and i1 %r3, %s5
    %status = select i32 %ok, 0, 1
    return i32 %status
}
