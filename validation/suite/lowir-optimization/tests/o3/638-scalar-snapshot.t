# The error byte is copied to a separate object before being read.
function @decode(%x : u8, %why : u8) -> u32 [no_inline=yes] {
  slot $error_byte : obj<1x1>
  slot $a : obj<2x1>
  slot $b : obj<2x1>
  block ^entry:
    %p = addr $a
    %c = cmp eq u8 %x, 0
    branch %c, ^ok, ^next
  block ^ok:
    store u16 0, %p
    jump ^read
  block ^next:
    %d = cmp eq u8 %x, 1
    branch %d, ^yes, ^bad
  block ^yes:
    store u16 256, %p
    jump ^read
  block ^bad:
    store u8 1, %p
    %hi = index u8 %p, 1
    store u8 %why, %hi
    jump ^read
  block ^read:
    %q = addr $b
    copyobj 2x1 %p, %q
    %tag = load u8 $b
    %good = cmp eq u8 %tag, 0
    branch %good, ^test, ^error
  block ^test:
    %r = index u8 %q, 1
    %v = load i1 %r
    %z = convert zext u32 i1 %v
    return u32 %z
  block ^error:
    %s = index u8 %q, 1
    %eaddr = addr $error_byte
    copyobj 1x1 %s, %eaddr
    %w = load u8 %eaddr
    %t = convert zext u32 u8 %w
    %err = binary add u32 %t, 256
    return u32 %err
}

# Save a full scalar, then change the original. Both reads must
# observe the saved value even if the first is forwarded.
function @snapshot(%p : ptr) -> u32 [no_inline=yes] {
  slot $saved : obj<4x4>
  block ^entry:
    %q = addr $saved
    copyobj 4x4 %p, %q
    %first = load u32 %q
    store volatile u32 7, %p
    %again = load u32 %q
    %sum = binary add u32 %first, %again
    return u32 %sum
}

# A byte read does not cover the high byte of the copy.
function @part(%p : ptr) -> u32 [no_inline=yes] {
  slot $word : obj<2x1>
  block ^entry:
    %q = addr $word
    copyobj 2x1 %p, %q
    %low = load u8 %q
    store volatile u8 0, %p
    %hi = index u8 %q, 1
    %high = load volatile u8 %hi
    %a = convert zext u32 u8 %low
    %b = convert zext u32 u8 %high
    %total = binary add u32 %a, %b
    return u32 %total
}

function @main() -> i32 [role=entry] {
  slot $data : obj<4x4>
  block ^entry:
    %p = addr $data
    %a = call u32 @decode(0, 17)
    %b = call u32 @decode(1, 89)
    %c = call u32 @decode(2, 255)
    store u32 31, %p
    %d = call u32 @snapshot(%p)
    %e = load u32 %p
    store u16 513, %p
    %f = call u32 @part(%p)
    %aa = cmp eq u32 %a, 0
    %bb = cmp eq u32 %b, 1
    %cc = cmp eq u32 %c, 511
    %dd = cmp eq u32 %d, 62
    %ee = cmp eq u32 %e, 7
    %ff = cmp eq u32 %f, 3
    %ab = binary and i64 %aa, %bb
    %cd = binary and i64 %cc, %dd
    %ef = binary and i64 %ee, %ff
    %abcd = binary and i64 %ab, %cd
    %ok = binary and i64 %abcd, %ef
    branch %ok, ^yes, ^no
  block ^yes:
    return i32 0
  block ^no:
    return i32 1
}
