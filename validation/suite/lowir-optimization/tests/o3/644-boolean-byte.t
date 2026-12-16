# A successful predicate returns a byte containing a boolean. The error
# check after the join cannot fire, but the earlier error exit is live.
function @check(%x : u32, %limit : u32) -> u32 [no_inline=yes] {
  slot $out : obj<1x1>
  slot $in : obj<1x1>
  block ^entry:
    %bad = cmp eq u32 %x, 255
    branch %bad, ^error, ^test
  block ^test:
    %zero = cmp eq u32 %x, 0
    branch %zero, ^join, ^compare
  block ^compare:
    %lt = cmp ult u32 %x, %limit
    %bit = convert trunc i1 i64 %lt
    store i1 %bit, $out
    %byte = load u8 $out
    jump ^join
  block ^join:
    %tag = phi u8 [^test: 0, ^compare: %byte]
    %ok = cmp ne u8 %tag, 2
    branch %ok, ^read, ^error
  block ^read:
    store u8 %tag, $in
    %value = load i1 $in
    %yes = cmp eq i1 %value, 1
    branch %yes, ^keep, ^other
  block ^other:
    %no = cmp eq i1 %value, 0
    branch %no, ^skip, ^error
  block ^keep:
    return u32 1
  block ^skip:
    return u32 0
  block ^error:
    return u32 99
}

# Here the byte can be 2. Reading the low bit does not change the byte.
function @decode(%x : u8) -> u32 [no_inline=yes] {
  slot $raw : obj<1x1>
  block ^entry:
    store u8 %x, $raw
    %bit = load i1 $raw
    %byte = load u8 $raw
    %error = cmp eq u8 %byte, 2
    %low = convert zext u32 i1 %bit
    %result = select u32 %error, 99, %low
    return u32 %result
}

# An i1 store also truncates a wider operand before writing a full byte.
function @write_bit(%v : u32) -> u32 [no_inline=yes] {
  slot $flag : obj<1x1>
  block ^entry:
    store i1 %v, $flag
    %byte = load u8 $flag
    %r = convert zext u32 u8 %byte
    return u32 %r
}

function @main() -> i32 {
  block ^entry:
    %a = call u32 @check(0, 5)
    %b = call u32 @check(4, 5)
    %c = call u32 @check(5, 5)
    %d = call u32 @check(255, 256)
    %e = call u32 @decode(2)
    %f = call u32 @decode(254)
    %g = call u32 @decode(255)
    %h = call u32 @write_bit(254)
    %i = call u32 @write_bit(255)
    %odd = binary xor u32 %i, 1
    %stored = binary or u32 %odd, %h
    %same = binary xor u32 %d, %e
    %errors = binary xor u32 %d, 99
    %low = binary xor u32 %g, 1
    %high = binary xor u32 %b, 1
    %ab = binary or u32 %a, %high
    %cd = binary or u32 %c, %errors
    %ef = binary or u32 %same, %f
    %abcd = binary or u32 %ab, %cd
    %efg = binary or u32 %ef, %low
    %loaded = binary or u32 %abcd, %efg
    %rc = binary or u32 %loaded, %stored
    %status = copy i32 %rc
    return i32 %status
}
