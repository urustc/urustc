# Eliminate local loads and stores for both initializations of a six-byte record.
function @layout(%x : u8, %split : i1) -> u32 [no_inline=yes] {
  slot $r : obj<6x1>
  block ^entry:
    %p = addr $r
    %q = index u8 %p, 4
    store u32 42, %p
    branch %split, ^bytes, ^half
  block ^bytes:
    store u8 %x, %q
    %last = index u8 %p, 5
    store u8 128, %last
    jump ^join
  block ^half:
    store u16 258, %q
    jump ^join
  block ^join:
    %first = load u32 %p
    %tail = load u16 %q
    %wide = convert zext u32 u16 %tail
    %sum = binary add u32 %first, %wide
    return u32 %sum
}

# This halfword overlaps both pieces. Its high byte changes the tail.
function @cross(%x : u16) -> u16 [no_inline=yes] {
  slot $r : obj<6x1>
  block ^entry:
    %p = addr $r
    %q = index u8 %p, 4
    store u16 32768, %q
    %at = index u8 %p, 3
    store u16 %x, %at
    %tail = load u16 %q
    return u16 %tail
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call u32 @layout(255, 1)
    %b = call u32 @layout(0, 0)
    %c = call u16 @cross(4660)
    %ok1 = cmp eq u32 %a, 33065
    %ok2 = cmp eq u32 %b, 300
    %ok3 = cmp eq u16 %c, 32786
    %both = binary and i1 %ok1, %ok2
    %all = binary and i1 %both, %ok3
    %code = select i32 %all, 0, 1
    return i32 %code
}
