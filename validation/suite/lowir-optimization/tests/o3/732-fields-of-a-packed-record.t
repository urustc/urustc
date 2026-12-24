# A record of a tag and four bytes is passed as one integer: @read packs it
# from a word of four bytes and one more, so the four bytes lie in both parts,
# and its callers cut the fields out again. Followed from the cut to the place
# they were packed, the fields need neither the record in memory nor the
# integer (@first). In @number the integer comes through a phi, with a literal
# for a failure on the other way in. In @kept another function takes the word
# itself, so it stays one load.

function @read(%from : ptr, %bytes : i64) -> i64 [binding=internal, inline_hint=yes] {
  slot $record : obj<5x1>

  block ^entry:
    %fits = cmp eq i64 %bytes, 4
    %tag = addr $record
    branch %fits, ^copy, ^fail

  block ^copy:
    store u8 0, %tag
    %place = index u8 %tag, 1
    copyobj 4x1 %from, %place
    jump ^pack

  block ^fail:
    store u8 1, %tag
    jump ^pack

  block ^pack:
    %low = load u32 %tag
    %end = index u8 %tag, 4
    %high = load u8 %end
    %l = convert zext i64 u32 %low
    %h = convert zext i64 u8 %high
    %s = binary shl i64 %h, 32
    %packed = binary or i64 %l, %s
    return i64 %packed
}

function @first(%from : ptr, %bytes : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %packed = call i64 @read(%from, %bytes)
    %tag = convert trunc u8 i64 %packed
    %good = cmp eq u8 %tag, 0
    branch %good, ^value, ^none

  block ^value:
    %down = binary ushr i64 %packed, 8
    %v = convert trunc u32 i64 %down
    %t = binary mul u32 %v, 3
    return u32 %t

  block ^none:
    return u32 7
}

# The record as an optional number: its tag, and the number four bytes on.
function @number(%from : ptr, %bytes : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %packed = call i64 @read(%from, %bytes)
    %tag = convert trunc u8 i64 %packed
    %good = cmp eq u8 %tag, 0
    branch %good, ^some, ^join

  block ^some:
    %down = binary ushr i64 %packed, 8
    %up = binary shl i64 %down, 8
    %with = binary or i64 %up, 1
    jump ^join

  block ^join:
    %option = phi i64 [^entry: 0, ^some: %with]
    %is = convert trunc u8 i64 %option
    %some = cmp eq u8 %is, 1
    branch %some, ^give, ^none

  block ^give:
    %bits = binary ushr i64 %option, 8
    %n = convert trunc u32 i64 %bits
    %wide = convert zext i64 u32 %n
    %moved = binary shl i64 %wide, 32
    %out = binary or i64 %moved, 1
    return i64 %out

  block ^none:
    return i64 0
}

function @whole(%word : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %r = binary ushr i64 %word, 60
    return i64 %r
}

function @kept(%from : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %word = load i64 %from
    %w = call i64 @whole(%word)
    %low = convert trunc u32 i64 %word
    %l = convert zext i64 u32 %low
    %sum = binary add i64 %w, %l
    return i64 %sum
}

function @main() -> i32 {
  slot $bytes : obj<8x8>

  block ^entry:
    %b = addr $bytes
    store i64 1311768467463790320, %b
    %f = call u32 @first(%b, 4)
    %good_f = cmp eq u32 %f, 3493240016
    branch %good_f, ^short, ^bad

  block ^short:
    %s = call u32 @first(%b, 3)
    %good_s = cmp eq u32 %s, 7
    branch %good_s, ^numbers, ^bad

  block ^numbers:
    %n = call i64 @number(%b, 4)
    %good_n = cmp eq i64 %n, -7296712173873528831
    branch %good_n, ^nothing, ^bad

  block ^nothing:
    %z = call i64 @number(%b, 5)
    %good_z = cmp eq i64 %z, 0
    branch %good_z, ^words, ^bad

  block ^words:
    %k = call i64 @kept(%b)
    %good_k = cmp eq i64 %k, 2596069105
    branch %good_k, ^ok, ^bad

  block ^ok:
    return i32 0

  block ^bad:
    return i32 1
}
