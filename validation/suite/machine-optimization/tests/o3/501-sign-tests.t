# The zero and sign decisions can share flags from the same register.
function @classify(%x : u32) -> i32 [no_inline=yes] {
  block ^entry:
    %zero = cmp eq u32 %x, 0
    branch %zero, ^empty, ^sign
  block ^sign:
    %bit = binary and u32 %x, 2147483648
    branch %bit, ^negative, ^positive
  block ^positive:
    return i32 5
  block ^negative:
    return i32 7
  block ^empty:
    return i32 11
}

# A change in register width changes the sign bit.
function @byte(%x : u32) -> i32 [no_inline=yes] {
  block ^entry:
    %zero = cmp eq u32 %x, 0
    branch %zero, ^empty, ^sign
  block ^sign:
    %small = convert trunc u8 u32 %x
    %bit = binary and u8 %small, 128
    %clear = cmp eq u8 %bit, 0
    %out = convert zext i32 i1 %clear
    return i32 %out
  block ^empty:
    return i32 13
}

# The intervening call clobbers the flags.
function @invert(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %v = binary xor u32 %x, 2147483648
    return u32 %v
}
function @changed(%x : u32) -> i32 [no_inline=yes] {
  block ^entry:
    %zero = cmp eq u32 %x, 0
    branch %zero, ^empty, ^sign
  block ^sign:
    %new = call u32 @invert(%x)
    %bit = binary and u32 %new, 2147483648
    %result = select i32 %bit, 17, 19
    return i32 %result
  block ^empty:
    return i32 23
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call i32 @classify(0)
    %b = call i32 @classify(2147483647)
    %c = call i32 @classify(2147483648)
    %d = call i32 @byte(128)
    %e = call i32 @byte(2147483648)
    %f = call i32 @changed(1)
    %g = call i32 @changed(2147483648)
    %aa = cmp eq i32 %a, 11
    %bb = cmp eq i32 %b, 5
    %cc = cmp eq i32 %c, 7
    %dd = cmp eq i32 %d, 0
    %ee = cmp eq i32 %e, 1
    %ff = cmp eq i32 %f, 17
    %gg = cmp eq i32 %g, 19
    %r1 = binary and i64 %aa, %bb
    %r2 = binary and i64 %r1, %cc
    %r3 = binary and i64 %r2, %dd
    %r4 = binary and i64 %r3, %ee
    %r5 = binary and i64 %r4, %ff
    %ok = binary and i64 %r5, %gg
    branch %ok, ^yes, ^no
  block ^yes:
    return i32 0
  block ^no:
    return i32 1
}
