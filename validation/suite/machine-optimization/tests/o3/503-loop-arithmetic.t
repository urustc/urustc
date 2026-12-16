# The hash carries one dependency through the loop. Overflow wraps
# at 32 bits on both the product and the sum.
function @hash(%seed : u32, %limit : i32) -> u32 [no_inline=yes] {
  block ^entry:
    jump ^body
  block ^body:
    %value = phi u32 [^entry: %seed, ^body: %next]
    %i = phi i32 [^entry: 0, ^body: %j]
    %product = binary mul u32 %value, 31
    %next = binary add u32 %product, 17
    %j = binary add i32 %i, 1
    %more = cmp lt i32 %j, %limit
    branch %more, ^body, ^exit
  block ^exit:
    return u32 %next
}

# Keep the original input until the addition. The shifts and OR
# implement a rotate whose input dies when the rotate consumes it.
function @step(%seed : u32, %limit : i32) -> u32 [no_inline=yes] {
  block ^entry:
    jump ^body
  block ^body:
    %value = phi u32 [^entry: %seed, ^body: %next]
    %i = phi i32 [^entry: 0, ^body: %j]
    %byte = binary and u32 %value, 255
    %sum = binary add u32 %value, %byte
    %left = binary shl u32 %sum, 7
    %right = binary ushr u32 %sum, 25
    %next = binary or u32 %left, %right
    %j = binary add i32 %i, 1
    %more = cmp lt i32 %j, %limit
    branch %more, ^body, ^exit
  block ^exit:
    return u32 %next
}

# Test the other mask width and an independent use of the input.
function @save(%x : i64, %out : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %lo = binary and i64 %x, 65535
    store volatile i64 %x, %out
    return i64 %lo
}

# The input to this rotate must survive until the store.
function @both(%x : u32, %out : ptr) -> u32 [no_inline=yes] {
  block ^entry:
    %sum = binary add u32 %x, 17
    %left = binary shl u32 %sum, 7
    %right = binary ushr u32 %sum, 25
    %next = binary or u32 %left, %right
    store volatile u32 %sum, %out
    return u32 %next
}

function @main() -> i32 [role=entry] {
  slot $saved : i64
  slot $unrotated : u32
  block ^entry:
    %p = addr $saved
    %q = addr $unrotated
    %a = call u32 @hash(4294967295, 7)
    %b = call u32 @step(2147483903, 9)
    %c = call i64 @save(-2, %p)
    %d = load volatile i64 %p
    %e = call u32 @both(2147483647, %q)
    %f = load volatile u32 %q
    %aok = cmp eq u32 %a, 962769106
    %bok = cmp eq u32 %b, 895
    %cok = cmp eq i64 %c, 65534
    %dok = cmp eq i64 %d, -2
    %eok = cmp eq u32 %e, 2112
    %fok = cmp eq u32 %f, 2147483664
    %ab = binary and i64 %aok, %bok
    %cd = binary and i64 %cok, %dok
    %ef = binary and i64 %eok, %fok
    %abcd = binary and i64 %ab, %cd
    %all = binary and i64 %abcd, %ef
    %exit = select i32 %all, 0, 1
    return i32 %exit
}
