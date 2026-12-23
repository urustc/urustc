# A record of small fields travels in one integer: bits 0 to 7 hold an outer
# tag, 8 to 15 an inner tag and 16 to 23 a byte. The inner record is read
# out first and the byte from it, which is one field of the whole.

function @spaces(%first : ptr, %count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^test

  block ^test:
    %i = phi i64 [^entry: 0, ^next: %i_next]
    %n = phi i64 [^entry: 0, ^next: %n_next]
    %more = cmp ult i64 %i, %count
    branch %more, ^next, ^done

  block ^next:
    %at = index u8 %first, %i
    %byte = load u8 %at
    %wide = convert zext i64 u8 %byte
    %placed = binary shl i64 %wide, 16
    %record = binary or i64 %placed, 256
    %down = binary ushr i64 %record, 8
    %inner = convert trunc u16 i64 %down
    %value = binary ushr u16 %inner, 8
    %found = cmp eq u16 %value, 32
    %one = convert zext i64 i1 %found
    %n_next = binary add i64 %n, %one
    %i_next = binary add i64 %i, 1
    jump ^test

  block ^done:
    return i64 %n
}

# Another field above the inner record is no part of the byte.
function @below_another(%tag : u8, %byte : u8, %above : u16) -> u16 [no_inline=yes] {
  block ^entry:
    %tag_wide = convert zext i64 u8 %tag
    %byte_wide = convert zext i64 u8 %byte
    %above_wide = convert zext i64 u16 %above
    %tag_placed = binary shl i64 %tag_wide, 8
    %byte_placed = binary shl i64 %byte_wide, 16
    %above_placed = binary shl i64 %above_wide, 24
    %two = binary or i64 %tag_placed, %byte_placed
    %record = binary or i64 %two, %above_placed
    %down = binary ushr i64 %record, 8
    %inner = convert trunc u16 i64 %down
    %value = binary ushr u16 %inner, 8
    return u16 %value
}

# What is above the inner record is not known here and has to go.
function @unknown(%record : i64) -> u16 [no_inline=yes] {
  block ^entry:
    %down = binary ushr i64 %record, 8
    %inner = convert trunc u16 i64 %down
    %value = binary ushr u16 %inner, 8
    return u16 %value
}

global @text : obj<9x1> [storage=readonly, binding=internal] = {
  u8 97
  u8 32
  u8 98
  u8 32
  u8 32
  u8 99
  u8 160
  u8 0
  u8 32
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %text = addr @text
    %spaces = call i64 @spaces(%text, 9)
    %spaces_bad = cmp ne i64 %spaces, 4
    branch %spaces_bad, ^one, ^second

  block ^second:
    %byte = call u16 @below_another(255, 129, 65535)
    %byte_bad = cmp ne u16 %byte, 129
    branch %byte_bad, ^two, ^third

  block ^third:
    %value = call u16 @unknown(-8454657)
    %value_bad = cmp ne u16 %value, 126
    branch %value_bad, ^three, ^good

  block ^good:
    return i32 0

  block ^one:
    return i32 1

  block ^two:
    return i32 2

  block ^three:
    return i32 3
}
