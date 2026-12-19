# Only a valid layout can reach recover. The failed tag has two exits,
# both unreachable. Keep the two payloads from the successful edge.
function @recover(%bytes : i64, %header : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %rounded = binary add i64 %bytes, 15
    %wrap = cmp ult i64 %rounded, %bytes
    branch %wrap, ^join, ^add
  block ^add:
    %offset = binary and i64 %rounded, -16
    %size = binary add i64 %offset, %header
    %overflow = cmp ult i64 %size, %offset
    branch %overflow, ^join, ^limit
  block ^limit:
    %large = cmp ugt i64 %size, 9223372036854775792
    branch %large, ^bad, ^join
  block ^bad:
    jump ^join
  block ^join:
    %a = phi i64 [^entry: 0, ^add: 0, ^bad: 0, ^limit: %offset]
    %b = phi i64 [^entry: 0, ^add: 0, ^bad: 0, ^limit: %size]
    %tag = phi i64 [^entry: 0, ^add: 0, ^bad: 0, ^limit: 1]
    %byte = convert trunc u8 i64 %tag
    branch %tag, ^ok, ^check
  block ^check:
    %none = cmp eq u8 %byte, 0
    branch %none, ^absent, ^invalid
  block ^absent:
    unreachable
  block ^invalid:
    unreachable
  block ^ok:
    %answer = binary xor i64 %a, %b
    return i64 %answer
}

# Here the failed tag is observable.
function @checked(%bytes : i64, %header : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %rounded = binary add i64 %bytes, 15
    %wrap = cmp ult i64 %rounded, %bytes
    branch %wrap, ^join, ^add
  block ^add:
    %offset = binary and i64 %rounded, -16
    %size = binary add i64 %offset, %header
    %overflow = cmp ult i64 %size, %offset
    branch %overflow, ^join, ^limit
  block ^limit:
    %large = cmp ugt i64 %size, 9223372036854775792
    branch %large, ^bad, ^join
  block ^bad:
    jump ^join
  block ^join:
    %a = phi i64 [^entry: 0, ^add: 0, ^bad: 0, ^limit: %offset]
    %b = phi i64 [^entry: 0, ^add: 0, ^bad: 0, ^limit: %size]
    %tag = phi i64 [^entry: 0, ^add: 0, ^bad: 0, ^limit: 1]
    %byte = convert trunc u8 i64 %tag
    branch %tag, ^ok, ^check
  block ^check:
    %none = cmp eq u8 %byte, 0
    branch %none, ^absent, ^invalid
  block ^absent:
    return i64 -1
  block ^invalid:
    unreachable
  block ^ok:
    %answer = binary xor i64 %a, %b
    return i64 %answer
}

function @main() -> i32 {
  block ^entry:
    %x = call i64 @recover(19, 35)
    %y = call i64 @checked(19, 35)
    %a = call i64 @checked(-1, 0)
    %b = call i64 @checked(16, -1)
    %c = call i64 @checked(16, 9223372036854775792)
    %p = binary xor i64 %x, 99
    %q = binary xor i64 %y, 99
    %r = binary or i64 %p, %q
    %s = binary and i64 %a, %b
    %t = binary and i64 %s, %c
    %u = binary add i64 %t, 1
    %v = binary or i64 %r, %u
    %bad = cmp ne i64 %v, 0
    %status = convert zext i32 i1 %bad
    return i32 %status
}
