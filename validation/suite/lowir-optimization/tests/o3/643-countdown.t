# The entry guard proves the loop runs at least once. The observed word
# wraps on the second iteration, independently of the number of trips.
function @fill(%out : ptr, %base : u32, %n : u32) -> void [no_inline=yes] {
  block ^entry:
    branch %n, ^prepare, ^done
  block ^prepare:
    %copy = index u8 %out, 4
    jump ^loop
  block ^loop:
    %i = phi u32 [^prepare: 0, ^loop: %next]
    %word = binary add u32 %base, %i
    store volatile u32 %word, %out
    store volatile u32 %word, %copy
    %next = binary add u32 %i, 1
    %more = cmp ult u32 %next, %n
    branch %more, ^loop, ^done
  block ^done:
    return void
}

# A do-while loop executes once even when n is zero.
function @always(%out : ptr, %base : u32, %n : u32) -> void [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %i = phi u32 [^entry: 0, ^loop: %next]
    %word = binary add u32 %base, %i
    store volatile u32 %word, %out
    %next = binary add u32 %i, 1
    %more = cmp ult u32 %next, %n
    branch %more, ^loop, ^done
  block ^done:
    return void
}

function @main() -> i32 {
  slot $pair : obj<8x4>
  block ^entry:
    %p = addr $pair
    %q = index u8 %p, 4
    call void @fill(%p, 4294967295, 7)
    call void @fill(%p, 57, 0)
    %a = load u32 %p
    %b = load u32 %q
    call void @always(%p, 17, 0)
    %c = load u32 %p
    %x = cmp eq u32 %a, 5
    %y = cmp eq u32 %b, 5
    %z = cmp eq u32 %c, 17
    %xy = binary and i64 %x, %y
    %ok = binary and i64 %xy, %z
    %status = select i32 %ok, 0, 1
    return i32 %status
}
