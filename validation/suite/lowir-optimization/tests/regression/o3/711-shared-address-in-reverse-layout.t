# The last guard dominates the successful read but follows it in the text.
# A shared address moved into that guard must still precede its uses.
global @packet : obj<8x1> = {
  u8 1
  u8 42
  u8 1
  u8 1
  u8 0
  u8 93
  u8 1
  u8 1
}

function @read_byte(%base : ptr, %offset : i64) -> u8 [no_inline=yes] {
  block ^entry:
    %p = index u8 %base, %offset
    %last = load u8 %p
    branch %last, ^middle, ^missing
  block ^read:
    %data = index i8 %p, -2
    %value = load u8 %data
    return u8 %value
  block ^first:
    %head = index i8 %p, -3
    %a = load u8 %head
    branch %a, ^read, ^missing
  block ^middle:
    %tail = index i8 %p, -1
    %b = load u8 %tail
    branch %b, ^first, ^missing
  block ^missing:
    return u8 0
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %hit = call u8 @read_byte(@packet, 3)
    %miss = call u8 @read_byte(@packet, 7)
    %delta = binary xor u8 %hit, 42
    %bad = binary or u8 %delta, %miss
    %code = convert zext i32 u8 %bad
    return i32 %code
}
