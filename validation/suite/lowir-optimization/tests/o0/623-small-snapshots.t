# Private readers can take just the values they read from a local record.
global @bytes : obj<4x1> = {
  u8 5
  u8 6
  u8 7
  u8 8
}

function @advance(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=16], %slice : ptr) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %p = load ptr %slice
    %q = index u8 %slice, 8
    %len = load i64 %q
    %more = cmp uge i64 %len, 1
    %next = index u8 %p, 1
    %rest = binary sub i64 %len, 1
    %new_p = select ptr %more, %next, %p
    %new_len = select i64 %more, %rest, %len
    store ptr %new_p, %out
    %end = index u8 %out, 8
    store i64 %new_len, %end
    return void
}

function @tail(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  slot $slice : obj<16x8>
  slot $out : obj<16x8>
  block ^entry:
    %input = addr $slice
    store ptr %p, %input
    %q = index u8 %input, 8
    store i64 %n, %q
    %result = addr $out
    call void @advance(%result, %input)
    %after = load ptr %result
    %end = index u8 %result, 8
    %len = load i64 %end
    %a = copy i64 %after
    %b = copy i64 %p
    %delta = binary sub i64 %a, %b
    %high = binary shl i64 %delta, 8
    %bits = binary or i64 %len, %high
    return i64 %bits
}

function @fields(%p : ptr) -> u32 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load u8 %p
    %q = index u8 %p, 4
    %b = load u16 %q
    %x = convert zext u32 u8 %a
    %y = convert zext u32 u16 %b
    %sum = binary add u32 %x, %y
    return u32 %sum
}

function @small(%lo : u8, %hi : u16) -> u32 [no_inline=yes] {
  slot $s : obj<6x2>
  block ^entry:
    %base = addr $s
    store u8 %lo, %base
    %end = index u8 %base, 4
    store u16 %hi, %end
    %sum = call u32 @fields(%base)
    return u32 %sum
}

# The public reader has an external ABI. The private reader has a second
# call whose argument does not come from a private slot.
function @public_byte(%p : ptr) -> u8 [no_inline=yes] {
  block ^entry:
    %x = load u8 %p
    return u8 %x
}

function @mixed(%p : ptr) -> u8 [binding=internal, no_inline=yes] {
  block ^entry:
    %x = load u8 %p
    %next = binary add u8 %x, 1
    return u8 %next
}

function @other(%p : ptr, %byte : u8) -> u8 [no_inline=yes] {
  slot $a : obj<16x8>
  slot $b : obj<16x8>
  block ^entry:
    %a = addr $a
    store u8 %byte, %a
    %x = call u8 @public_byte(%a)
    %b = addr $b
    store u8 %byte, %b
    %y = call u8 @mixed(%b)
    %z = call u8 @mixed(%p)
    %xy = binary add u8 %x, %y
    %sum = binary add u8 %xy, %z
    return u8 %sum
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %p = addr @bytes
    %empty = call i64 @tail(%p, 0)
    %full = call i64 @tail(%p, 4)
    %value = call u32 @small(5, 65535)
    %external = call u8 @other(%p, 10)
    %d = cmp eq u8 %external, 27
    %a = cmp eq i64 %empty, 0
    %b = cmp eq i64 %full, 259
    %c = cmp eq u32 %value, 65540
    %ab = binary and i1 %a, %b
    %cd = binary and i1 %c, %d
    %ok = binary and i1 %ab, %cd
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
