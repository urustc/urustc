# A callee folded with a call's constants is copied and simplified once for
# each set of constants, and every call that hands it the same set takes that
# copy or that failure. @fill multiplies by %kind sixty times. With kind 0
# every product is zero and the body is a load, an addition and a store; with
# kind 8 nothing folds and the copy is too large to go inline. Twenty callers
# pass 8, between two that pass 0: the failure is found once, the twenty do
# not use up the attempts a callee may fail in one inline wave, and both
# callers that pass 0 get their folded copy. @main checks every caller
# against what the source computes.
global @eight : obj<8x8> [binding=internal] = {
  i64 8
}
global @four : obj<8x8> [binding=internal] = {
  i64 4
}
function @fill(%out : ptr, %count : i64, %kind : i64) -> void [binding=internal] {
  block ^entry:
    %v = load volatile i64 %out
    %x0 = binary mul i64 %count, %kind
    %y1 = binary mul i64 %x0, %kind
    %x1 = binary add i64 %y1, %count
    %y2 = binary mul i64 %x1, %kind
    %x2 = binary add i64 %y2, %count
    %y3 = binary mul i64 %x2, %kind
    %x3 = binary add i64 %y3, %count
    %y4 = binary mul i64 %x3, %kind
    %x4 = binary add i64 %y4, %count
    %y5 = binary mul i64 %x4, %kind
    %x5 = binary add i64 %y5, %count
    %y6 = binary mul i64 %x5, %kind
    %x6 = binary add i64 %y6, %count
    %y7 = binary mul i64 %x6, %kind
    %x7 = binary add i64 %y7, %count
    %y8 = binary mul i64 %x7, %kind
    %x8 = binary add i64 %y8, %count
    %y9 = binary mul i64 %x8, %kind
    %x9 = binary add i64 %y9, %count
    %y10 = binary mul i64 %x9, %kind
    %x10 = binary add i64 %y10, %count
    %y11 = binary mul i64 %x10, %kind
    %x11 = binary add i64 %y11, %count
    %y12 = binary mul i64 %x11, %kind
    %x12 = binary add i64 %y12, %count
    %y13 = binary mul i64 %x12, %kind
    %x13 = binary add i64 %y13, %count
    %y14 = binary mul i64 %x13, %kind
    %x14 = binary add i64 %y14, %count
    %y15 = binary mul i64 %x14, %kind
    %x15 = binary add i64 %y15, %count
    %y16 = binary mul i64 %x15, %kind
    %x16 = binary add i64 %y16, %count
    %y17 = binary mul i64 %x16, %kind
    %x17 = binary add i64 %y17, %count
    %y18 = binary mul i64 %x17, %kind
    %x18 = binary add i64 %y18, %count
    %y19 = binary mul i64 %x18, %kind
    %x19 = binary add i64 %y19, %count
    %y20 = binary mul i64 %x19, %kind
    %x20 = binary add i64 %y20, %count
    %y21 = binary mul i64 %x20, %kind
    %x21 = binary add i64 %y21, %count
    %y22 = binary mul i64 %x21, %kind
    %x22 = binary add i64 %y22, %count
    %y23 = binary mul i64 %x22, %kind
    %x23 = binary add i64 %y23, %count
    %y24 = binary mul i64 %x23, %kind
    %x24 = binary add i64 %y24, %count
    %y25 = binary mul i64 %x24, %kind
    %x25 = binary add i64 %y25, %count
    %y26 = binary mul i64 %x25, %kind
    %x26 = binary add i64 %y26, %count
    %y27 = binary mul i64 %x26, %kind
    %x27 = binary add i64 %y27, %count
    %y28 = binary mul i64 %x27, %kind
    %x28 = binary add i64 %y28, %count
    %y29 = binary mul i64 %x28, %kind
    %x29 = binary add i64 %y29, %count
    %y30 = binary mul i64 %x29, %kind
    %x30 = binary add i64 %y30, %count
    %y31 = binary mul i64 %x30, %kind
    %x31 = binary add i64 %y31, %count
    %y32 = binary mul i64 %x31, %kind
    %x32 = binary add i64 %y32, %count
    %y33 = binary mul i64 %x32, %kind
    %x33 = binary add i64 %y33, %count
    %y34 = binary mul i64 %x33, %kind
    %x34 = binary add i64 %y34, %count
    %y35 = binary mul i64 %x34, %kind
    %x35 = binary add i64 %y35, %count
    %y36 = binary mul i64 %x35, %kind
    %x36 = binary add i64 %y36, %count
    %y37 = binary mul i64 %x36, %kind
    %x37 = binary add i64 %y37, %count
    %y38 = binary mul i64 %x37, %kind
    %x38 = binary add i64 %y38, %count
    %y39 = binary mul i64 %x38, %kind
    %x39 = binary add i64 %y39, %count
    %y40 = binary mul i64 %x39, %kind
    %x40 = binary add i64 %y40, %count
    %y41 = binary mul i64 %x40, %kind
    %x41 = binary add i64 %y41, %count
    %y42 = binary mul i64 %x41, %kind
    %x42 = binary add i64 %y42, %count
    %y43 = binary mul i64 %x42, %kind
    %x43 = binary add i64 %y43, %count
    %y44 = binary mul i64 %x43, %kind
    %x44 = binary add i64 %y44, %count
    %y45 = binary mul i64 %x44, %kind
    %x45 = binary add i64 %y45, %count
    %y46 = binary mul i64 %x45, %kind
    %x46 = binary add i64 %y46, %count
    %y47 = binary mul i64 %x46, %kind
    %x47 = binary add i64 %y47, %count
    %y48 = binary mul i64 %x47, %kind
    %x48 = binary add i64 %y48, %count
    %y49 = binary mul i64 %x48, %kind
    %x49 = binary add i64 %y49, %count
    %y50 = binary mul i64 %x49, %kind
    %x50 = binary add i64 %y50, %count
    %y51 = binary mul i64 %x50, %kind
    %x51 = binary add i64 %y51, %count
    %y52 = binary mul i64 %x51, %kind
    %x52 = binary add i64 %y52, %count
    %y53 = binary mul i64 %x52, %kind
    %x53 = binary add i64 %y53, %count
    %y54 = binary mul i64 %x53, %kind
    %x54 = binary add i64 %y54, %count
    %y55 = binary mul i64 %x54, %kind
    %x55 = binary add i64 %y55, %count
    %y56 = binary mul i64 %x55, %kind
    %x56 = binary add i64 %y56, %count
    %y57 = binary mul i64 %x56, %kind
    %x57 = binary add i64 %y57, %count
    %y58 = binary mul i64 %x57, %kind
    %x58 = binary add i64 %y58, %count
    %y59 = binary mul i64 %x58, %kind
    %x59 = binary add i64 %y59, %count
    %y60 = binary mul i64 %x59, %kind
    %x60 = binary add i64 %y60, %count
    %r = binary add i64 %v, %x60
    store i64 %r, %out
    return void
}
function @first(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 100
    call void @fill(%out, %m, 0)
    return void
}
function @mid1(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 1
    call void @fill(%out, %m, 8)
    return void
}
function @mid2(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 2
    call void @fill(%out, %m, 8)
    return void
}
function @mid3(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 3
    call void @fill(%out, %m, 8)
    return void
}
function @mid4(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 4
    call void @fill(%out, %m, 8)
    return void
}
function @mid5(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 5
    call void @fill(%out, %m, 8)
    return void
}
function @mid6(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 6
    call void @fill(%out, %m, 8)
    return void
}
function @mid7(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 7
    call void @fill(%out, %m, 8)
    return void
}
function @mid8(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 8
    call void @fill(%out, %m, 8)
    return void
}
function @mid9(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 9
    call void @fill(%out, %m, 8)
    return void
}
function @mid10(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 10
    call void @fill(%out, %m, 8)
    return void
}
function @mid11(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 11
    call void @fill(%out, %m, 8)
    return void
}
function @mid12(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 12
    call void @fill(%out, %m, 8)
    return void
}
function @mid13(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 13
    call void @fill(%out, %m, 8)
    return void
}
function @mid14(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 14
    call void @fill(%out, %m, 8)
    return void
}
function @mid15(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 15
    call void @fill(%out, %m, 8)
    return void
}
function @mid16(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 16
    call void @fill(%out, %m, 8)
    return void
}
function @mid17(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 17
    call void @fill(%out, %m, 8)
    return void
}
function @mid18(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 18
    call void @fill(%out, %m, 8)
    return void
}
function @mid19(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 19
    call void @fill(%out, %m, 8)
    return void
}
function @mid20(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 20
    call void @fill(%out, %m, 8)
    return void
}
function @last(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 200
    call void @fill(%out, %m, 0)
    return void
}
function @main() -> i32 [binding=strong] {
  slot $s0 : i64
  slot $s1 : i64
  slot $s2 : i64
  slot $s3 : i64
  slot $s4 : i64
  slot $s5 : i64
  slot $s6 : i64
  slot $s7 : i64
  slot $s8 : i64
  slot $s9 : i64
  slot $s10 : i64
  slot $s11 : i64
  slot $s12 : i64
  slot $s13 : i64
  slot $s14 : i64
  slot $s15 : i64
  slot $s16 : i64
  slot $s17 : i64
  slot $s18 : i64
  slot $s19 : i64
  slot $s20 : i64
  slot $s21 : i64
  slot $w1 : i64
  slot $w20 : i64

  block ^entry:
    %p0 = addr $s0
    store i64 5, %p0
    %p1 = addr $s1
    store i64 5, %p1
    %p2 = addr $s2
    store i64 5, %p2
    %p3 = addr $s3
    store i64 5, %p3
    %p4 = addr $s4
    store i64 5, %p4
    %p5 = addr $s5
    store i64 5, %p5
    %p6 = addr $s6
    store i64 5, %p6
    %p7 = addr $s7
    store i64 5, %p7
    %p8 = addr $s8
    store i64 5, %p8
    %p9 = addr $s9
    store i64 5, %p9
    %p10 = addr $s10
    store i64 5, %p10
    %p11 = addr $s11
    store i64 5, %p11
    %p12 = addr $s12
    store i64 5, %p12
    %p13 = addr $s13
    store i64 5, %p13
    %p14 = addr $s14
    store i64 5, %p14
    %p15 = addr $s15
    store i64 5, %p15
    %p16 = addr $s16
    store i64 5, %p16
    %p17 = addr $s17
    store i64 5, %p17
    %p18 = addr $s18
    store i64 5, %p18
    %p19 = addr $s19
    store i64 5, %p19
    %p20 = addr $s20
    store i64 5, %p20
    %p21 = addr $s21
    store i64 5, %p21
    %q1 = addr $w1
    store i64 5, %q1
    %q20 = addr $w20
    store i64 5, %q20
    %n = load volatile i64 @four
    %k = load volatile i64 @eight
    call void @first(%p0, %n)
    call void @mid1(%p1, %n)
    call void @mid2(%p2, %n)
    call void @mid3(%p3, %n)
    call void @mid4(%p4, %n)
    call void @mid5(%p5, %n)
    call void @mid6(%p6, %n)
    call void @mid7(%p7, %n)
    call void @mid8(%p8, %n)
    call void @mid9(%p9, %n)
    call void @mid10(%p10, %n)
    call void @mid11(%p11, %n)
    call void @mid12(%p12, %n)
    call void @mid13(%p13, %n)
    call void @mid14(%p14, %n)
    call void @mid15(%p15, %n)
    call void @mid16(%p16, %n)
    call void @mid17(%p17, %n)
    call void @mid18(%p18, %n)
    call void @mid19(%p19, %n)
    call void @mid20(%p20, %n)
    call void @last(%p21, %n)
    %m1 = binary add i64 %n, 1
    call void @fill(%q1, %m1, %k)
    %m20 = binary add i64 %n, 20
    call void @fill(%q20, %m20, %k)
    %a = load i64 $s0
    %b = load i64 $s21
    %c1 = load i64 $s1
    %c20 = load i64 $s20
    %d1 = load i64 $w1
    %d20 = load i64 $w20
    %wa = binary add i64 %n, 105
    %wb = binary add i64 %n, 205
    %e0 = binary xor i64 %a, %wa
    %e1 = binary xor i64 %b, %wb
    %e2 = binary xor i64 %c1, %d1
    %e3 = binary xor i64 %c20, %d20
    %f0 = binary or i64 %e0, %e1
    %f1 = binary or i64 %e2, %e3
    %f = binary or i64 %f0, %f1
    %bad = cmp ne i64 %f, 0
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
