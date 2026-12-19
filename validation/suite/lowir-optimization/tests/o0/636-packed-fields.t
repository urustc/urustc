# Both tags represent present values. Neither state represents an error.
function @choose(%x : u32, %flag : u32) -> i32 [no_inline=yes] {
  block ^entry:
    %a = cmp ult u32 %x, 12
    branch %a, ^yes, ^no
  block ^yes:
    %l = binary mul u32 %x, 23
    jump ^join
  block ^no:
    %r = binary xor u32 %x, 19
    jump ^join
  block ^join:
    %tag = phi u8 [^yes: 1, ^no: 2]
    %n = phi u32 [^yes: %l, ^no: %r]
    %missing = cmp eq u8 %tag, 0
    %state = select u8 %flag, 127, 1
    %err = cmp eq u8 %state, 255
    %reject = binary or u8 %missing, %err
    %r0 = select u32 %reject, 0, %n
    %out = copy i32 %r0
    return i32 %out
}

# The byte is packed in the inner word. The last flag is packed
# separately after the word has been widened.
function @rank(%lo : u8, %rank : u8, %extra : i1) -> u8 [no_inline=yes] {
  block ^entry:
    %a = convert zext u32 u8 %lo
    %b = convert zext u32 u8 %rank
    %c = binary shl u32 %b, 8
    %d = binary or u32 %a, %c
    %word = convert zext i64 u32 %d
    %flag = convert zext i64 i1 %extra
    %high = binary shl i64 %flag, 32
    %packed = binary or i64 %word, %high
    %shifted = binary ushr i64 %packed, 8
    %out = convert trunc u8 i64 %shifted
    return u8 %out
}

function @flag(%word : u32, %extra : i1) -> i1 [no_inline=yes] {
  block ^entry:
    %low = convert zext i64 u32 %word
    %flag = convert zext i64 i1 %extra
    %high = binary shl i64 %flag, 32
    %packed = binary or i64 %low, %high
    %shifted = binary ushr i64 %packed, 32
    %out = convert trunc i1 i64 %shifted
    return i1 %out
}

# Both inputs may contribute to the extracted byte.
function @overlap(%word : u32, %rank : u8) -> u8 [no_inline=yes] {
  block ^entry:
    %b = convert zext u32 u8 %rank
    %c = binary shl u32 %b, 8
    %d = binary or u32 %word, %c
    %e = binary ushr u32 %d, 8
    %out = convert trunc u8 u32 %e
    return u8 %out
}

# The signed comparison gives different answers on the two arms.
function @negative(%flag : u32) -> i1 [no_inline=yes] {
  block ^entry:
    %v = select i32 %flag, -1, 1
    %sign = cmp lt i32 %v, 0
    return i1 %sign
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call i32 @choose(5, 1)
    %b = call i32 @choose(16, 0)
    %c = call u8 @rank(255, 174, 1)
    %d = call i1 @flag(4294967295, 0)
    %e = call i1 @flag(0, 1)
    %f = call u8 @overlap(32768, 9)
    %g = call i1 @negative(1)
    %h = call i1 @negative(0)
    %aa = cmp eq i32 %a, 115
    %bb = cmp eq i32 %b, 3
    %cc = cmp eq u8 %c, 174
    %dd = cmp eq i1 %d, 0
    %ff = cmp eq u8 %f, 137
    %hh = cmp eq i1 %h, 0
    %ok1 = binary and i64 %aa, %bb
    %ok2 = binary and i64 %cc, %dd
    %ok3 = binary and i64 %e, %ff
    %ok4 = binary and i64 %g, %hh
    %ok5 = binary and i64 %ok1, %ok2
    %ok6 = binary and i64 %ok3, %ok4
    %ok = binary and i64 %ok5, %ok6
    branch %ok, ^yes, ^no
  block ^yes:
    return i32 0
  block ^no:
    return i32 1
}
