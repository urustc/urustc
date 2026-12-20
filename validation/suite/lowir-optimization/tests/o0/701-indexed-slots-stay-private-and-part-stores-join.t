# Batch 112: a slot whose address is only indexed by a value stays out of
# reach of every pointer that was not made from that address, and stores of
# the parts of one value to neighbouring places become one store.
#
# Memory forwarding used to take a slot indexed by a value for one whose
# address was let out, so any store through a pointer that is not a
# parameter made it forget what the slot holds.  An array iterator keeps
# its position in the slot beside the bytes it hands out: the position
# was reloaded after every byte stored, the loop never became a counted
# one, and four bytes were copied one at a time.  With the position known
# the loop unrolls, and the four byte stores it leaves are one store.

global @held : obj<8x8> [binding=internal] = {
  i64 0
}

function @keep(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %g = addr @held
    store ptr %p, %g
    return void
}

# The slot's address is only indexed: the store through a pointer made
# from an integer cannot reach it, and the count is still known.
function @kept(%out : i64, %i : i64, %v : i64) -> i64 [no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    store i64 %v, %p
    %d = index i8 %p, 8
    store i64 578437695752307201, %d
    %at = index u8 %d, %i
    %b = load u8 %at
    %o = copy ptr %out
    store u8 %b, %o
    %r = load i64 %p
    return i64 %r
}

# A store through the indexed pointer itself may write the count.
function @written(%i : i64, %v : i64) -> i64 [no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    store i64 %v, %p
    %d = index i8 %p, 8
    store i64 7, %d
    %at = index u8 %p, %i
    store u8 1, %at
    %r = load i64 %p
    return i64 %r
}

# The indexed pointer joins another pointer: a store through the join may
# write the slot.
function @joined(%out : ptr, %i : i64, %v : i64, %c : i64) -> i64 [no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    store i64 %v, %p
    %d = index i8 %p, 8
    store i64 7, %d
    %at = index u8 %p, %i
    %k = cmp eq i64 %c, 0
    branch %k, ^a, ^b
  block ^a:
    jump ^b
  block ^b:
    %q = phi ptr [^entry: %at, ^a: %out]
    store u8 1, %q
    %r = load i64 %p
    return i64 %r
}

# The indexed pointer is handed to a function that keeps it: the store
# through what was kept writes the slot.
function @handed(%i : i64, %v : i64) -> i64 [no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    store i64 %v, %p
    %d = index i8 %p, 8
    store i64 7, %d
    %at = index u8 %p, %i
    call void @keep(%at)
    %g = addr @held
    %h = load ptr %g
    store u8 9, %h
    %r = load i64 %p
    return i64 %r
}

# An array iterator copied out a byte at a time: the position is kept in
# the slot beside the bytes.
function @word(%o128 : i128, %len : i64, %value : u32) -> i64 [no_inline=yes] {
  slot $it : obj<24x8>
  block ^entry:
    %oi = convert trunc i64 i128 %o128
    %out = copy ptr %oi
    %p = addr $it
    store i64 0, %p
    %e = index i8 [projection=field] %p, 8
    store i64 4, %e
    %d = index i8 [projection=field] %p, 16
    %z = convert zext i64 u32 %value
    store i64 %z, %d
    %data = index u8 %p, 16
    jump ^loop
  block ^loop:
    %n = phi i64 [^loop: %n1, ^entry: %len]
    %i = phi i64 [^loop: %next, ^entry: 0]
    %i1 = binary add i64 %i, 1
    store i64 %i1, %p
    %at = index u8 %data, %i
    %b = load u8 %at
    %o = index u8 %out, %n
    store u8 %b, %o
    %n1 = binary add i64 %n, 1
    %next = load i64 %p
    %c = cmp ne i64 %next, 4
    branch %c, ^loop, ^done
  block ^done:
    return i64 %n1
}

# The four bytes of a value, low byte first.
function @bytes(%out : ptr, %v : u32) -> void [no_inline=yes] {
  block ^entry:
    %b0 = convert trunc u8 u32 %v
    store u8 %b0, %out
    %s1 = binary ushr u32 %v, 8
    %b1 = convert trunc u8 u32 %s1
    %p1 = index u8 %out, 1
    store u8 %b1, %p1
    %s2 = binary ushr u32 %v, 16
    %b2 = convert trunc u8 u32 %s2
    %p2 = index u8 %out, 2
    store u8 %b2, %p2
    %s3 = binary ushr u32 %v, 24
    %b3 = convert trunc u8 u32 %s3
    %p3 = index u8 %out, 3
    store u8 %b3, %p3
    return void
}

# The same at an index that moves by a literal each time.
function @at_index(%out : ptr, %n : i64, %v : u32) -> void [no_inline=yes] {
  block ^entry:
    %b0 = convert trunc u8 u32 %v
    %p0 = index u8 %out, %n
    store u8 %b0, %p0
    %s1 = binary ushr u32 %v, 8
    %b1 = convert trunc u8 u32 %s1
    %n1 = binary add i64 %n, 1
    %p1 = index u8 %out, %n1
    store u8 %b1, %p1
    %s2 = binary ushr u32 %v, 16
    %b2 = convert trunc u8 u32 %s2
    %n2 = binary add i64 %n, 2
    %p2 = index u8 %out, %n2
    store u8 %b2, %p2
    %s3 = binary ushr u32 %v, 24
    %b3 = convert trunc u8 u32 %s3
    %n3 = binary add i64 %n, 3
    %p3 = index u8 %out, %n3
    store u8 %b3, %p3
    return void
}

# Bits 16 to 47 of a wider value.
function @middle(%out : ptr, %v : i64) -> void [no_inline=yes] {
  block ^entry:
    %s0 = binary ushr i64 %v, 16
    %b0 = convert trunc u8 i64 %s0
    store u8 %b0, %out
    %s1 = binary ushr i64 %v, 24
    %b1 = convert trunc u8 i64 %s1
    %p1 = index u8 %out, 1
    store u8 %b1, %p1
    %s2 = binary ushr i64 %v, 32
    %b2 = convert trunc u8 i64 %s2
    %p2 = index u8 %out, 2
    store u8 %b2, %p2
    %s3 = binary ushr i64 %v, 40
    %b3 = convert trunc u8 i64 %s3
    %p3 = index u8 %out, 3
    store u8 %b3, %p3
    return void
}

# Literal bytes.
function @literals(%out : ptr) -> void [no_inline=yes] {
  block ^entry:
    store u8 1, %out
    %p1 = index u8 %out, 1
    store u8 2, %p1
    %p2 = index u8 %out, 2
    store u8 3, %p2
    %p3 = index u8 %out, 3
    store u8 4, %p3
    return void
}

# High byte first: not the value's own order, the stores stay.
function @reversed(%out : ptr, %v : u32) -> void [no_inline=yes] {
  block ^entry:
    %s0 = binary ushr u32 %v, 24
    %b0 = convert trunc u8 u32 %s0
    store u8 %b0, %out
    %s1 = binary ushr u32 %v, 16
    %b1 = convert trunc u8 u32 %s1
    %p1 = index u8 %out, 1
    store u8 %b1, %p1
    %s2 = binary ushr u32 %v, 8
    %b2 = convert trunc u8 u32 %s2
    %p2 = index u8 %out, 2
    store u8 %b2, %p2
    %b3 = convert trunc u8 u32 %v
    %p3 = index u8 %out, 3
    store u8 %b3, %p3
    return void
}

# A read between the parts may see the first of them: the stores stay.
function @read_between(%out : ptr, %other : ptr, %v : u32) -> u8 [no_inline=yes] {
  block ^entry:
    %b0 = convert trunc u8 u32 %v
    store u8 %b0, %out
    %x = load u8 %other
    %s1 = binary ushr u32 %v, 8
    %b1 = convert trunc u8 u32 %s1
    %p1 = index u8 %out, 1
    store u8 %b1, %p1
    return u8 %x
}

function @differ(%out : ptr, %a : i64, %b : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %d = binary sub i64 %a, %b
    branch %d, ^yes, ^no

  block ^yes:
    store u8 9, %out
    return i64 7

  block ^no:
    return i64 3
}

function @main() -> i32 [role=entry] {
  slot $buf : obj<48x8>
  block ^entry:
    %b = addr $buf
    zeroinit 48x8 %b
    call void @bytes(%b, 2712847316)
    %v0 = load u32 %b
    %e0 = cmp ne u32 %v0, 2712847316
    call void @at_index(%b, 4, 16909060)
    %b4 = index u8 %b, 4
    %v1 = load u32 %b4
    %e1 = cmp ne u32 %v1, 16909060
    %b8 = index u8 %b, 8
    call void @middle(%b8, 1234605616436508552)
    %v2 = load u32 %b8
    %e2 = cmp ne u32 %v2, 860116326
    %b12 = index u8 %b, 12
    call void @literals(%b12)
    %v3 = load u32 %b12
    %e3 = cmp ne u32 %v3, 67305985
    %b16 = index u8 %b, 16
    call void @reversed(%b16, 2712847316)
    %v4 = load u32 %b16
    %e4 = cmp ne u32 %v4, 3569595041
    %b20 = index u8 %b, 20
    %x = call u8 @read_between(%b20, %b20, 48042)
    %v5 = load u16 %b20
    %e5 = cmp ne u16 %v5, 48042
    %e6 = cmp ne u8 %x, 170
    %b24 = index u8 %b, 24
    %i24 = copy i64 %b24
    %r7 = call i64 @kept(%i24, 3, 41)
    %v7 = load u8 %b24
    %e7 = cmp ne i64 %r7, 41
    %e8 = cmp ne u8 %v7, 4
    %r9 = call i64 @written(0, 4352)
    %e9 = cmp ne i64 %r9, 4353
    %b25 = index u8 %b, 25
    %r10 = call i64 @joined(%b25, 1, 0, 1)
    %e10 = cmp ne i64 %r10, 256
    %r11 = call i64 @joined(%b25, 1, 5, 0)
    %v11 = load u8 %b25
    %e11 = cmp ne i64 %r11, 5
    %e12 = cmp ne u8 %v11, 1
    %r13 = call i64 @handed(1, 0)
    %e13 = cmp ne i64 %r13, 2304
    %b26 = index u8 %b, 26
    %i26 = copy i64 %b26
    %w26 = convert zext i128 i64 %i26
    %r14 = call i64 @word(%w26, 2, 287454020)
    %b28 = index u8 %b, 28
    %v14 = load u32 %b28
    %e14 = cmp ne i64 %r14, 6
    %e15 = cmp ne u32 %v14, 287454020
    %a0 = binary or i64 %e0, %e1
    %a1 = binary or i64 %e2, %e3
    %a2 = binary or i64 %e4, %e5
    %a3 = binary or i64 %e6, %e7
    %a4 = binary or i64 %e8, %e9
    %a5 = binary or i64 %e10, %e11
    %a6 = binary or i64 %e12, %e13
    %a7 = binary or i64 %e14, %e15
    %c0 = binary or i64 %a0, %a1
    %c1 = binary or i64 %a2, %a3
    %c2 = binary or i64 %a4, %a5
    %c3 = binary or i64 %a6, %a7
    %d0 = binary or i64 %c0, %c1
    %d1 = binary or i64 %c2, %c3
    %b40 = index u8 %b, 40
    %r16 = call i64 @differ(%b40, 5, 5)
    %v16 = load u8 %b40
    %r17 = call i64 @differ(%b40, 6, 5)
    %v17 = load u8 %b40
    %e16 = cmp ne i64 %r16, 3
    %e17 = cmp ne u8 %v16, 0
    %e18 = cmp ne i64 %r17, 7
    %e19 = cmp ne u8 %v17, 9
    %a8 = binary or i64 %e16, %e17
    %a9 = binary or i64 %e18, %e19
    %c4 = binary or i64 %a8, %a9
    %d2 = binary or i64 %d0, %d1
    %bad = binary or i64 %d2, %c4
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
