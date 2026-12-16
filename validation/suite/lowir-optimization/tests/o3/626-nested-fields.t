# Each word is little endian. Only the second byte reaches the caller.
global @a : u32 = 305419896
global @b : u32 = 3405691582
global @c : u32 = 1432778632

function @field(%p : ptr, %q : ptr, %r : ptr, %i : u32) -> u8 [no_inline=yes] {
  block ^entry:
    branch %i, ^choose, ^first
  block ^first:
    %x = load u32 %p
    jump ^done
  block ^choose:
    %one = cmp eq u32 %i, 1
    branch %one, ^second, ^third
  block ^second:
    %y = load u32 %q
    jump ^inner
  block ^third:
    %z = load u32 %r
    jump ^inner
  block ^inner:
    %w = phi u32 [^second: %y, ^third: %z]
    jump ^done
  block ^done:
    %v = phi u32 [^first: %x, ^inner: %w]
    %high = binary ushr u32 %v, 8
    %byte = convert trunc u8 u32 %high
    return u8 %byte
}

function @observed(%p : ptr, %q : ptr, %r : ptr, %i : u32) -> u8 [no_inline=yes] {
  block ^entry:
    branch %i, ^choose, ^first
  block ^first:
    %x = load u32 %p
    jump ^done
  block ^choose:
    %one = cmp eq u32 %i, 1
    branch %one, ^second, ^third
  block ^second:
    %y = load volatile u32 %q
    jump ^inner
  block ^third:
    %z = load u32 %r
    jump ^inner
  block ^inner:
    %w = phi u32 [^second: %y, ^third: %z]
    jump ^done
  block ^done:
    %v = phi u32 [^first: %x, ^inner: %w]
    %high = binary ushr u32 %v, 8
    %byte = convert trunc u8 u32 %high
    return u8 %byte
}

# Only the selected pointer is valid.
function @main() -> i32 [role=entry] {
  block ^entry:
    %x = call u8 @field(@a, 0, 0, 0)
    %y = call u8 @field(0, @b, 0, 1)
    %z = call u8 @field(0, 0, @c, 2)
    %w = call u8 @observed(0, @b, 0, 1)
    %ok1 = cmp eq u8 %x, 86
    %ok2 = cmp eq u8 %y, 186
    %ok3 = cmp eq u8 %z, 119
    %ok4 = cmp eq u8 %w, 186
    %xy = binary and i1 %ok1, %ok2
    %zw = binary and i1 %ok3, %ok4
    %ok = binary and i1 %xy, %zw
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
