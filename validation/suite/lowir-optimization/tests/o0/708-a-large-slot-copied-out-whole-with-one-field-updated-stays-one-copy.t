# Batch 120: a large slot copied out whole with one field updated stays one
# copy.
#
# @pick chooses one of two 256-byte objects, adds one to its second word
# and returns it.  Promoting that word would split the slot into a word per
# eightbyte: 32 loads for each copy in, 32 phis where the paths meet and 32
# stores for the copy out.  Whole, the slot is the result, and each path
# copies its object into it once.
#
# @tally reads three words of its slot and writes a fourth, so the slot is
# split as before: a control, checked by execution only.

global @first : obj<256x8> [binding=internal] = zero
global @second : obj<256x8> [binding=internal] = zero

function @pick(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=256], %flag : i64, %a : ptr [object_bytes=256], %b : ptr [object_bytes=256]) -> void [binding=internal, no_inline=yes] {
  slot $held : obj<256x8>

  block ^entry:
    %p = addr $held
    %c = cmp ne i64 %flag, 0
    branch %c, ^left, ^right

  block ^left:
    copyobj 256x8 %a, %p
    jump ^join

  block ^right:
    copyobj 256x8 %b, %p
    jump ^join

  block ^join:
    %f = index i8 [projection=field] %p, 8
    %v = load i64 %f
    %w = binary add i64 %v, 1
    store i64 %w, %f
    copyobj 256x8 %p, %out
    return void
}

function @tally(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=256], %flag : i64, %a : ptr [object_bytes=256], %b : ptr [object_bytes=256]) -> void [binding=internal, no_inline=yes] {
  slot $held : obj<256x8>

  block ^entry:
    %p = addr $held
    %c = cmp ne i64 %flag, 0
    branch %c, ^left, ^right

  block ^left:
    copyobj 256x8 %a, %p
    jump ^join

  block ^right:
    copyobj 256x8 %b, %p
    jump ^join

  block ^join:
    %f0 = index i8 [projection=field] %p, 0
    %v0 = load i64 %f0
    %f1 = index i8 [projection=field] %p, 64
    %v1 = load i64 %f1
    %f2 = index i8 [projection=field] %p, 128
    %v2 = load i64 %f2
    %s = binary add i64 %v0, %v1
    %t = binary add i64 %s, %v2
    %f3 = index i8 [projection=field] %p, 248
    store i64 %t, %f3
    copyobj 256x8 %p, %out
    return void
}

function @fill(%p : ptr, %base : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %off = binary mul i64 %i, 8
    %q = index i8 %p, %off
    %v = binary add i64 %base, %i
    store i64 %v, %q
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, 32
    branch %more, ^loop, ^done

  block ^done:
    return void
}

function @word(%p : ptr, %k : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %off = binary mul i64 %k, 8
    %q = index i8 %p, %off
    %v = load i64 %q
    return i64 %v
}

function @main() -> i32 [role=entry] {
  slot $r0 : obj<256x8>
  slot $r1 : obj<256x8>
  slot $r2 : obj<256x8>

  block ^entry:
    call void @fill(@first, 100)
    call void @fill(@second, 1000)
    %p0 = addr $r0
    %p1 = addr $r1
    %p2 = addr $r2
    call void @pick(%p0, 1, @first, @second)
    call void @pick(%p1, 0, @first, @second)
    call void @tally(%p2, 0, @first, @second)
    %a0 = call i64 @word(%p0, 0)
    %a1 = call i64 @word(%p0, 1)
    %a2 = call i64 @word(%p0, 31)
    %b0 = call i64 @word(%p1, 0)
    %b1 = call i64 @word(%p1, 1)
    %b2 = call i64 @word(%p1, 31)
    %c0 = call i64 @word(%p2, 8)
    %c1 = call i64 @word(%p2, 31)
    %e0 = binary xor i64 %a0, 100
    %e1 = binary xor i64 %a1, 102
    %e2 = binary xor i64 %a2, 131
    %e3 = binary xor i64 %b0, 1000
    %e4 = binary xor i64 %b1, 1002
    %e5 = binary xor i64 %b2, 1031
    %e6 = binary xor i64 %c0, 1008
    %e7 = binary xor i64 %c1, 3024
    %o1 = binary or i64 %e0, %e1
    %o2 = binary or i64 %o1, %e2
    %o3 = binary or i64 %o2, %e3
    %o4 = binary or i64 %o3, %e4
    %o5 = binary or i64 %o4, %e5
    %o6 = binary or i64 %o5, %e6
    %o7 = binary or i64 %o6, %e7
    %bad = cmp ne i64 %o7, 0
    %code = convert zext i32 i1 %bad
    return i32 %code
}
