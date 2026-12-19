# The high bit is a tag. The other 31 bits plus one cannot wrap.
function @decode(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %tag = binary and u32 %x, 2147483648
    branch %tag, ^tagged, ^empty
  block ^tagged:
    %low = binary and u32 %x, 2147483647
    %id = binary add u32 %low, 1
    branch %id, ^done, ^fail
  block ^done:
    return u32 %id
  block ^fail:
    return u32 42
  block ^empty:
    return u32 0
}

# At the maximum payload this bias really does wrap to zero.
function @wrap(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %low = binary and u32 %x, 2147483647
    %id = binary add u32 %low, 2147483649
    branch %id, ^done, ^zero
  block ^done:
    return u32 %id
  block ^zero:
    return u32 17
}

# A select can already be present before branch simplification.
function @wide(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %set = binary and i64 %x, -9223372036854775808
    %low = binary and i64 %x, 9223372036854775807
    %id = binary add i64 %low, 7
    %v = select i64 %set, %id, 0
    return i64 %v
}

# The tested bit belongs to a different word.
function @separate(%tag : i64, %x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %set = binary and i64 %tag, -9223372036854775808
    %low = binary and i64 %x, 9223372036854775807
    %id = binary add i64 %low, 7
    %v = select i64 %set, %id, 0
    return i64 %v
}

# Neither the value with bit 1 set nor its predecessor can be zero.
function @forced(%x : u8) -> u8 [no_inline=yes] {
  block ^entry:
    %marked = binary or u8 %x, 2
    branch %marked, ^step, ^zero
  block ^step:
    %prev = binary sub u8 %marked, 1
    branch %prev, ^done, ^zero
  block ^done:
    return u8 %prev
  block ^zero:
    return u8 42
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call u32 @decode(2147483647)
    %b = call u32 @decode(2147483648)
    %c = call u32 @decode(4294967295)
    %d = call u32 @wrap(4294967295)
    %e = call u32 @wrap(0)
    %f = call i64 @separate(-9223372036854775808, 4)
    %g = call i64 @separate(0, -9223372036854775808)
    %h = call u8 @forced(0)
    %i = call i64 @wide(-1)
    %j = call i64 @wide(5)
    %ok9 = cmp eq i64 %i, -9223372036854775802
    %ok10 = cmp eq i64 %j, 0
    %wide = binary and i1 %ok9, %ok10
    %ok1 = cmp eq u32 %a, 0
    %ok2 = cmp eq u32 %b, 1
    %ok3 = cmp eq u32 %c, 2147483648
    %ok4 = cmp eq u32 %d, 17
    %ok5 = cmp eq u32 %e, 2147483649
    %ok6 = cmp eq i64 %f, 11
    %ok7 = cmp eq i64 %g, 0
    %ok8 = cmp eq u8 %h, 1
    %ab = binary and i1 %ok1, %ok2
    %cd = binary and i1 %ok3, %ok4
    %ef = binary and i1 %ok5, %ok6
    %gh = binary and i1 %ok7, %ok8
    %abcd = binary and i1 %ab, %cd
    %efgh = binary and i1 %ef, %gh
    %both = binary and i1 %abcd, %efgh
    %ok = binary and i1 %both, %wide
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
