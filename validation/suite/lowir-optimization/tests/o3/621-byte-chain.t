# Read four adjacent bytes with one load, then zero-extend the word.
global @data : obj<5x1> = {
  u8 0
  u8 255
  u8 128
  u8 0
  u8 128
}

function @word(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %a = load u8 %p
    %x = convert zext u32 u8 %a
    %p1 = index u8 %p, 1
    %b = load u8 %p1
    %y = convert zext u32 u8 %b
    %y8 = binary shl u32 %y, 8
    %xy = binary or u32 %x, %y8
    %p2 = index u8 %p, 2
    %c = load u8 %p2
    %z = convert zext u32 u8 %c
    %z16 = binary shl u32 %z, 16
    %xyz = binary or u32 %xy, %z16
    %p3 = index u8 %p, 3
    %d = load u8 %p3
    %w = convert zext u32 u8 %d
    %w24 = binary shl u32 %w, 24
    %bits = binary or u32 %w24, %xyz
    %wide = convert zext i64 u32 %bits
    return i64 %wide
}

# The first byte must be read before the write.
function @overwrite(%p : ptr) -> u16 [no_inline=yes] {
  block ^entry:
    %a = load u8 %p
    store u8 1, %p
    %x = convert zext u16 u8 %a
    %q = index u8 %p, 1
    %b = load u8 %q
    %y = convert zext u16 u8 %b
    %y8 = binary shl u16 %y, 8
    %bits = binary or u16 %x, %y8
    return u16 %bits
}

function @observe(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %a = load u8 %p
    %x = convert zext u16 u8 %a
    %q = index u8 %p, 1
    %b = load volatile u8 %q
    %y = convert zext u16 u8 %b
    %y8 = binary shl u16 %y, 8
    %bits = binary or u16 %x, %y8
    %wide = convert zext i64 u16 %bits
    return i64 %wide
}

# Extracting just one byte after the join should need no widening.
function @low_byte(%p : ptr, %q : ptr, %whole : i1) -> u8 [no_inline=yes] {
  block ^entry:
    branch %whole, ^word, ^pieces
  block ^word:
    %pair = load typed u16 %p
    jump ^end
  block ^pieces:
    %a = load typed u8 %q
    %x = convert zext u16 u8 %a
    %q1 = index u8 %q, 1
    %b = load typed u8 %q1
    %y = convert zext u16 u8 %b
    %y8 = binary shl u16 %y, 8
    %bits = binary or u16 %x, %y8
    jump ^end
  block ^end:
    %merged = phi u16 [^word: %pair, ^pieces: %bits]
    %lo = convert trunc u8 u16 %merged
    return u8 %lo
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %base = addr @data
    %p = index u8 %base, 1
    %a = call i64 @word(%p)
    %lo1 = call u8 @low_byte(%p, %base, 1)
    %lo2 = call u8 @low_byte(%p, %base, 0)
    %b = call u16 @overwrite(%p)
    %c = call i64 @observe(%p)
    %ok1 = cmp eq i64 %a, 2147516671
    %ok2 = cmp eq u16 %b, 33023
    %ok3 = cmp eq i64 %c, 32769
    %both = binary and i1 %ok1, %ok2
    %ok4 = cmp eq u8 %lo1, 255
    %ok5 = cmp eq u8 %lo2, 0
    %word_ok = binary and i1 %both, %ok3
    %low_ok = binary and i1 %ok4, %ok5
    %all = binary and i1 %word_ok, %low_ok
    %code = select i32 %all, 0, 1
    return i32 %code
}
