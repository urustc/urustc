# The add between the mask and the compare supplies one select arm.
function @if_clear(%p : ptr, %n : i64, %x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %v = load u32 %p
    %bits = binary and u32 %v, 15
    %sum = binary add i64 %n, %x
    %clear = cmp eq u32 %bits, 0
    %out = select i64 %clear, %sum, %n
    return i64 %out
}

function @if_set(%v : u32, %x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %bits = binary and u32 %v, 3840
    %set = cmp ne u32 %bits, 0
    %out = select u32 %set, %x, %v
    return u32 %out
}

# The store can change the word we tested.
function @before(%p : ptr, %q : ptr, %n : i64, %x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %v = load u32 %p
    %bits = binary and u32 %v, 15
    store u32 0, %q
    %set = cmp ne u32 %bits, 0
    %out = select i64 %set, %x, %n
    return i64 %out
}

function @main() -> i32 {
  slot $word : u32
  block ^entry:
    %p = addr $word
    store u32 16, %p
    %a = call i64 @if_clear(%p, 19, 27)
    store u32 8, %p
    %b = call i64 @if_clear(%p, 19, 27)
    %c = call u32 @if_set(512, 27)
    %d = call u32 @if_set(16, 27)
    %e = call i64 @before(%p, %p, 19, 27)
    %v = load u32 %p
    %a1 = cmp eq i64 %a, 46
    %b1 = cmp eq i64 %b, 19
    %c1 = cmp eq u32 %c, 27
    %d1 = cmp eq u32 %d, 16
    %e1 = cmp eq i64 %e, 27
    %v1 = cmp eq u32 %v, 0
    %ab = binary and i64 %a1, %b1
    %cd = binary and i64 %c1, %d1
    %ev = binary and i64 %e1, %v1
    %abcd = binary and i64 %ab, %cd
    %ok = binary and i64 %abcd, %ev
    %result = select i32 %ok, 0, 1
    return i32 %result
}
