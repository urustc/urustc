# A view of some words is their address and their count, packed in one integer.
# @digest is too large to go inline, and every call states the count: two calls
# have 4 words and three have 16. Two bodies are enough, and each knows its
# count. @unknown gets a count at run time, so @scan has to cut it out.

function @digest(%view : i128, %seed : i64) -> i64 [binding=internal] {
  block ^entry:
    %low = convert trunc i64 i128 %view
    %data = copy ptr %low
    %high = binary ushr i128 %view, 64
    %count = convert trunc i64 i128 %high
    %few = cmp ult i64 %count, 8
    branch %few, ^small, ^large

  block ^small:
    jump ^loop0

  block ^loop0:
    %i0 = phi i64 [^small: 0, ^loop0: %next0]
    %s0_0 = phi i64 [^small: %seed, ^loop0: %s0_36]
    %at0 = index i64 %data, %i0
    %x0 = load i64 %at0
    %m0_0 = binary mul i64 %s0_0, 3
    %h0_0 = binary ushr i64 %m0_0, 7
    %s0_1 = binary xor i64 %h0_0, %x0
    %m0_1 = binary add i64 %s0_1, 5
    %h0_1 = binary ushr i64 %m0_1, 8
    %s0_2 = binary xor i64 %h0_1, %x0
    %m0_2 = binary mul i64 %s0_2, 7
    %h0_2 = binary ushr i64 %m0_2, 9
    %s0_3 = binary xor i64 %h0_2, %x0
    %m0_3 = binary add i64 %s0_3, 9
    %h0_3 = binary ushr i64 %m0_3, 10
    %s0_4 = binary xor i64 %h0_3, %x0
    %m0_4 = binary mul i64 %s0_4, 11
    %h0_4 = binary ushr i64 %m0_4, 11
    %s0_5 = binary xor i64 %h0_4, %x0
    %m0_5 = binary add i64 %s0_5, 13
    %h0_5 = binary ushr i64 %m0_5, 12
    %s0_6 = binary xor i64 %h0_5, %x0
    %m0_6 = binary mul i64 %s0_6, 15
    %h0_6 = binary ushr i64 %m0_6, 13
    %s0_7 = binary xor i64 %h0_6, %x0
    %m0_7 = binary add i64 %s0_7, 17
    %h0_7 = binary ushr i64 %m0_7, 14
    %s0_8 = binary xor i64 %h0_7, %x0
    %m0_8 = binary mul i64 %s0_8, 19
    %h0_8 = binary ushr i64 %m0_8, 15
    %s0_9 = binary xor i64 %h0_8, %x0
    %m0_9 = binary add i64 %s0_9, 21
    %h0_9 = binary ushr i64 %m0_9, 16
    %s0_10 = binary xor i64 %h0_9, %x0
    %m0_10 = binary mul i64 %s0_10, 23
    %h0_10 = binary ushr i64 %m0_10, 17
    %s0_11 = binary xor i64 %h0_10, %x0
    %m0_11 = binary add i64 %s0_11, 25
    %h0_11 = binary ushr i64 %m0_11, 18
    %s0_12 = binary xor i64 %h0_11, %x0
    %m0_12 = binary mul i64 %s0_12, 27
    %h0_12 = binary ushr i64 %m0_12, 19
    %s0_13 = binary xor i64 %h0_12, %x0
    %m0_13 = binary add i64 %s0_13, 29
    %h0_13 = binary ushr i64 %m0_13, 20
    %s0_14 = binary xor i64 %h0_13, %x0
    %m0_14 = binary mul i64 %s0_14, 31
    %h0_14 = binary ushr i64 %m0_14, 21
    %s0_15 = binary xor i64 %h0_14, %x0
    %m0_15 = binary add i64 %s0_15, 33
    %h0_15 = binary ushr i64 %m0_15, 22
    %s0_16 = binary xor i64 %h0_15, %x0
    %m0_16 = binary mul i64 %s0_16, 35
    %h0_16 = binary ushr i64 %m0_16, 23
    %s0_17 = binary xor i64 %h0_16, %x0
    %m0_17 = binary add i64 %s0_17, 37
    %h0_17 = binary ushr i64 %m0_17, 24
    %s0_18 = binary xor i64 %h0_17, %x0
    %m0_18 = binary mul i64 %s0_18, 39
    %h0_18 = binary ushr i64 %m0_18, 25
    %s0_19 = binary xor i64 %h0_18, %x0
    %m0_19 = binary add i64 %s0_19, 41
    %h0_19 = binary ushr i64 %m0_19, 26
    %s0_20 = binary xor i64 %h0_19, %x0
    %m0_20 = binary mul i64 %s0_20, 43
    %h0_20 = binary ushr i64 %m0_20, 27
    %s0_21 = binary xor i64 %h0_20, %x0
    %m0_21 = binary add i64 %s0_21, 45
    %h0_21 = binary ushr i64 %m0_21, 28
    %s0_22 = binary xor i64 %h0_21, %x0
    %m0_22 = binary mul i64 %s0_22, 47
    %h0_22 = binary ushr i64 %m0_22, 29
    %s0_23 = binary xor i64 %h0_22, %x0
    %m0_23 = binary add i64 %s0_23, 49
    %h0_23 = binary ushr i64 %m0_23, 7
    %s0_24 = binary xor i64 %h0_23, %x0
    %m0_24 = binary mul i64 %s0_24, 51
    %h0_24 = binary ushr i64 %m0_24, 8
    %s0_25 = binary xor i64 %h0_24, %x0
    %m0_25 = binary add i64 %s0_25, 53
    %h0_25 = binary ushr i64 %m0_25, 9
    %s0_26 = binary xor i64 %h0_25, %x0
    %m0_26 = binary mul i64 %s0_26, 55
    %h0_26 = binary ushr i64 %m0_26, 10
    %s0_27 = binary xor i64 %h0_26, %x0
    %m0_27 = binary add i64 %s0_27, 57
    %h0_27 = binary ushr i64 %m0_27, 11
    %s0_28 = binary xor i64 %h0_27, %x0
    %m0_28 = binary mul i64 %s0_28, 59
    %h0_28 = binary ushr i64 %m0_28, 12
    %s0_29 = binary xor i64 %h0_28, %x0
    %m0_29 = binary add i64 %s0_29, 61
    %h0_29 = binary ushr i64 %m0_29, 13
    %s0_30 = binary xor i64 %h0_29, %x0
    %m0_30 = binary mul i64 %s0_30, 63
    %h0_30 = binary ushr i64 %m0_30, 14
    %s0_31 = binary xor i64 %h0_30, %x0
    %m0_31 = binary add i64 %s0_31, 65
    %h0_31 = binary ushr i64 %m0_31, 15
    %s0_32 = binary xor i64 %h0_31, %x0
    %m0_32 = binary mul i64 %s0_32, 67
    %h0_32 = binary ushr i64 %m0_32, 16
    %s0_33 = binary xor i64 %h0_32, %x0
    %m0_33 = binary add i64 %s0_33, 69
    %h0_33 = binary ushr i64 %m0_33, 17
    %s0_34 = binary xor i64 %h0_33, %x0
    %m0_34 = binary mul i64 %s0_34, 71
    %h0_34 = binary ushr i64 %m0_34, 18
    %s0_35 = binary xor i64 %h0_34, %x0
    %m0_35 = binary add i64 %s0_35, 73
    %h0_35 = binary ushr i64 %m0_35, 19
    %s0_36 = binary xor i64 %h0_35, %x0
    %next0 = binary add i64 %i0, 1
    %more0 = cmp ult i64 %next0, %count
    branch %more0, ^loop0, ^done0

  block ^done0:
    return i64 %s0_36

  block ^large:
    jump ^loop1

  block ^loop1:
    %i1 = phi i64 [^large: 0, ^loop1: %next1]
    %s1_0 = phi i64 [^large: %seed, ^loop1: %s1_36]
    %at1 = index i64 %data, %i1
    %x1 = load i64 %at1
    %m1_0 = binary xor i64 %s1_0, 3
    %h1_0 = binary ushr i64 %m1_0, 7
    %s1_1 = binary add i64 %h1_0, %x1
    %m1_1 = binary mul i64 %s1_1, 5
    %h1_1 = binary ushr i64 %m1_1, 8
    %s1_2 = binary add i64 %h1_1, %x1
    %m1_2 = binary xor i64 %s1_2, 7
    %h1_2 = binary ushr i64 %m1_2, 9
    %s1_3 = binary add i64 %h1_2, %x1
    %m1_3 = binary mul i64 %s1_3, 9
    %h1_3 = binary ushr i64 %m1_3, 10
    %s1_4 = binary add i64 %h1_3, %x1
    %m1_4 = binary xor i64 %s1_4, 11
    %h1_4 = binary ushr i64 %m1_4, 11
    %s1_5 = binary add i64 %h1_4, %x1
    %m1_5 = binary mul i64 %s1_5, 13
    %h1_5 = binary ushr i64 %m1_5, 12
    %s1_6 = binary add i64 %h1_5, %x1
    %m1_6 = binary xor i64 %s1_6, 15
    %h1_6 = binary ushr i64 %m1_6, 13
    %s1_7 = binary add i64 %h1_6, %x1
    %m1_7 = binary mul i64 %s1_7, 17
    %h1_7 = binary ushr i64 %m1_7, 14
    %s1_8 = binary add i64 %h1_7, %x1
    %m1_8 = binary xor i64 %s1_8, 19
    %h1_8 = binary ushr i64 %m1_8, 15
    %s1_9 = binary add i64 %h1_8, %x1
    %m1_9 = binary mul i64 %s1_9, 21
    %h1_9 = binary ushr i64 %m1_9, 16
    %s1_10 = binary add i64 %h1_9, %x1
    %m1_10 = binary xor i64 %s1_10, 23
    %h1_10 = binary ushr i64 %m1_10, 17
    %s1_11 = binary add i64 %h1_10, %x1
    %m1_11 = binary mul i64 %s1_11, 25
    %h1_11 = binary ushr i64 %m1_11, 18
    %s1_12 = binary add i64 %h1_11, %x1
    %m1_12 = binary xor i64 %s1_12, 27
    %h1_12 = binary ushr i64 %m1_12, 19
    %s1_13 = binary add i64 %h1_12, %x1
    %m1_13 = binary mul i64 %s1_13, 29
    %h1_13 = binary ushr i64 %m1_13, 20
    %s1_14 = binary add i64 %h1_13, %x1
    %m1_14 = binary xor i64 %s1_14, 31
    %h1_14 = binary ushr i64 %m1_14, 21
    %s1_15 = binary add i64 %h1_14, %x1
    %m1_15 = binary mul i64 %s1_15, 33
    %h1_15 = binary ushr i64 %m1_15, 22
    %s1_16 = binary add i64 %h1_15, %x1
    %m1_16 = binary xor i64 %s1_16, 35
    %h1_16 = binary ushr i64 %m1_16, 23
    %s1_17 = binary add i64 %h1_16, %x1
    %m1_17 = binary mul i64 %s1_17, 37
    %h1_17 = binary ushr i64 %m1_17, 24
    %s1_18 = binary add i64 %h1_17, %x1
    %m1_18 = binary xor i64 %s1_18, 39
    %h1_18 = binary ushr i64 %m1_18, 25
    %s1_19 = binary add i64 %h1_18, %x1
    %m1_19 = binary mul i64 %s1_19, 41
    %h1_19 = binary ushr i64 %m1_19, 26
    %s1_20 = binary add i64 %h1_19, %x1
    %m1_20 = binary xor i64 %s1_20, 43
    %h1_20 = binary ushr i64 %m1_20, 27
    %s1_21 = binary add i64 %h1_20, %x1
    %m1_21 = binary mul i64 %s1_21, 45
    %h1_21 = binary ushr i64 %m1_21, 28
    %s1_22 = binary add i64 %h1_21, %x1
    %m1_22 = binary xor i64 %s1_22, 47
    %h1_22 = binary ushr i64 %m1_22, 29
    %s1_23 = binary add i64 %h1_22, %x1
    %m1_23 = binary mul i64 %s1_23, 49
    %h1_23 = binary ushr i64 %m1_23, 7
    %s1_24 = binary add i64 %h1_23, %x1
    %m1_24 = binary xor i64 %s1_24, 51
    %h1_24 = binary ushr i64 %m1_24, 8
    %s1_25 = binary add i64 %h1_24, %x1
    %m1_25 = binary mul i64 %s1_25, 53
    %h1_25 = binary ushr i64 %m1_25, 9
    %s1_26 = binary add i64 %h1_25, %x1
    %m1_26 = binary xor i64 %s1_26, 55
    %h1_26 = binary ushr i64 %m1_26, 10
    %s1_27 = binary add i64 %h1_26, %x1
    %m1_27 = binary mul i64 %s1_27, 57
    %h1_27 = binary ushr i64 %m1_27, 11
    %s1_28 = binary add i64 %h1_27, %x1
    %m1_28 = binary xor i64 %s1_28, 59
    %h1_28 = binary ushr i64 %m1_28, 12
    %s1_29 = binary add i64 %h1_28, %x1
    %m1_29 = binary mul i64 %s1_29, 61
    %h1_29 = binary ushr i64 %m1_29, 13
    %s1_30 = binary add i64 %h1_29, %x1
    %m1_30 = binary xor i64 %s1_30, 63
    %h1_30 = binary ushr i64 %m1_30, 14
    %s1_31 = binary add i64 %h1_30, %x1
    %m1_31 = binary mul i64 %s1_31, 65
    %h1_31 = binary ushr i64 %m1_31, 15
    %s1_32 = binary add i64 %h1_31, %x1
    %m1_32 = binary xor i64 %s1_32, 67
    %h1_32 = binary ushr i64 %m1_32, 16
    %s1_33 = binary add i64 %h1_32, %x1
    %m1_33 = binary mul i64 %s1_33, 69
    %h1_33 = binary ushr i64 %m1_33, 17
    %s1_34 = binary add i64 %h1_33, %x1
    %m1_34 = binary xor i64 %s1_34, 71
    %h1_34 = binary ushr i64 %m1_34, 18
    %s1_35 = binary add i64 %h1_34, %x1
    %m1_35 = binary mul i64 %s1_35, 73
    %h1_35 = binary ushr i64 %m1_35, 19
    %s1_36 = binary add i64 %h1_35, %x1
    %next1 = binary add i64 %i1, 1
    %more1 = cmp ult i64 %next1, %count
    branch %more1, ^loop1, ^done1

  block ^done1:
    return i64 %s1_36
}

function @known(%data : ptr, %seed : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %a = index i64 %data, 0
    %b = index i64 %data, 1
    %c = index i64 %data, 2
    %d = index i64 %data, 3
    %e = index i64 %data, 4
    %aw = copy i64 %a
    %al = convert zext i128 i64 %aw
    %av = binary or i128 %al, 73786976294838206464
    %bw = copy i64 %b
    %bl = convert zext i128 i64 %bw
    %bv = binary or i128 %bl, 295147905179352825856
    %cw = copy i64 %c
    %cl = convert zext i128 i64 %cw
    %cv = binary or i128 %cl, 73786976294838206464
    %dw = copy i64 %d
    %dl = convert zext i128 i64 %dw
    %dv = binary or i128 %dl, 295147905179352825856
    %ew = copy i64 %e
    %el = convert zext i128 i64 %ew
    %ev = binary or i128 %el, 295147905179352825856
    %r0 = call i64 @digest(%av, %seed)
    %r1 = call i64 @digest(%bv, %r0)
    %r2 = call i64 @digest(%cv, %r1)
    %r3 = call i64 @digest(%dv, %r2)
    %r4 = call i64 @digest(%ev, %r3)
    return i64 %r4
}

function @scan(%view : i128, %word : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %low = convert trunc i64 i128 %view
    %data = copy ptr %low
    %high = binary ushr i128 %view, 64
    %count = convert trunc i64 i128 %high
    jump ^loop

  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %s = phi i64 [^entry: 0, ^loop: %sum]
    %at = index i64 %data, %i
    %x = load i64 %at
    %m = binary mul i64 %x, %word
    %sum = binary xor i64 %s, %m
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, %count
    branch %more, ^loop, ^done

  block ^done:
    return i64 %sum
}

function @unknown(%data : ptr, %count : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %w = copy i64 %data
    %l = convert zext i128 i64 %w
    %c = convert zext i128 i64 %count
    %h = binary shl i128 %c, 64
    %v = binary or i128 %l, %h
    %a = call i64 @scan(%v, 3)
    %b = call i64 @scan(%v, 5)
    %r = binary add i64 %a, %b
    return i64 %r
}

function @main() -> i32 [role=entry] {
  slot $words : obj<160x8>
  block ^entry:
    %p = addr $words
    jump ^fill

  block ^fill:
    %i = phi i64 [^entry: 0, ^fill: %next]
    %x = phi i64 [^entry: 1, ^fill: %y]
    %at = index i64 %p, %i
    store i64 %x, %at
    %m = binary mul i64 %x, 6364136223846793005
    %y = binary add i64 %m, 1442695040888963407
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, 20
    branch %more, ^fill, ^test

  block ^test:
    %k = call i64 @known(%p, 7)
    %u = call i64 @unknown(%p, 20)
    %good_k = cmp eq i64 %k, -6961183884093777735
    %good_u = cmp eq i64 %u, 3402053537144916804
    %both = binary and i64 %good_k, %good_u
    %bad = cmp eq i64 %both, 0
    return i32 %bad
}
