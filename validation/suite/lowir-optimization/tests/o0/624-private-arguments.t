# Relay is both a reader and a caller. Specializing its mode removes a
# branch before the leaf's unused argument is dropped from the surviving call.
function @relay(%p : ptr, %mode : u32, %bias : u32) -> u32 [binding=internal, no_inline=yes] {
  slot $pair : obj<8x4>
  block ^entry:
    %x = load u32 %p
    %q = index u8 %p, 4
    %y = load u32 %q
    %fast = cmp eq u32 %mode, 9
    branch %fast, ^apply, ^fallback

  block ^apply:
    %a = addr $pair
    store u32 %x, %a
    %b = index u8 %a, 4
    store u32 %y, %b
    %discard = binary xor u32 %x, %bias
    %z = call u32 @leaf(%a, 5, %discard)
    return u32 %z

  block ^fallback:
    return u32 %bias
}

function @leaf(%p : ptr, %factor : u32, %unused : u32) -> u32 [binding=internal, no_inline=yes] {
  block ^entry:
    %x = load u32 %p
    %q = index u8 %p, 4
    %y = load u32 %q
    %prod = binary mul u32 %x, %factor
    %v = binary add u32 %prod, %y
    return u32 %v
}

function @combine(%x : u32, %y : u32) -> u32 [no_inline=yes] {
  slot $a : obj<8x4>
  slot $b : obj<8x4>
  block ^entry:
    %a = addr $a
    store u32 %x, %a
    %p = index u8 %a, 4
    store u32 %y, %p
    %first = call u32 @relay(%a, 9, %x)
    %b = addr $b
    store u32 %y, %b
    %q = index u8 %b, 4
    store u32 %x, %q
    %second = call u32 @relay(%b, 9, %y)
    %diff = binary sub u32 %first, %second
    return u32 %diff
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %u = call u32 @combine(10, 3)
    %v = call u32 @combine(3, 10)
    %a = cmp eq u32 %u, 28
    %b = cmp eq u32 %v, 4294967268
    %ok = binary and i1 %a, %b
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
