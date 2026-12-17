# The addition consumes the last use of x. The independent load gives
# the scheduler room to place that addition directly after the first load.
function @gap(%a : ptr, %b : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %x = load i32 %a
    %y = load i32 %b
    %sum = binary add i32 %x, 7
    %result = binary xor i32 %sum, %y
    return i32 %result
}

# Keep the two volatile accesses in order. The addition uses the value
# read before the store.
function @observe(%a : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %x = load volatile i32 %a
    store volatile i32 77, %a
    %sum = binary add i32 %x, 7
    return i32 %sum
}

function @main() -> i32 [role=entry] {
  slot $a : i32
  slot $b : i32
  block ^entry:
    %p = addr $a
    %q = addr $b
    store i32 4, %p
    store i32 3, %q
    %x = call i32 @gap(%p, %q)
    %y = call i32 @observe(%p)
    %z = load volatile i32 %p
    %first = cmp eq i32 %x, 8
    %second = cmp eq i32 %y, 11
    %final = cmp eq i32 %z, 77
    %both = binary and i1 %first, %second
    %ok = binary and i1 %both, %final
    %code = select i32 %ok, 0, 1
    return i32 %code
}
