# The signs of 16 bytes, taken from the comparison 0 > byte. The zero is a
# constant that is reached through its address.

global @zeroes : obj<16x16> [storage=readonly, binding=internal] = {
  zero 16
}
global @table : obj<32x16> [storage=readonly, binding=internal] = {
  zero 16
  i64 72340172838076673
  i64 72340172838076673
}
global @limit : obj<16x16> [binding=internal] = {
  zero 16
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
    %where = addr @zeroes
    %zero = load v128 %where
    %bytes = load v128 %p
    %negative = vector pcmpgtb %zero, %bytes
    %bits = vector pmovmskb %negative
    return i32 %bits
}

# One zero for all rounds.
function @count_signs(%p : ptr, %rounds : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %where = addr @zeroes
    %zero = load v128 %where
    jump ^test

  block ^test:
    %left = phi i64 [^entry: %rounds, ^body: %less]
    %sum = phi i64 [^entry: 0, ^body: %more]
    branch %left, ^body, ^done

  block ^body:
    %bytes = load volatile v128 %p
    %negative = vector pcmpgtb %zero, %bytes
    %bits = vector pmovmskb %negative
    %wide = convert zext i64 i32 %bits
    %more = binary add i64 %sum, %wide
    %less = binary sub i64 %left, 1
    jump ^test

  block ^done:
    return i64 %sum
}

# The second half of the table is not zero.
function @further_on(%p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %start = addr @table
    %where = index u8 %start, 16
    %ones = load v128 %where
    %bytes = load v128 %p
    %small = vector pcmpgtb %ones, %bytes
    %bits = vector pmovmskb %small
    return i32 %bits
}

# Somebody writes this global.
function @below_limit(%p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %where = addr @limit
    %limit = load v128 %where
    %bytes = load v128 %p
    %small = vector pcmpgtb %limit, %bytes
    %bits = vector pmovmskb %small
    return i32 %bits
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %p = addr @input
    %limit = addr @limit
    store i64 72340172838076673, %limit
    %a = call i32 @signs(%p)
    %b = call i64 @count_signs(%p, 3)
    %c = call i32 @further_on(%p)
    %d = call i32 @below_limit(%p)
    %a_wrong = cmp ne i32 %a, 32773
    branch %a_wrong, ^x1, ^b2
  block ^b2:
    %b_wrong = cmp ne i64 %b, 98319
    branch %b_wrong, ^x2, ^b3
  block ^b3:
    %c_wrong = cmp ne i32 %c, 65533
    branch %c_wrong, ^x3, ^b4
  block ^b4:
    %d_wrong = cmp ne i32 %d, 33021
    branch %d_wrong, ^x4, ^good
  block ^good:
    return i32 0
  block ^x1:
    return i32 1
  block ^x2:
    return i32 2
  block ^x3:
    return i32 3
  block ^x4:
    return i32 4
}
