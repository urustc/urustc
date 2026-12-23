# Three texts reach one call. The last two have the same length, which each
# arm spells for itself. Choosing between them needs a select for the address
# alone, so the test of the second one takes no branch.

global @end : obj<1x1> [storage=readonly, binding=internal] = {
  u8 97
}
global @red : obj<3x1> [storage=readonly, binding=internal] = {
  u8 114
  u8 101
  u8 100
}
global @sky : obj<3x1> [storage=readonly, binding=internal] = {
  u8 115
  u8 107
  u8 121
}

function @measure(%text : ptr, %len : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %last = binary sub i64 %len, 1
    %at = index u8 %text, %last
    %byte = load u8 %at
    %wide = convert zext i64 u8 %byte
    %high = binary mul i64 %len, 1000
    %code = binary add i64 %high, %wide
    return i64 %code
}

function @pick(%x : u8) -> i64 [no_inline=yes] {
  block ^entry:
    %zero = cmp eq u8 %x, 0
    branch %zero, ^first, ^rest
  block ^first:
    %end = addr @end
    jump ^join
  block ^rest:
    %one = cmp eq u8 %x, 1
    branch %one, ^second, ^other
  block ^second:
    %red = addr @red
    jump ^join
  block ^other:
    %sky = addr @sky
    jump ^join
  block ^join:
    %text = phi ptr [^first: %end, ^second: %red, ^other: %sky]
    %len = phi i64 [^first: 1, ^second: 3, ^other: 3]
    %code = call i64 @measure(%text, %len)
    return i64 %code
}

function @main() -> i32 {
  block ^entry:
    %a = call i64 @pick(0)
    %b = call i64 @pick(1)
    %c = call i64 @pick(200)
    %a_bad = cmp ne i64 %a, 1097
    %b_bad = cmp ne i64 %b, 3100
    %c_bad = cmp ne i64 %c, 3121
    %ab = binary or i64 %a_bad, %b_bad
    %any = binary or i64 %ab, %c_bad
    %status = convert trunc i32 i64 %any
    return i32 %status
}
