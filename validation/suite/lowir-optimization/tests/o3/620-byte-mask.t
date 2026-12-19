global @zeroes : obj<16x16> [storage=readonly, binding=internal] = {
  zero 16
}
global @ones : obj<16x16> [storage=readonly, binding=internal] = {
  i64 72340172838076673
  i64 72340172838076673
}
global @input : obj<16x16> = {
  u8 128
  u8 127
  u8 255
  zero 12
  u8 129
}

function @signs(%p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %bytes = load v128 %p
    %zero = load v128 @zeroes
    %negative = vector pcmpgtb %zero, %bytes
    %bits = vector pmovmskb %negative
    return i32 %bits
}

function @less_than_one(%p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %bytes = load v128 %p
    %one = load v128 @ones
    %le = vector pcmpgtb %one, %bytes
    %bits = vector pmovmskb %le
    return i32 %bits
}

function @observed(%p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %bytes = load v128 %p
    %zero = load volatile v128 @zeroes
    %negative = vector pcmpgtb %zero, %bytes
    %bits = vector pmovmskb %negative
    return i32 %bits
}

function @both(%p : ptr, %out : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %bytes = load v128 %p
    %zero = load v128 @zeroes
    %negative = vector pcmpgtb %zero, %bytes
    %bits = vector pmovmskb %negative
    store v128 %negative, %out
    return i32 %bits
}

function @main() -> i32 [role=entry] {
  slot $flags : obj<16x16>
  block ^entry:
    %p = addr @input
    %a = call i32 @signs(%p)
    %b = call i32 @less_than_one(%p)
    %c = call i32 @observed(%p)
    %out = addr $flags
    %d = call i32 @both(%p, %out)
    %first = load u8 %out
    %lane = convert zext i32 u8 %first
    %lerr = binary xor i32 %lane, 255
    %derr = binary xor i32 %d, 32773
    %aerr = binary xor i32 %a, 32773
    %berr = binary xor i32 %b, 65533
    %cerr = binary xor i32 %c, 32773
    %ab = binary or i32 %aerr, %berr
    %cd = binary or i32 %cerr, %derr
    %masks = binary or i32 %ab, %cd
    %all = binary or i32 %masks, %lerr
    %ok = cmp eq i32 %all, 0
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
