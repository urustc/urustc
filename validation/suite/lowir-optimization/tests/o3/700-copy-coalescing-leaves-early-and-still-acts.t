# Batch 111: copy coalescing leaves a body at once when it holds no slot,
# no store and no block copy, and skips the scans whose results nothing
# would read.  Each of its steps still acts where the body gives it
# something to act on.
#
# A small object slot that stores of zero fill is zeroed in one
# instruction.  A slot that a block copy fills from a constant global is
# read from the global.  A slot that one memset fills, in a body with no
# store and no block copy at all, is read as the byte it was filled with.

declare function @memset(%dst : ptr, %ch : i32, %n : i64) -> ptr [unwind=no, linkage=c, binding=strong, object=memset]

global @pair : obj<16x8> [storage=readonly, binding=internal] = {
  i64 111
  i64 222
}

function @sink_pair(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %q = index i8 %p, 8
    %b = load i64 %q
    %s = binary add i64 %a, %b
    return i64 %s
}

# No slot, no store, no block copy.
function @plain(%a : i64, %b : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %s = binary add i64 %a, %b
    %t = binary mul i64 %s, 3
    return i64 %t
}

# Stores of zero over the whole of a small object.
function @zero_by_stores(%out : ptr) -> void [no_inline=yes] {
  slot $z : obj<16x8>
  block ^entry:
    %p = addr $z
    store i64 0, %p
    %q = index i8 %p, 8
    store i64 0, %q
    copyobj 16x8 %p, %out
    return void
}

# A block copy from a constant global, then a read.
function @from_table(%i : i64) -> i64 [no_inline=yes] {
  slot $t : obj<16x8>
  block ^entry:
    %p = addr $t
    copyobj 16x8 @pair, %p
    %at = index i64 %p, %i
    %v = load i64 %at
    return i64 %v
}

# One memset and a read: no store and no block copy in the body.
function @uniform(%i : i64) -> i64 [no_inline=yes] {
  slot $u : obj<32x8>
  block ^entry:
    %p = addr $u
    %ign = call ptr @memset(%p, 1, 32)
    %at = index i64 %p, %i
    %v = load i64 %at
    return i64 %v
}

function @main() -> i32 [role=entry] {
  slot $o : obj<16x8>
  block ^entry:
    %po = addr $o
    store i64 5, %po
    %po8 = index i8 %po, 8
    store i64 6, %po8
    call void @zero_by_stores(%po)
    %r0 = call i64 @sink_pair(%po)
    %r1 = call i64 @from_table(1)
    %r2 = call i64 @uniform(2)
    %r3 = call i64 @plain(4, 5)
    %e0 = cmp ne i64 %r0, 0
    %e1 = cmp ne i64 %r1, 222
    %e2 = cmp ne i64 %r2, 72340172838076673
    %e3 = cmp ne i64 %r3, 27
    %t0 = binary or i64 %e0, %e1
    %t1 = binary or i64 %e2, %e3
    %bad = binary or i64 %t0, %t1
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
