# An enum keeps its tag in the unused values of a length. A `match` asks first
# whether the word is a tag at all, then which one. The first question is only
# another case of the switch: its default.
function @matched(%word : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %tag = binary sub i64 %word, -9223372036854775808
    %own = cmp uge i64 %tag, 7
    branch %own, ^length, ^tagged

  block ^tagged:
    switch %word, ^g, -9223372036854775808:^a, -9223372036854775807:^b, -9223372036854775806:^c, -9223372036854775805:^d, -9223372036854775804:^e, -9223372036854775803:^f

  block ^length:
    return i64 %word

  block ^a:
    %ra = binary mul i64 %y, 3
    return i64 %ra

  block ^b:
    %rb = binary xor i64 %y, 5
    return i64 %rb

  block ^c:
    %rc = binary add i64 %y, 7
    return i64 %rc

  block ^d:
    %rd = binary shl i64 %y, 2
    return i64 %rd

  block ^e:
    %re = binary sub i64 11, %y
    return i64 %re

  block ^f:
    %rf = binary or i64 %y, 64
    return i64 %rf

  block ^g:
    %rg = binary and i64 %y, 9
    return i64 %rg
}

# The tested range begins at the last three values of the type and goes on at
# the first two. All five have a case.
function @around_the_end(%word : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %tag = binary add i64 %word, -9223372036854775805
    %inside = cmp ule i64 %tag, 4
    branch %inside, ^tagged, ^other

  block ^tagged:
    switch %word, ^never, 9223372036854775805:^a, 9223372036854775806:^b, 9223372036854775807:^c, -9223372036854775808:^d, -9223372036854775807:^e

  block ^never:
    return i64 12345

  block ^other:
    return i64 %y

  block ^a:
    %ra = binary mul i64 %y, 3
    return i64 %ra

  block ^b:
    %rb = binary xor i64 %y, 5
    return i64 %rb

  block ^c:
    %rc = binary add i64 %y, 7
    return i64 %rc

  block ^d:
    %rd = binary shl i64 %y, 2
    return i64 %rd

  block ^e:
    %re = binary sub i64 11, %y
    return i64 %re
}

# Here the range holds one value more than the switch has cases, and its
# answer differs from the one outside.
function @one_more(%word : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %inside = cmp ult i64 %word, 7
    branch %inside, ^tagged, ^other

  block ^tagged:
    switch %word, ^within, 0:^a, 1:^b, 2:^c, 3:^d, 4:^e, 5:^f

  block ^within:
    return i64 12345

  block ^other:
    return i64 %y

  block ^a:
    %ra = binary mul i64 %y, 3
    return i64 %ra

  block ^b:
    %rb = binary xor i64 %y, 5
    return i64 %rb

  block ^c:
    %rc = binary add i64 %y, 7
    return i64 %rc

  block ^d:
    %rd = binary shl i64 %y, 2
    return i64 %rd

  block ^e:
    %re = binary sub i64 11, %y
    return i64 %re

  block ^f:
    %rf = binary or i64 %y, 64
    return i64 %rf
}

# The number of the first wrong answer, or 0.
function @main() -> i32 [role=entry] {
  block ^entry:
    jump ^t0
  block ^t0:
    %r0 = call i64 @matched(-9223372036854775808, 10)
    %c0 = cmp eq i64 %r0, 30
    branch %c0, ^t1, ^w0
  block ^w0:
    return i32 1
  block ^t1:
    %r1 = call i64 @matched(-9223372036854775807, 10)
    %c1 = cmp eq i64 %r1, 15
    branch %c1, ^t2, ^w1
  block ^w1:
    return i32 2
  block ^t2:
    %r2 = call i64 @matched(-9223372036854775806, 10)
    %c2 = cmp eq i64 %r2, 17
    branch %c2, ^t3, ^w2
  block ^w2:
    return i32 3
  block ^t3:
    %r3 = call i64 @matched(-9223372036854775805, 10)
    %c3 = cmp eq i64 %r3, 40
    branch %c3, ^t4, ^w3
  block ^w3:
    return i32 4
  block ^t4:
    %r4 = call i64 @matched(-9223372036854775804, 10)
    %c4 = cmp eq i64 %r4, 1
    branch %c4, ^t5, ^w4
  block ^w4:
    return i32 5
  block ^t5:
    %r5 = call i64 @matched(-9223372036854775803, 10)
    %c5 = cmp eq i64 %r5, 74
    branch %c5, ^t6, ^w5
  block ^w5:
    return i32 6
  block ^t6:
    %r6 = call i64 @matched(-9223372036854775802, 10)
    %c6 = cmp eq i64 %r6, 8
    branch %c6, ^t7, ^w6
  block ^w6:
    return i32 7
  block ^t7:
    %r7 = call i64 @matched(-9223372036854775801, 10)
    %c7 = cmp eq i64 %r7, -9223372036854775801
    branch %c7, ^t8, ^w7
  block ^w7:
    return i32 8
  block ^t8:
    %r8 = call i64 @matched(-1, 10)
    %c8 = cmp eq i64 %r8, -1
    branch %c8, ^t9, ^w8
  block ^w8:
    return i32 9
  block ^t9:
    %r9 = call i64 @matched(0, 10)
    %c9 = cmp eq i64 %r9, 0
    branch %c9, ^t10, ^w9
  block ^w9:
    return i32 10
  block ^t10:
    %r10 = call i64 @matched(9223372036854775807, 10)
    %c10 = cmp eq i64 %r10, 9223372036854775807
    branch %c10, ^t11, ^w10
  block ^w10:
    return i32 11
  block ^t11:
    %r11 = call i64 @around_the_end(9223372036854775804, 10)
    %c11 = cmp eq i64 %r11, 10
    branch %c11, ^t12, ^w11
  block ^w11:
    return i32 12
  block ^t12:
    %r12 = call i64 @around_the_end(9223372036854775805, 10)
    %c12 = cmp eq i64 %r12, 30
    branch %c12, ^t13, ^w12
  block ^w12:
    return i32 13
  block ^t13:
    %r13 = call i64 @around_the_end(9223372036854775806, 10)
    %c13 = cmp eq i64 %r13, 15
    branch %c13, ^t14, ^w13
  block ^w13:
    return i32 14
  block ^t14:
    %r14 = call i64 @around_the_end(9223372036854775807, 10)
    %c14 = cmp eq i64 %r14, 17
    branch %c14, ^t15, ^w14
  block ^w14:
    return i32 15
  block ^t15:
    %r15 = call i64 @around_the_end(-9223372036854775808, 10)
    %c15 = cmp eq i64 %r15, 40
    branch %c15, ^t16, ^w15
  block ^w15:
    return i32 16
  block ^t16:
    %r16 = call i64 @around_the_end(-9223372036854775807, 10)
    %c16 = cmp eq i64 %r16, 1
    branch %c16, ^t17, ^w16
  block ^w16:
    return i32 17
  block ^t17:
    %r17 = call i64 @around_the_end(-9223372036854775806, 10)
    %c17 = cmp eq i64 %r17, 10
    branch %c17, ^t18, ^w17
  block ^w17:
    return i32 18
  block ^t18:
    %r18 = call i64 @around_the_end(0, 10)
    %c18 = cmp eq i64 %r18, 10
    branch %c18, ^t19, ^w18
  block ^w18:
    return i32 19
  block ^t19:
    %r19 = call i64 @one_more(0, 10)
    %c19 = cmp eq i64 %r19, 30
    branch %c19, ^t20, ^w19
  block ^w19:
    return i32 20
  block ^t20:
    %r20 = call i64 @one_more(1, 10)
    %c20 = cmp eq i64 %r20, 15
    branch %c20, ^t21, ^w20
  block ^w20:
    return i32 21
  block ^t21:
    %r21 = call i64 @one_more(2, 10)
    %c21 = cmp eq i64 %r21, 17
    branch %c21, ^t22, ^w21
  block ^w21:
    return i32 22
  block ^t22:
    %r22 = call i64 @one_more(3, 10)
    %c22 = cmp eq i64 %r22, 40
    branch %c22, ^t23, ^w22
  block ^w22:
    return i32 23
  block ^t23:
    %r23 = call i64 @one_more(4, 10)
    %c23 = cmp eq i64 %r23, 1
    branch %c23, ^t24, ^w23
  block ^w23:
    return i32 24
  block ^t24:
    %r24 = call i64 @one_more(5, 10)
    %c24 = cmp eq i64 %r24, 74
    branch %c24, ^t25, ^w24
  block ^w24:
    return i32 25
  block ^t25:
    %r25 = call i64 @one_more(6, 10)
    %c25 = cmp eq i64 %r25, 12345
    branch %c25, ^t26, ^w25
  block ^w25:
    return i32 26
  block ^t26:
    %r26 = call i64 @one_more(7, 10)
    %c26 = cmp eq i64 %r26, 10
    branch %c26, ^t27, ^w26
  block ^w26:
    return i32 27
  block ^t27:
    %r27 = call i64 @one_more(-1, 10)
    %c27 = cmp eq i64 %r27, 10
    branch %c27, ^t28, ^w27
  block ^w27:
    return i32 28
  block ^t28:
    %r28 = call i64 @one_more(-9223372036854775808, 10)
    %c28 = cmp eq i64 %r28, 10
    branch %c28, ^passed, ^w28
  block ^w28:
    return i32 29
  block ^passed:
    return i32 0
}
