# An instruction has an operation code from 0 to 39, and @length_of tells how
# many bytes it takes. The front end asks for one code after the other, so the
# last one is known after 40 comparisons. All of them ask about the same word:
# one switch answers them, however long the chain is. A chain of 40 must not
# become several switches, one behind the other.
# @length_or_next has the same chain, but one test in the middle asks about
# another word. The switches on both sides of it stay apart.

function @length_of(%code : u32) -> i64 [binding=internal, no_inline=yes] {
  block ^is_0:
    %c0 = cmp eq u32 %code, 0
    branch %c0, ^one, ^is_1
  block ^is_1:
    %c1 = cmp eq u32 %code, 1
    branch %c1, ^three, ^is_2
  block ^is_2:
    %c2 = cmp eq u32 %code, 2
    branch %c2, ^eight, ^is_3
  block ^is_3:
    %c3 = cmp eq u32 %code, 3
    branch %c3, ^two, ^is_4
  block ^is_4:
    %c4 = cmp eq u32 %code, 4
    branch %c4, ^five, ^is_5
  block ^is_5:
    %c5 = cmp eq u32 %code, 5
    branch %c5, ^one, ^is_6
  block ^is_6:
    %c6 = cmp eq u32 %code, 6
    branch %c6, ^three, ^is_7
  block ^is_7:
    %c7 = cmp eq u32 %code, 7
    branch %c7, ^eight, ^is_8
  block ^is_8:
    %c8 = cmp eq u32 %code, 8
    branch %c8, ^two, ^is_9
  block ^is_9:
    %c9 = cmp eq u32 %code, 9
    branch %c9, ^five, ^is_10
  block ^is_10:
    %c10 = cmp eq u32 %code, 10
    branch %c10, ^one, ^is_11
  block ^is_11:
    %c11 = cmp eq u32 %code, 11
    branch %c11, ^three, ^is_12
  block ^is_12:
    %c12 = cmp eq u32 %code, 12
    branch %c12, ^eight, ^is_13
  block ^is_13:
    %c13 = cmp eq u32 %code, 13
    branch %c13, ^two, ^is_14
  block ^is_14:
    %c14 = cmp eq u32 %code, 14
    branch %c14, ^five, ^is_15
  block ^is_15:
    %c15 = cmp eq u32 %code, 15
    branch %c15, ^one, ^is_16
  block ^is_16:
    %c16 = cmp eq u32 %code, 16
    branch %c16, ^three, ^is_17
  block ^is_17:
    %c17 = cmp eq u32 %code, 17
    branch %c17, ^eight, ^is_18
  block ^is_18:
    %c18 = cmp eq u32 %code, 18
    branch %c18, ^two, ^is_19
  block ^is_19:
    %c19 = cmp eq u32 %code, 19
    branch %c19, ^five, ^is_20
  block ^is_20:
    %c20 = cmp eq u32 %code, 20
    branch %c20, ^one, ^is_21
  block ^is_21:
    %c21 = cmp eq u32 %code, 21
    branch %c21, ^three, ^is_22
  block ^is_22:
    %c22 = cmp eq u32 %code, 22
    branch %c22, ^eight, ^is_23
  block ^is_23:
    %c23 = cmp eq u32 %code, 23
    branch %c23, ^two, ^is_24
  block ^is_24:
    %c24 = cmp eq u32 %code, 24
    branch %c24, ^five, ^is_25
  block ^is_25:
    %c25 = cmp eq u32 %code, 25
    branch %c25, ^one, ^is_26
  block ^is_26:
    %c26 = cmp eq u32 %code, 26
    branch %c26, ^three, ^is_27
  block ^is_27:
    %c27 = cmp eq u32 %code, 27
    branch %c27, ^eight, ^is_28
  block ^is_28:
    %c28 = cmp eq u32 %code, 28
    branch %c28, ^two, ^is_29
  block ^is_29:
    %c29 = cmp eq u32 %code, 29
    branch %c29, ^five, ^is_30
  block ^is_30:
    %c30 = cmp eq u32 %code, 30
    branch %c30, ^one, ^is_31
  block ^is_31:
    %c31 = cmp eq u32 %code, 31
    branch %c31, ^three, ^is_32
  block ^is_32:
    %c32 = cmp eq u32 %code, 32
    branch %c32, ^eight, ^is_33
  block ^is_33:
    %c33 = cmp eq u32 %code, 33
    branch %c33, ^two, ^is_34
  block ^is_34:
    %c34 = cmp eq u32 %code, 34
    branch %c34, ^five, ^is_35
  block ^is_35:
    %c35 = cmp eq u32 %code, 35
    branch %c35, ^one, ^is_36
  block ^is_36:
    %c36 = cmp eq u32 %code, 36
    branch %c36, ^three, ^is_37
  block ^is_37:
    %c37 = cmp eq u32 %code, 37
    branch %c37, ^eight, ^is_38
  block ^is_38:
    %c38 = cmp eq u32 %code, 38
    branch %c38, ^two, ^is_39
  block ^is_39:
    %c39 = cmp eq u32 %code, 39
    branch %c39, ^five, ^unknown
  block ^one:
    return i64 1
  block ^two:
    return i64 2
  block ^three:
    return i64 3
  block ^five:
    return i64 5
  block ^eight:
    return i64 8
  block ^unknown:
    return i64 0
}

function @length_or_next(%code : u32, %next : u32) -> i64 [binding=internal, no_inline=yes] {
  block ^is_0:
    %c0 = cmp eq u32 %code, 0
    branch %c0, ^one, ^is_1
  block ^is_1:
    %c1 = cmp eq u32 %code, 1
    branch %c1, ^three, ^is_2
  block ^is_2:
    %c2 = cmp eq u32 %code, 2
    branch %c2, ^eight, ^is_3
  block ^is_3:
    %c3 = cmp eq u32 %code, 3
    branch %c3, ^two, ^is_4
  block ^is_4:
    %c4 = cmp eq u32 %code, 4
    branch %c4, ^five, ^is_5
  block ^is_5:
    %c5 = cmp eq u32 %code, 5
    branch %c5, ^one, ^is_6
  block ^is_6:
    %c6 = cmp eq u32 %next, 6
    branch %c6, ^three, ^is_7
  block ^is_7:
    %c7 = cmp eq u32 %code, 7
    branch %c7, ^eight, ^is_8
  block ^is_8:
    %c8 = cmp eq u32 %code, 8
    branch %c8, ^two, ^is_9
  block ^is_9:
    %c9 = cmp eq u32 %code, 9
    branch %c9, ^five, ^is_10
  block ^is_10:
    %c10 = cmp eq u32 %code, 10
    branch %c10, ^one, ^is_11
  block ^is_11:
    %c11 = cmp eq u32 %code, 11
    branch %c11, ^three, ^unknown
  block ^one:
    return i64 1
  block ^two:
    return i64 2
  block ^three:
    return i64 3
  block ^five:
    return i64 5
  block ^eight:
    return i64 8
  block ^unknown:
    return i64 0
}

# Each code counts with its place, so that no two lengths can change places.
function @main() -> i32 [role=entry] {
  block ^entry:
    jump ^round
  block ^round:
    %code = phi u32 [^entry: 0, ^round: %place]
    %sum = phi i64 [^entry: 0, ^round: %more]
    %others = phi i64 [^entry: 0, ^round: %more_others]
    %place = binary add u32 %code, 1
    %weight = convert zext i64 u32 %place
    %length = call i64 @length_of(%code)
    %part = binary mul i64 %length, %weight
    %more = binary add i64 %sum, %part
    %odd = binary and u32 %code, 1
    %next = binary mul u32 %odd, 6
    %other = call i64 @length_or_next(%code, %next)
    %other_part = binary mul i64 %other, %weight
    %more_others = binary add i64 %others, %other_part
    %again = cmp ult u32 %place, 45
    branch %again, ^round, ^check
  block ^check:
    %first = cmp ne i64 %more, 3172
    branch %first, ^bad, ^check_others
  block ^check_others:
    %second = cmp ne i64 %more_others, 1581
    branch %second, ^bad, ^good
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
