# Recover the low word of a packed pair. The destination keeps exactly
# the bits that survive both shifts.
function @word(%pair : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %up = binary shl i64 %pair, 32
    %down = binary ushr i64 %up, 32
    %field = convert trunc u32 i64 %down
    return u32 %field
}

# The sign fill is outside the observed byte. A separate observer
# still needs the intermediate shifted value.
function @byte(%x : i32, %out : ptr) -> u8 [no_inline=yes] {
  block ^entry:
    %up = binary shl i32 %x, 16
    store volatile i32 %up, %out
    %down = binary shr i32 %up, 16
    %field = convert trunc u8 i32 %down
    return u8 %field
}

# A halfword can observe the sign fill when only eight bits survive.
function @signed(%x : i32) -> i16 [no_inline=yes] {
  block ^entry:
    %up = binary shl i32 %x, 24
    %down = binary shr i32 %up, 24
    %field = convert trunc i16 i32 %down
    return i16 %field
}

# Unequal shifts extract the second byte.
function @second(%x : i32) -> u8 [no_inline=yes] {
  block ^entry:
    %up = binary shl i32 %x, 16
    %down = binary ushr i32 %up, 24
    %field = convert trunc u8 i32 %down
    return u8 %field
}

function @main() -> i32 [role=entry] {
  slot $saved : i32
  block ^entry:
    %p = addr $saved
    %a = call u32 @word(-4294967295)
    %b = call u32 @word(8589934591)
    %c = call u8 @byte(98305, %p)
    %d = load volatile i32 %p
    %e = call i16 @signed(128)
    %f = call u8 @second(4660)
    %aok = cmp eq u32 %a, 1
    %bok = cmp eq u32 %b, 4294967295
    %cok = cmp eq u8 %c, 1
    %dok = cmp eq i32 %d, -2147418112
    %eok = cmp eq i16 %e, -128
    %fok = cmp eq u8 %f, 18
    %ab = binary and i64 %aok, %bok
    %cd = binary and i64 %cok, %dok
    %ef = binary and i64 %eok, %fok
    %abcd = binary and i64 %ab, %cd
    %all = binary and i64 %abcd, %ef
    %exit = select i32 %all, 0, 1
    return i32 %exit
}
