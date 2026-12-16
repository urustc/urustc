# Each path has one volatile byte write to the same address.
function @classify(%x : u32, %limit : u32, %p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %c = cmp ult u32 %x, %limit
    branch %c, ^less, ^rest
  block ^less:
    store volatile i1 1, %p
    return i32 5
  block ^rest:
    store volatile i1 0, %p
    return i32 3
}

# The addresses can differ. Do not access the unselected pointer.
function @separate(%x : u32, %p : ptr, %q : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %c = cmp ult u32 %x, 7
    branch %c, ^less, ^rest
  block ^less:
    store volatile i1 1, %p
    return i32 1
  block ^rest:
    store volatile i1 0, %q
    return i32 0
}

function @main() -> i32 [role=entry] {
  slot $p : u8
  slot $q : u8
  block ^entry:
    %p = addr $p
    %q = addr $q
    %a = call i32 @classify(0, 1, %p)
    %first = load volatile u8 %p
    %b = call i32 @classify(1, 1, %p)
    %next = load volatile u8 %p
    store u8 37, %q
    %c = call i32 @separate(6, %p, %q)
    %other = load volatile u8 %q
    %d = call i32 @separate(7, %p, %q)
    %left = load volatile u8 %p
    %right = load volatile u8 %q
    %k1 = cmp eq i32 %a, 5
    %k2 = cmp eq i32 %b, 3
    %k3 = cmp eq u8 %first, 1
    %k4 = cmp eq u8 %next, 0
    %k5 = cmp eq u8 %other, 37
    %k6 = cmp eq u8 %left, 1
    %k7 = cmp eq u8 %right, 0
    %k8 = cmp eq i32 %c, 1
    %k9 = cmp eq i32 %d, 0
    %q1 = binary and i1 %k1, %k2
    %q2 = binary and i1 %k3, %k4
    %q3 = binary and i1 %k5, %k6
    %q4 = binary and i1 %k7, %k8
    %s = binary and i1 %q1, %q2
    %u = binary and i1 %q3, %q4
    %v = binary and i1 %s, %u
    %ok = binary and i1 %v, %k9
    %status = select i32 %ok, 0, 1
    return i32 %status
}
