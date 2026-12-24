# Values that take a way through another type and come back. @turn rotates a
# word whose right shift is done in 64 bits: the low half of the shift of a
# zero-extended word is the shift of the word. @weight uses the bits of a
# loaded integer as a float, so the load can have that type. In @both the
# integer is needed too.

function @turn(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %up = binary shl u32 %x, 5
    %wide = convert zext i64 u32 %x
    %over = binary ushr i64 %wide, 27
    %down = convert trunc u32 i64 %over
    %r = binary or u32 %up, %down
    return u32 %r
}

function @weight(%at : ptr, %scale : f32) -> f32 [no_inline=yes] {
  block ^entry:
    %word = load u32 %at
    %value = copy f32 %word
    %r = binary mul f32 %value, %scale
    return f32 %r
}

function @both(%at : ptr, %out : ptr) -> f32 [no_inline=yes] {
  block ^entry:
    %word = load u32 %at
    %value = copy f32 %word
    %exponent = binary ushr u32 %word, 23
    store u32 %exponent, %out
    %r = binary add f32 %value, %value
    return f32 %r
}

function @main() -> i32 {
  slot $number : obj<4x4>
  slot $part : obj<4x4>

  block ^entry:
    %t = call u32 @turn(2309737967)
    %good_t = cmp eq u32 %t, 897170929
    branch %good_t, ^load, ^bad

  block ^load:
    %n = addr $number
    store u32 1075838976, %n
    %w = call f32 @weight(%n, 2.0)
    %good_w = cmp eq f32 %w, 5.0
    branch %good_w, ^double, ^bad

  block ^double:
    %p = addr $part
    %d = call f32 @both(%n, %p)
    %good_d = cmp eq f32 %d, 5.0
    %stored = load u32 %p
    %good_p = cmp eq u32 %stored, 128
    branch %good_d, ^stored, ^bad

  block ^stored:
    branch %good_p, ^ok, ^bad

  block ^ok:
    return i32 0

  block ^bad:
    return i32 1
}
