# A callee that is given constants by a wrapper is folded with them and goes
# inline, in whichever inline wave the constants reach the call. @fill is one
# block: a volatile load and sixty operations on its two number parameters,
# too many to go inline as they stand and with no path to cut for a partial
# copy. @wrap hands it one constant. Once @wrap is inline in @user both numbers
# are constants and the sixty operations are one literal. In @other and @third
# one number is unknown, and the sixty operations stay in one function that
# both call. @main checks that all three compute the same value.
global @seed : obj<8x8> [binding=internal] = {
  i64 7
}
global @four : obj<8x8> [binding=internal] = {
  i64 4
}
function @fill(%out : ptr, %count : i64, %kind : i64) -> void [binding=internal] {
  block ^entry:
    %v = load volatile i64 @seed
    %x0 = binary mul i64 %count, %kind
    %y1 = binary xor i64 %x0, %kind
    %x1 = binary add i64 %y1, 8
    %y2 = binary mul i64 %x1, %count
    %x2 = binary add i64 %y2, 15
    %y3 = binary add i64 %x2, %kind
    %x3 = binary add i64 %y3, 22
    %y4 = binary xor i64 %x3, %count
    %x4 = binary add i64 %y4, 29
    %y5 = binary mul i64 %x4, %kind
    %x5 = binary add i64 %y5, 36
    %y6 = binary add i64 %x5, %count
    %x6 = binary add i64 %y6, 43
    %y7 = binary xor i64 %x6, %kind
    %x7 = binary add i64 %y7, 50
    %y8 = binary mul i64 %x7, %count
    %x8 = binary add i64 %y8, 57
    %y9 = binary add i64 %x8, %kind
    %x9 = binary add i64 %y9, 64
    %y10 = binary xor i64 %x9, %count
    %x10 = binary add i64 %y10, 71
    %y11 = binary mul i64 %x10, %kind
    %x11 = binary add i64 %y11, 78
    %y12 = binary add i64 %x11, %count
    %x12 = binary add i64 %y12, 85
    %y13 = binary xor i64 %x12, %kind
    %x13 = binary add i64 %y13, 92
    %y14 = binary mul i64 %x13, %count
    %x14 = binary add i64 %y14, 99
    %y15 = binary add i64 %x14, %kind
    %x15 = binary add i64 %y15, 106
    %y16 = binary xor i64 %x15, %count
    %x16 = binary add i64 %y16, 113
    %y17 = binary mul i64 %x16, %kind
    %x17 = binary add i64 %y17, 120
    %y18 = binary add i64 %x17, %count
    %x18 = binary add i64 %y18, 127
    %y19 = binary xor i64 %x18, %kind
    %x19 = binary add i64 %y19, 134
    %y20 = binary mul i64 %x19, %count
    %x20 = binary add i64 %y20, 141
    %y21 = binary add i64 %x20, %kind
    %x21 = binary add i64 %y21, 148
    %y22 = binary xor i64 %x21, %count
    %x22 = binary add i64 %y22, 155
    %y23 = binary mul i64 %x22, %kind
    %x23 = binary add i64 %y23, 162
    %y24 = binary add i64 %x23, %count
    %x24 = binary add i64 %y24, 169
    %y25 = binary xor i64 %x24, %kind
    %x25 = binary add i64 %y25, 176
    %y26 = binary mul i64 %x25, %count
    %x26 = binary add i64 %y26, 183
    %y27 = binary add i64 %x26, %kind
    %x27 = binary add i64 %y27, 190
    %y28 = binary xor i64 %x27, %count
    %x28 = binary add i64 %y28, 197
    %y29 = binary mul i64 %x28, %kind
    %x29 = binary add i64 %y29, 204
    %y30 = binary add i64 %x29, %count
    %x30 = binary add i64 %y30, 211
    %y31 = binary xor i64 %x30, %kind
    %x31 = binary add i64 %y31, 218
    %y32 = binary mul i64 %x31, %count
    %x32 = binary add i64 %y32, 225
    %y33 = binary add i64 %x32, %kind
    %x33 = binary add i64 %y33, 232
    %y34 = binary xor i64 %x33, %count
    %x34 = binary add i64 %y34, 239
    %y35 = binary mul i64 %x34, %kind
    %x35 = binary add i64 %y35, 246
    %y36 = binary add i64 %x35, %count
    %x36 = binary add i64 %y36, 253
    %y37 = binary xor i64 %x36, %kind
    %x37 = binary add i64 %y37, 260
    %y38 = binary mul i64 %x37, %count
    %x38 = binary add i64 %y38, 267
    %y39 = binary add i64 %x38, %kind
    %x39 = binary add i64 %y39, 274
    %y40 = binary xor i64 %x39, %count
    %x40 = binary add i64 %y40, 281
    %y41 = binary mul i64 %x40, %kind
    %x41 = binary add i64 %y41, 288
    %y42 = binary add i64 %x41, %count
    %x42 = binary add i64 %y42, 295
    %y43 = binary xor i64 %x42, %kind
    %x43 = binary add i64 %y43, 302
    %y44 = binary mul i64 %x43, %count
    %x44 = binary add i64 %y44, 309
    %y45 = binary add i64 %x44, %kind
    %x45 = binary add i64 %y45, 316
    %y46 = binary xor i64 %x45, %count
    %x46 = binary add i64 %y46, 323
    %y47 = binary mul i64 %x46, %kind
    %x47 = binary add i64 %y47, 330
    %y48 = binary add i64 %x47, %count
    %x48 = binary add i64 %y48, 337
    %y49 = binary xor i64 %x48, %kind
    %x49 = binary add i64 %y49, 344
    %y50 = binary mul i64 %x49, %count
    %x50 = binary add i64 %y50, 351
    %y51 = binary add i64 %x50, %kind
    %x51 = binary add i64 %y51, 358
    %y52 = binary xor i64 %x51, %count
    %x52 = binary add i64 %y52, 365
    %y53 = binary mul i64 %x52, %kind
    %x53 = binary add i64 %y53, 372
    %y54 = binary add i64 %x53, %count
    %x54 = binary add i64 %y54, 379
    %y55 = binary xor i64 %x54, %kind
    %x55 = binary add i64 %y55, 386
    %y56 = binary mul i64 %x55, %count
    %x56 = binary add i64 %y56, 393
    %y57 = binary add i64 %x56, %kind
    %x57 = binary add i64 %y57, 400
    %y58 = binary xor i64 %x57, %count
    %x58 = binary add i64 %y58, 407
    %y59 = binary mul i64 %x58, %kind
    %x59 = binary add i64 %y59, 414
    %y60 = binary add i64 %x59, %count
    %x60 = binary add i64 %y60, 421
    %r = binary add i64 %v, %x60
    store i64 %r, %out
    return void
}
function @wrap(%out : ptr, %count : i64) -> void [binding=internal] {
  block ^entry:
    call void @fill(%out, %count, 8)
    return void
}
function @user(%out : ptr) -> void [no_inline=yes] {
  block ^entry:
    call void @wrap(%out, 4)
    return void
}
function @other(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    call void @wrap(%out, %n)
    return void
}
function @third(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 1
    call void @wrap(%out, %m)
    return void
}
function @main() -> i32 {
  slot $a : i64
  slot $b : i64
  slot $c : i64

  block ^entry:
    %pa = addr $a
    %pb = addr $b
    %pc = addr $c
    %n = load volatile i64 @four
    call void @user(%pa)
    call void @other(%pb, %n)
    %less = binary sub i64 %n, 1
    call void @third(%pc, %less)
    %va = load i64 $a
    %vb = load i64 $b
    %vc = load i64 $c
    %d1 = binary xor i64 %va, %vb
    %d2 = binary xor i64 %va, %vc
    %d = binary or i64 %d1, %d2
    %bad = cmp ne i64 %d, 0
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
