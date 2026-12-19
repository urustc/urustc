# Batch 103: a string match is one length test and one bounded byte
# compare per candidate; every compare unrolls, however many candidates
# share the function.

global @word0 : obj<3x1> [storage=readonly, binding=internal] = {
  u8 97
  u8 97
  u8 97
}

global @word1 : obj<4x1> [storage=readonly, binding=internal] = {
  u8 104
  u8 107
  u8 98
  u8 97
}

global @word2 : obj<5x1> [storage=readonly, binding=internal] = {
  u8 111
  u8 114
  u8 117
  u8 99
  u8 97
}

global @word3 : obj<6x1> [storage=readonly, binding=internal] = {
  u8 118
  u8 121
  u8 98
  u8 101
  u8 100
  u8 97
}

global @word4 : obj<7x1> [storage=readonly, binding=internal] = {
  u8 99
  u8 102
  u8 105
  u8 108
  u8 111
  u8 101
  u8 97
}

global @word5 : obj<8x1> [storage=readonly, binding=internal] = {
  u8 106
  u8 109
  u8 112
  u8 115
  u8 118
  u8 121
  u8 102
  u8 97
}

global @word6 : obj<9x1> [storage=readonly, binding=internal] = {
  u8 113
  u8 116
  u8 119
  u8 122
  u8 99
  u8 102
  u8 105
  u8 103
  u8 97
}

global @word7 : obj<10x1> [storage=readonly, binding=internal] = {
  u8 120
  u8 97
  u8 100
  u8 103
  u8 106
  u8 109
  u8 112
  u8 115
  u8 104
  u8 97
}

global @word8 : obj<3x1> [storage=readonly, binding=internal] = {
  u8 101
  u8 105
  u8 97
}

global @word9 : obj<4x1> [storage=readonly, binding=internal] = {
  u8 108
  u8 111
  u8 106
  u8 97
}

global @word10 : obj<5x1> [storage=readonly, binding=internal] = {
  u8 115
  u8 118
  u8 121
  u8 107
  u8 97
}

global @word11 : obj<6x1> [storage=readonly, binding=internal] = {
  u8 122
  u8 99
  u8 102
  u8 105
  u8 108
  u8 97
}

global @word12 : obj<7x1> [storage=readonly, binding=internal] = {
  u8 103
  u8 106
  u8 109
  u8 112
  u8 115
  u8 109
  u8 97
}

global @word13 : obj<8x1> [storage=readonly, binding=internal] = {
  u8 110
  u8 113
  u8 116
  u8 119
  u8 122
  u8 99
  u8 110
  u8 97
}

global @word14 : obj<9x1> [storage=readonly, binding=internal] = {
  u8 117
  u8 120
  u8 97
  u8 100
  u8 103
  u8 106
  u8 109
  u8 111
  u8 97
}

global @word15 : obj<10x1> [storage=readonly, binding=internal] = {
  u8 98
  u8 101
  u8 104
  u8 107
  u8 110
  u8 113
  u8 116
  u8 119
  u8 112
  u8 97
}

global @word16 : obj<3x1> [storage=readonly, binding=internal] = {
  u8 105
  u8 113
  u8 97
}

global @word17 : obj<4x1> [storage=readonly, binding=internal] = {
  u8 112
  u8 115
  u8 114
  u8 97
}

global @word18 : obj<5x1> [storage=readonly, binding=internal] = {
  u8 119
  u8 122
  u8 99
  u8 115
  u8 97
}

global @word19 : obj<6x1> [storage=readonly, binding=internal] = {
  u8 100
  u8 103
  u8 106
  u8 109
  u8 116
  u8 97
}

global @word20 : obj<7x1> [storage=readonly, binding=internal] = {
  u8 107
  u8 110
  u8 113
  u8 116
  u8 119
  u8 117
  u8 97
}

global @word21 : obj<8x1> [storage=readonly, binding=internal] = {
  u8 114
  u8 117
  u8 120
  u8 97
  u8 100
  u8 103
  u8 118
  u8 97
}

global @word22 : obj<9x1> [storage=readonly, binding=internal] = {
  u8 121
  u8 98
  u8 101
  u8 104
  u8 107
  u8 110
  u8 113
  u8 119
  u8 97
}

global @word23 : obj<10x1> [storage=readonly, binding=internal] = {
  u8 102
  u8 105
  u8 108
  u8 111
  u8 114
  u8 117
  u8 120
  u8 97
  u8 120
  u8 97
}

global @word24 : obj<3x1> [storage=readonly, binding=internal] = {
  u8 109
  u8 121
  u8 97
}

global @word25 : obj<4x1> [storage=readonly, binding=internal] = {
  u8 116
  u8 119
  u8 122
  u8 97
}

global @word26 : obj<5x1> [storage=readonly, binding=internal] = {
  u8 97
  u8 100
  u8 103
  u8 97
  u8 98
}

global @word27 : obj<6x1> [storage=readonly, binding=internal] = {
  u8 104
  u8 107
  u8 110
  u8 113
  u8 98
  u8 98
}

global @word28 : obj<7x1> [storage=readonly, binding=internal] = {
  u8 111
  u8 114
  u8 117
  u8 120
  u8 97
  u8 99
  u8 98
}

global @word29 : obj<8x1> [storage=readonly, binding=internal] = {
  u8 118
  u8 121
  u8 98
  u8 101
  u8 104
  u8 107
  u8 100
  u8 98
}

global @word30 : obj<9x1> [storage=readonly, binding=internal] = {
  u8 99
  u8 102
  u8 105
  u8 108
  u8 111
  u8 114
  u8 117
  u8 101
  u8 98
}

global @word31 : obj<10x1> [storage=readonly, binding=internal] = {
  u8 106
  u8 109
  u8 112
  u8 115
  u8 118
  u8 121
  u8 98
  u8 101
  u8 102
  u8 98
}

global @word32 : obj<3x1> [storage=readonly, binding=internal] = {
  u8 113
  u8 103
  u8 98
}

global @word33 : obj<4x1> [storage=readonly, binding=internal] = {
  u8 120
  u8 97
  u8 104
  u8 98
}

global @word34 : obj<5x1> [storage=readonly, binding=internal] = {
  u8 101
  u8 104
  u8 107
  u8 105
  u8 98
}

global @word35 : obj<6x1> [storage=readonly, binding=internal] = {
  u8 108
  u8 111
  u8 114
  u8 117
  u8 106
  u8 98
}

global @word36 : obj<7x1> [storage=readonly, binding=internal] = {
  u8 115
  u8 118
  u8 121
  u8 98
  u8 101
  u8 107
  u8 98
}

global @word37 : obj<8x1> [storage=readonly, binding=internal] = {
  u8 122
  u8 99
  u8 102
  u8 105
  u8 108
  u8 111
  u8 108
  u8 98
}

global @word38 : obj<9x1> [storage=readonly, binding=internal] = {
  u8 103
  u8 106
  u8 109
  u8 112
  u8 115
  u8 118
  u8 121
  u8 109
  u8 98
}

global @word39 : obj<10x1> [storage=readonly, binding=internal] = {
  u8 110
  u8 113
  u8 116
  u8 119
  u8 122
  u8 99
  u8 102
  u8 105
  u8 110
  u8 98
}

function @classify(%text : ptr, %length : i64) -> i32 {
  slot $i : i64
  slot $hit : i1
  slot $r : i32

  block ^entry:
    jump ^try0


  block ^try0:
    %is0 = cmp eq i64 %length, 3
    %w0 = addr @word0
    store i64 0, $i
    store i1 0, $hit
    branch %is0, ^loop0, ^done0

  block ^loop0:
    %i0 = load i64 $i
    %a0 = index u8 %text, %i0
    %b0 = index u8 %w0, %i0
    %x0 = load u8 %a0
    %y0 = load u8 %b0
    %same0 = cmp eq u8 %x0, %y0
    branch %same0, ^step0, ^done0

  block ^step0:
    %n0 = binary add i64 %i0, 1
    store i64 %n0, $i
    %end0 = cmp eq i64 %n0, 3
    branch %end0, ^match0, ^loop0

  block ^match0:
    store i1 1, $hit
    jump ^done0

  block ^done0:
    %h0 = load i1 $hit
    branch %h0, ^found0, ^try1

  block ^found0:
    store i32 1, $r
    jump ^exit


  block ^try1:
    %is1 = cmp eq i64 %length, 4
    %w1 = addr @word1
    store i64 0, $i
    store i1 0, $hit
    branch %is1, ^loop1, ^done1

  block ^loop1:
    %i1 = load i64 $i
    %a1 = index u8 %text, %i1
    %b1 = index u8 %w1, %i1
    %x1 = load u8 %a1
    %y1 = load u8 %b1
    %same1 = cmp eq u8 %x1, %y1
    branch %same1, ^step1, ^done1

  block ^step1:
    %n1 = binary add i64 %i1, 1
    store i64 %n1, $i
    %end1 = cmp eq i64 %n1, 4
    branch %end1, ^match1, ^loop1

  block ^match1:
    store i1 1, $hit
    jump ^done1

  block ^done1:
    %h1 = load i1 $hit
    branch %h1, ^found1, ^try2

  block ^found1:
    store i32 2, $r
    jump ^exit


  block ^try2:
    %is2 = cmp eq i64 %length, 5
    %w2 = addr @word2
    store i64 0, $i
    store i1 0, $hit
    branch %is2, ^loop2, ^done2

  block ^loop2:
    %i2 = load i64 $i
    %a2 = index u8 %text, %i2
    %b2 = index u8 %w2, %i2
    %x2 = load u8 %a2
    %y2 = load u8 %b2
    %same2 = cmp eq u8 %x2, %y2
    branch %same2, ^step2, ^done2

  block ^step2:
    %n2 = binary add i64 %i2, 1
    store i64 %n2, $i
    %end2 = cmp eq i64 %n2, 5
    branch %end2, ^match2, ^loop2

  block ^match2:
    store i1 1, $hit
    jump ^done2

  block ^done2:
    %h2 = load i1 $hit
    branch %h2, ^found2, ^try3

  block ^found2:
    store i32 3, $r
    jump ^exit


  block ^try3:
    %is3 = cmp eq i64 %length, 6
    %w3 = addr @word3
    store i64 0, $i
    store i1 0, $hit
    branch %is3, ^loop3, ^done3

  block ^loop3:
    %i3 = load i64 $i
    %a3 = index u8 %text, %i3
    %b3 = index u8 %w3, %i3
    %x3 = load u8 %a3
    %y3 = load u8 %b3
    %same3 = cmp eq u8 %x3, %y3
    branch %same3, ^step3, ^done3

  block ^step3:
    %n3 = binary add i64 %i3, 1
    store i64 %n3, $i
    %end3 = cmp eq i64 %n3, 6
    branch %end3, ^match3, ^loop3

  block ^match3:
    store i1 1, $hit
    jump ^done3

  block ^done3:
    %h3 = load i1 $hit
    branch %h3, ^found3, ^try4

  block ^found3:
    store i32 4, $r
    jump ^exit


  block ^try4:
    %is4 = cmp eq i64 %length, 7
    %w4 = addr @word4
    store i64 0, $i
    store i1 0, $hit
    branch %is4, ^loop4, ^done4

  block ^loop4:
    %i4 = load i64 $i
    %a4 = index u8 %text, %i4
    %b4 = index u8 %w4, %i4
    %x4 = load u8 %a4
    %y4 = load u8 %b4
    %same4 = cmp eq u8 %x4, %y4
    branch %same4, ^step4, ^done4

  block ^step4:
    %n4 = binary add i64 %i4, 1
    store i64 %n4, $i
    %end4 = cmp eq i64 %n4, 7
    branch %end4, ^match4, ^loop4

  block ^match4:
    store i1 1, $hit
    jump ^done4

  block ^done4:
    %h4 = load i1 $hit
    branch %h4, ^found4, ^try5

  block ^found4:
    store i32 5, $r
    jump ^exit


  block ^try5:
    %is5 = cmp eq i64 %length, 8
    %w5 = addr @word5
    store i64 0, $i
    store i1 0, $hit
    branch %is5, ^loop5, ^done5

  block ^loop5:
    %i5 = load i64 $i
    %a5 = index u8 %text, %i5
    %b5 = index u8 %w5, %i5
    %x5 = load u8 %a5
    %y5 = load u8 %b5
    %same5 = cmp eq u8 %x5, %y5
    branch %same5, ^step5, ^done5

  block ^step5:
    %n5 = binary add i64 %i5, 1
    store i64 %n5, $i
    %end5 = cmp eq i64 %n5, 8
    branch %end5, ^match5, ^loop5

  block ^match5:
    store i1 1, $hit
    jump ^done5

  block ^done5:
    %h5 = load i1 $hit
    branch %h5, ^found5, ^try6

  block ^found5:
    store i32 6, $r
    jump ^exit


  block ^try6:
    %is6 = cmp eq i64 %length, 9
    %w6 = addr @word6
    store i64 0, $i
    store i1 0, $hit
    branch %is6, ^loop6, ^done6

  block ^loop6:
    %i6 = load i64 $i
    %a6 = index u8 %text, %i6
    %b6 = index u8 %w6, %i6
    %x6 = load u8 %a6
    %y6 = load u8 %b6
    %same6 = cmp eq u8 %x6, %y6
    branch %same6, ^step6, ^done6

  block ^step6:
    %n6 = binary add i64 %i6, 1
    store i64 %n6, $i
    %end6 = cmp eq i64 %n6, 9
    branch %end6, ^match6, ^loop6

  block ^match6:
    store i1 1, $hit
    jump ^done6

  block ^done6:
    %h6 = load i1 $hit
    branch %h6, ^found6, ^try7

  block ^found6:
    store i32 7, $r
    jump ^exit


  block ^try7:
    %is7 = cmp eq i64 %length, 10
    %w7 = addr @word7
    store i64 0, $i
    store i1 0, $hit
    branch %is7, ^loop7, ^done7

  block ^loop7:
    %i7 = load i64 $i
    %a7 = index u8 %text, %i7
    %b7 = index u8 %w7, %i7
    %x7 = load u8 %a7
    %y7 = load u8 %b7
    %same7 = cmp eq u8 %x7, %y7
    branch %same7, ^step7, ^done7

  block ^step7:
    %n7 = binary add i64 %i7, 1
    store i64 %n7, $i
    %end7 = cmp eq i64 %n7, 10
    branch %end7, ^match7, ^loop7

  block ^match7:
    store i1 1, $hit
    jump ^done7

  block ^done7:
    %h7 = load i1 $hit
    branch %h7, ^found7, ^try8

  block ^found7:
    store i32 8, $r
    jump ^exit


  block ^try8:
    %is8 = cmp eq i64 %length, 3
    %w8 = addr @word8
    store i64 0, $i
    store i1 0, $hit
    branch %is8, ^loop8, ^done8

  block ^loop8:
    %i8 = load i64 $i
    %a8 = index u8 %text, %i8
    %b8 = index u8 %w8, %i8
    %x8 = load u8 %a8
    %y8 = load u8 %b8
    %same8 = cmp eq u8 %x8, %y8
    branch %same8, ^step8, ^done8

  block ^step8:
    %n8 = binary add i64 %i8, 1
    store i64 %n8, $i
    %end8 = cmp eq i64 %n8, 3
    branch %end8, ^match8, ^loop8

  block ^match8:
    store i1 1, $hit
    jump ^done8

  block ^done8:
    %h8 = load i1 $hit
    branch %h8, ^found8, ^try9

  block ^found8:
    store i32 9, $r
    jump ^exit


  block ^try9:
    %is9 = cmp eq i64 %length, 4
    %w9 = addr @word9
    store i64 0, $i
    store i1 0, $hit
    branch %is9, ^loop9, ^done9

  block ^loop9:
    %i9 = load i64 $i
    %a9 = index u8 %text, %i9
    %b9 = index u8 %w9, %i9
    %x9 = load u8 %a9
    %y9 = load u8 %b9
    %same9 = cmp eq u8 %x9, %y9
    branch %same9, ^step9, ^done9

  block ^step9:
    %n9 = binary add i64 %i9, 1
    store i64 %n9, $i
    %end9 = cmp eq i64 %n9, 4
    branch %end9, ^match9, ^loop9

  block ^match9:
    store i1 1, $hit
    jump ^done9

  block ^done9:
    %h9 = load i1 $hit
    branch %h9, ^found9, ^try10

  block ^found9:
    store i32 10, $r
    jump ^exit


  block ^try10:
    %is10 = cmp eq i64 %length, 5
    %w10 = addr @word10
    store i64 0, $i
    store i1 0, $hit
    branch %is10, ^loop10, ^done10

  block ^loop10:
    %i10 = load i64 $i
    %a10 = index u8 %text, %i10
    %b10 = index u8 %w10, %i10
    %x10 = load u8 %a10
    %y10 = load u8 %b10
    %same10 = cmp eq u8 %x10, %y10
    branch %same10, ^step10, ^done10

  block ^step10:
    %n10 = binary add i64 %i10, 1
    store i64 %n10, $i
    %end10 = cmp eq i64 %n10, 5
    branch %end10, ^match10, ^loop10

  block ^match10:
    store i1 1, $hit
    jump ^done10

  block ^done10:
    %h10 = load i1 $hit
    branch %h10, ^found10, ^try11

  block ^found10:
    store i32 11, $r
    jump ^exit


  block ^try11:
    %is11 = cmp eq i64 %length, 6
    %w11 = addr @word11
    store i64 0, $i
    store i1 0, $hit
    branch %is11, ^loop11, ^done11

  block ^loop11:
    %i11 = load i64 $i
    %a11 = index u8 %text, %i11
    %b11 = index u8 %w11, %i11
    %x11 = load u8 %a11
    %y11 = load u8 %b11
    %same11 = cmp eq u8 %x11, %y11
    branch %same11, ^step11, ^done11

  block ^step11:
    %n11 = binary add i64 %i11, 1
    store i64 %n11, $i
    %end11 = cmp eq i64 %n11, 6
    branch %end11, ^match11, ^loop11

  block ^match11:
    store i1 1, $hit
    jump ^done11

  block ^done11:
    %h11 = load i1 $hit
    branch %h11, ^found11, ^try12

  block ^found11:
    store i32 12, $r
    jump ^exit


  block ^try12:
    %is12 = cmp eq i64 %length, 7
    %w12 = addr @word12
    store i64 0, $i
    store i1 0, $hit
    branch %is12, ^loop12, ^done12

  block ^loop12:
    %i12 = load i64 $i
    %a12 = index u8 %text, %i12
    %b12 = index u8 %w12, %i12
    %x12 = load u8 %a12
    %y12 = load u8 %b12
    %same12 = cmp eq u8 %x12, %y12
    branch %same12, ^step12, ^done12

  block ^step12:
    %n12 = binary add i64 %i12, 1
    store i64 %n12, $i
    %end12 = cmp eq i64 %n12, 7
    branch %end12, ^match12, ^loop12

  block ^match12:
    store i1 1, $hit
    jump ^done12

  block ^done12:
    %h12 = load i1 $hit
    branch %h12, ^found12, ^try13

  block ^found12:
    store i32 13, $r
    jump ^exit


  block ^try13:
    %is13 = cmp eq i64 %length, 8
    %w13 = addr @word13
    store i64 0, $i
    store i1 0, $hit
    branch %is13, ^loop13, ^done13

  block ^loop13:
    %i13 = load i64 $i
    %a13 = index u8 %text, %i13
    %b13 = index u8 %w13, %i13
    %x13 = load u8 %a13
    %y13 = load u8 %b13
    %same13 = cmp eq u8 %x13, %y13
    branch %same13, ^step13, ^done13

  block ^step13:
    %n13 = binary add i64 %i13, 1
    store i64 %n13, $i
    %end13 = cmp eq i64 %n13, 8
    branch %end13, ^match13, ^loop13

  block ^match13:
    store i1 1, $hit
    jump ^done13

  block ^done13:
    %h13 = load i1 $hit
    branch %h13, ^found13, ^try14

  block ^found13:
    store i32 14, $r
    jump ^exit


  block ^try14:
    %is14 = cmp eq i64 %length, 9
    %w14 = addr @word14
    store i64 0, $i
    store i1 0, $hit
    branch %is14, ^loop14, ^done14

  block ^loop14:
    %i14 = load i64 $i
    %a14 = index u8 %text, %i14
    %b14 = index u8 %w14, %i14
    %x14 = load u8 %a14
    %y14 = load u8 %b14
    %same14 = cmp eq u8 %x14, %y14
    branch %same14, ^step14, ^done14

  block ^step14:
    %n14 = binary add i64 %i14, 1
    store i64 %n14, $i
    %end14 = cmp eq i64 %n14, 9
    branch %end14, ^match14, ^loop14

  block ^match14:
    store i1 1, $hit
    jump ^done14

  block ^done14:
    %h14 = load i1 $hit
    branch %h14, ^found14, ^try15

  block ^found14:
    store i32 15, $r
    jump ^exit


  block ^try15:
    %is15 = cmp eq i64 %length, 10
    %w15 = addr @word15
    store i64 0, $i
    store i1 0, $hit
    branch %is15, ^loop15, ^done15

  block ^loop15:
    %i15 = load i64 $i
    %a15 = index u8 %text, %i15
    %b15 = index u8 %w15, %i15
    %x15 = load u8 %a15
    %y15 = load u8 %b15
    %same15 = cmp eq u8 %x15, %y15
    branch %same15, ^step15, ^done15

  block ^step15:
    %n15 = binary add i64 %i15, 1
    store i64 %n15, $i
    %end15 = cmp eq i64 %n15, 10
    branch %end15, ^match15, ^loop15

  block ^match15:
    store i1 1, $hit
    jump ^done15

  block ^done15:
    %h15 = load i1 $hit
    branch %h15, ^found15, ^try16

  block ^found15:
    store i32 16, $r
    jump ^exit


  block ^try16:
    %is16 = cmp eq i64 %length, 3
    %w16 = addr @word16
    store i64 0, $i
    store i1 0, $hit
    branch %is16, ^loop16, ^done16

  block ^loop16:
    %i16 = load i64 $i
    %a16 = index u8 %text, %i16
    %b16 = index u8 %w16, %i16
    %x16 = load u8 %a16
    %y16 = load u8 %b16
    %same16 = cmp eq u8 %x16, %y16
    branch %same16, ^step16, ^done16

  block ^step16:
    %n16 = binary add i64 %i16, 1
    store i64 %n16, $i
    %end16 = cmp eq i64 %n16, 3
    branch %end16, ^match16, ^loop16

  block ^match16:
    store i1 1, $hit
    jump ^done16

  block ^done16:
    %h16 = load i1 $hit
    branch %h16, ^found16, ^try17

  block ^found16:
    store i32 17, $r
    jump ^exit


  block ^try17:
    %is17 = cmp eq i64 %length, 4
    %w17 = addr @word17
    store i64 0, $i
    store i1 0, $hit
    branch %is17, ^loop17, ^done17

  block ^loop17:
    %i17 = load i64 $i
    %a17 = index u8 %text, %i17
    %b17 = index u8 %w17, %i17
    %x17 = load u8 %a17
    %y17 = load u8 %b17
    %same17 = cmp eq u8 %x17, %y17
    branch %same17, ^step17, ^done17

  block ^step17:
    %n17 = binary add i64 %i17, 1
    store i64 %n17, $i
    %end17 = cmp eq i64 %n17, 4
    branch %end17, ^match17, ^loop17

  block ^match17:
    store i1 1, $hit
    jump ^done17

  block ^done17:
    %h17 = load i1 $hit
    branch %h17, ^found17, ^try18

  block ^found17:
    store i32 18, $r
    jump ^exit


  block ^try18:
    %is18 = cmp eq i64 %length, 5
    %w18 = addr @word18
    store i64 0, $i
    store i1 0, $hit
    branch %is18, ^loop18, ^done18

  block ^loop18:
    %i18 = load i64 $i
    %a18 = index u8 %text, %i18
    %b18 = index u8 %w18, %i18
    %x18 = load u8 %a18
    %y18 = load u8 %b18
    %same18 = cmp eq u8 %x18, %y18
    branch %same18, ^step18, ^done18

  block ^step18:
    %n18 = binary add i64 %i18, 1
    store i64 %n18, $i
    %end18 = cmp eq i64 %n18, 5
    branch %end18, ^match18, ^loop18

  block ^match18:
    store i1 1, $hit
    jump ^done18

  block ^done18:
    %h18 = load i1 $hit
    branch %h18, ^found18, ^try19

  block ^found18:
    store i32 19, $r
    jump ^exit


  block ^try19:
    %is19 = cmp eq i64 %length, 6
    %w19 = addr @word19
    store i64 0, $i
    store i1 0, $hit
    branch %is19, ^loop19, ^done19

  block ^loop19:
    %i19 = load i64 $i
    %a19 = index u8 %text, %i19
    %b19 = index u8 %w19, %i19
    %x19 = load u8 %a19
    %y19 = load u8 %b19
    %same19 = cmp eq u8 %x19, %y19
    branch %same19, ^step19, ^done19

  block ^step19:
    %n19 = binary add i64 %i19, 1
    store i64 %n19, $i
    %end19 = cmp eq i64 %n19, 6
    branch %end19, ^match19, ^loop19

  block ^match19:
    store i1 1, $hit
    jump ^done19

  block ^done19:
    %h19 = load i1 $hit
    branch %h19, ^found19, ^try20

  block ^found19:
    store i32 20, $r
    jump ^exit


  block ^try20:
    %is20 = cmp eq i64 %length, 7
    %w20 = addr @word20
    store i64 0, $i
    store i1 0, $hit
    branch %is20, ^loop20, ^done20

  block ^loop20:
    %i20 = load i64 $i
    %a20 = index u8 %text, %i20
    %b20 = index u8 %w20, %i20
    %x20 = load u8 %a20
    %y20 = load u8 %b20
    %same20 = cmp eq u8 %x20, %y20
    branch %same20, ^step20, ^done20

  block ^step20:
    %n20 = binary add i64 %i20, 1
    store i64 %n20, $i
    %end20 = cmp eq i64 %n20, 7
    branch %end20, ^match20, ^loop20

  block ^match20:
    store i1 1, $hit
    jump ^done20

  block ^done20:
    %h20 = load i1 $hit
    branch %h20, ^found20, ^try21

  block ^found20:
    store i32 21, $r
    jump ^exit


  block ^try21:
    %is21 = cmp eq i64 %length, 8
    %w21 = addr @word21
    store i64 0, $i
    store i1 0, $hit
    branch %is21, ^loop21, ^done21

  block ^loop21:
    %i21 = load i64 $i
    %a21 = index u8 %text, %i21
    %b21 = index u8 %w21, %i21
    %x21 = load u8 %a21
    %y21 = load u8 %b21
    %same21 = cmp eq u8 %x21, %y21
    branch %same21, ^step21, ^done21

  block ^step21:
    %n21 = binary add i64 %i21, 1
    store i64 %n21, $i
    %end21 = cmp eq i64 %n21, 8
    branch %end21, ^match21, ^loop21

  block ^match21:
    store i1 1, $hit
    jump ^done21

  block ^done21:
    %h21 = load i1 $hit
    branch %h21, ^found21, ^try22

  block ^found21:
    store i32 22, $r
    jump ^exit


  block ^try22:
    %is22 = cmp eq i64 %length, 9
    %w22 = addr @word22
    store i64 0, $i
    store i1 0, $hit
    branch %is22, ^loop22, ^done22

  block ^loop22:
    %i22 = load i64 $i
    %a22 = index u8 %text, %i22
    %b22 = index u8 %w22, %i22
    %x22 = load u8 %a22
    %y22 = load u8 %b22
    %same22 = cmp eq u8 %x22, %y22
    branch %same22, ^step22, ^done22

  block ^step22:
    %n22 = binary add i64 %i22, 1
    store i64 %n22, $i
    %end22 = cmp eq i64 %n22, 9
    branch %end22, ^match22, ^loop22

  block ^match22:
    store i1 1, $hit
    jump ^done22

  block ^done22:
    %h22 = load i1 $hit
    branch %h22, ^found22, ^try23

  block ^found22:
    store i32 23, $r
    jump ^exit


  block ^try23:
    %is23 = cmp eq i64 %length, 10
    %w23 = addr @word23
    store i64 0, $i
    store i1 0, $hit
    branch %is23, ^loop23, ^done23

  block ^loop23:
    %i23 = load i64 $i
    %a23 = index u8 %text, %i23
    %b23 = index u8 %w23, %i23
    %x23 = load u8 %a23
    %y23 = load u8 %b23
    %same23 = cmp eq u8 %x23, %y23
    branch %same23, ^step23, ^done23

  block ^step23:
    %n23 = binary add i64 %i23, 1
    store i64 %n23, $i
    %end23 = cmp eq i64 %n23, 10
    branch %end23, ^match23, ^loop23

  block ^match23:
    store i1 1, $hit
    jump ^done23

  block ^done23:
    %h23 = load i1 $hit
    branch %h23, ^found23, ^try24

  block ^found23:
    store i32 24, $r
    jump ^exit


  block ^try24:
    %is24 = cmp eq i64 %length, 3
    %w24 = addr @word24
    store i64 0, $i
    store i1 0, $hit
    branch %is24, ^loop24, ^done24

  block ^loop24:
    %i24 = load i64 $i
    %a24 = index u8 %text, %i24
    %b24 = index u8 %w24, %i24
    %x24 = load u8 %a24
    %y24 = load u8 %b24
    %same24 = cmp eq u8 %x24, %y24
    branch %same24, ^step24, ^done24

  block ^step24:
    %n24 = binary add i64 %i24, 1
    store i64 %n24, $i
    %end24 = cmp eq i64 %n24, 3
    branch %end24, ^match24, ^loop24

  block ^match24:
    store i1 1, $hit
    jump ^done24

  block ^done24:
    %h24 = load i1 $hit
    branch %h24, ^found24, ^try25

  block ^found24:
    store i32 25, $r
    jump ^exit


  block ^try25:
    %is25 = cmp eq i64 %length, 4
    %w25 = addr @word25
    store i64 0, $i
    store i1 0, $hit
    branch %is25, ^loop25, ^done25

  block ^loop25:
    %i25 = load i64 $i
    %a25 = index u8 %text, %i25
    %b25 = index u8 %w25, %i25
    %x25 = load u8 %a25
    %y25 = load u8 %b25
    %same25 = cmp eq u8 %x25, %y25
    branch %same25, ^step25, ^done25

  block ^step25:
    %n25 = binary add i64 %i25, 1
    store i64 %n25, $i
    %end25 = cmp eq i64 %n25, 4
    branch %end25, ^match25, ^loop25

  block ^match25:
    store i1 1, $hit
    jump ^done25

  block ^done25:
    %h25 = load i1 $hit
    branch %h25, ^found25, ^try26

  block ^found25:
    store i32 26, $r
    jump ^exit


  block ^try26:
    %is26 = cmp eq i64 %length, 5
    %w26 = addr @word26
    store i64 0, $i
    store i1 0, $hit
    branch %is26, ^loop26, ^done26

  block ^loop26:
    %i26 = load i64 $i
    %a26 = index u8 %text, %i26
    %b26 = index u8 %w26, %i26
    %x26 = load u8 %a26
    %y26 = load u8 %b26
    %same26 = cmp eq u8 %x26, %y26
    branch %same26, ^step26, ^done26

  block ^step26:
    %n26 = binary add i64 %i26, 1
    store i64 %n26, $i
    %end26 = cmp eq i64 %n26, 5
    branch %end26, ^match26, ^loop26

  block ^match26:
    store i1 1, $hit
    jump ^done26

  block ^done26:
    %h26 = load i1 $hit
    branch %h26, ^found26, ^try27

  block ^found26:
    store i32 27, $r
    jump ^exit


  block ^try27:
    %is27 = cmp eq i64 %length, 6
    %w27 = addr @word27
    store i64 0, $i
    store i1 0, $hit
    branch %is27, ^loop27, ^done27

  block ^loop27:
    %i27 = load i64 $i
    %a27 = index u8 %text, %i27
    %b27 = index u8 %w27, %i27
    %x27 = load u8 %a27
    %y27 = load u8 %b27
    %same27 = cmp eq u8 %x27, %y27
    branch %same27, ^step27, ^done27

  block ^step27:
    %n27 = binary add i64 %i27, 1
    store i64 %n27, $i
    %end27 = cmp eq i64 %n27, 6
    branch %end27, ^match27, ^loop27

  block ^match27:
    store i1 1, $hit
    jump ^done27

  block ^done27:
    %h27 = load i1 $hit
    branch %h27, ^found27, ^try28

  block ^found27:
    store i32 28, $r
    jump ^exit


  block ^try28:
    %is28 = cmp eq i64 %length, 7
    %w28 = addr @word28
    store i64 0, $i
    store i1 0, $hit
    branch %is28, ^loop28, ^done28

  block ^loop28:
    %i28 = load i64 $i
    %a28 = index u8 %text, %i28
    %b28 = index u8 %w28, %i28
    %x28 = load u8 %a28
    %y28 = load u8 %b28
    %same28 = cmp eq u8 %x28, %y28
    branch %same28, ^step28, ^done28

  block ^step28:
    %n28 = binary add i64 %i28, 1
    store i64 %n28, $i
    %end28 = cmp eq i64 %n28, 7
    branch %end28, ^match28, ^loop28

  block ^match28:
    store i1 1, $hit
    jump ^done28

  block ^done28:
    %h28 = load i1 $hit
    branch %h28, ^found28, ^try29

  block ^found28:
    store i32 29, $r
    jump ^exit


  block ^try29:
    %is29 = cmp eq i64 %length, 8
    %w29 = addr @word29
    store i64 0, $i
    store i1 0, $hit
    branch %is29, ^loop29, ^done29

  block ^loop29:
    %i29 = load i64 $i
    %a29 = index u8 %text, %i29
    %b29 = index u8 %w29, %i29
    %x29 = load u8 %a29
    %y29 = load u8 %b29
    %same29 = cmp eq u8 %x29, %y29
    branch %same29, ^step29, ^done29

  block ^step29:
    %n29 = binary add i64 %i29, 1
    store i64 %n29, $i
    %end29 = cmp eq i64 %n29, 8
    branch %end29, ^match29, ^loop29

  block ^match29:
    store i1 1, $hit
    jump ^done29

  block ^done29:
    %h29 = load i1 $hit
    branch %h29, ^found29, ^try30

  block ^found29:
    store i32 30, $r
    jump ^exit


  block ^try30:
    %is30 = cmp eq i64 %length, 9
    %w30 = addr @word30
    store i64 0, $i
    store i1 0, $hit
    branch %is30, ^loop30, ^done30

  block ^loop30:
    %i30 = load i64 $i
    %a30 = index u8 %text, %i30
    %b30 = index u8 %w30, %i30
    %x30 = load u8 %a30
    %y30 = load u8 %b30
    %same30 = cmp eq u8 %x30, %y30
    branch %same30, ^step30, ^done30

  block ^step30:
    %n30 = binary add i64 %i30, 1
    store i64 %n30, $i
    %end30 = cmp eq i64 %n30, 9
    branch %end30, ^match30, ^loop30

  block ^match30:
    store i1 1, $hit
    jump ^done30

  block ^done30:
    %h30 = load i1 $hit
    branch %h30, ^found30, ^try31

  block ^found30:
    store i32 31, $r
    jump ^exit


  block ^try31:
    %is31 = cmp eq i64 %length, 10
    %w31 = addr @word31
    store i64 0, $i
    store i1 0, $hit
    branch %is31, ^loop31, ^done31

  block ^loop31:
    %i31 = load i64 $i
    %a31 = index u8 %text, %i31
    %b31 = index u8 %w31, %i31
    %x31 = load u8 %a31
    %y31 = load u8 %b31
    %same31 = cmp eq u8 %x31, %y31
    branch %same31, ^step31, ^done31

  block ^step31:
    %n31 = binary add i64 %i31, 1
    store i64 %n31, $i
    %end31 = cmp eq i64 %n31, 10
    branch %end31, ^match31, ^loop31

  block ^match31:
    store i1 1, $hit
    jump ^done31

  block ^done31:
    %h31 = load i1 $hit
    branch %h31, ^found31, ^try32

  block ^found31:
    store i32 32, $r
    jump ^exit


  block ^try32:
    %is32 = cmp eq i64 %length, 3
    %w32 = addr @word32
    store i64 0, $i
    store i1 0, $hit
    branch %is32, ^loop32, ^done32

  block ^loop32:
    %i32 = load i64 $i
    %a32 = index u8 %text, %i32
    %b32 = index u8 %w32, %i32
    %x32 = load u8 %a32
    %y32 = load u8 %b32
    %same32 = cmp eq u8 %x32, %y32
    branch %same32, ^step32, ^done32

  block ^step32:
    %n32 = binary add i64 %i32, 1
    store i64 %n32, $i
    %end32 = cmp eq i64 %n32, 3
    branch %end32, ^match32, ^loop32

  block ^match32:
    store i1 1, $hit
    jump ^done32

  block ^done32:
    %h32 = load i1 $hit
    branch %h32, ^found32, ^try33

  block ^found32:
    store i32 33, $r
    jump ^exit


  block ^try33:
    %is33 = cmp eq i64 %length, 4
    %w33 = addr @word33
    store i64 0, $i
    store i1 0, $hit
    branch %is33, ^loop33, ^done33

  block ^loop33:
    %i33 = load i64 $i
    %a33 = index u8 %text, %i33
    %b33 = index u8 %w33, %i33
    %x33 = load u8 %a33
    %y33 = load u8 %b33
    %same33 = cmp eq u8 %x33, %y33
    branch %same33, ^step33, ^done33

  block ^step33:
    %n33 = binary add i64 %i33, 1
    store i64 %n33, $i
    %end33 = cmp eq i64 %n33, 4
    branch %end33, ^match33, ^loop33

  block ^match33:
    store i1 1, $hit
    jump ^done33

  block ^done33:
    %h33 = load i1 $hit
    branch %h33, ^found33, ^try34

  block ^found33:
    store i32 34, $r
    jump ^exit


  block ^try34:
    %is34 = cmp eq i64 %length, 5
    %w34 = addr @word34
    store i64 0, $i
    store i1 0, $hit
    branch %is34, ^loop34, ^done34

  block ^loop34:
    %i34 = load i64 $i
    %a34 = index u8 %text, %i34
    %b34 = index u8 %w34, %i34
    %x34 = load u8 %a34
    %y34 = load u8 %b34
    %same34 = cmp eq u8 %x34, %y34
    branch %same34, ^step34, ^done34

  block ^step34:
    %n34 = binary add i64 %i34, 1
    store i64 %n34, $i
    %end34 = cmp eq i64 %n34, 5
    branch %end34, ^match34, ^loop34

  block ^match34:
    store i1 1, $hit
    jump ^done34

  block ^done34:
    %h34 = load i1 $hit
    branch %h34, ^found34, ^try35

  block ^found34:
    store i32 35, $r
    jump ^exit


  block ^try35:
    %is35 = cmp eq i64 %length, 6
    %w35 = addr @word35
    store i64 0, $i
    store i1 0, $hit
    branch %is35, ^loop35, ^done35

  block ^loop35:
    %i35 = load i64 $i
    %a35 = index u8 %text, %i35
    %b35 = index u8 %w35, %i35
    %x35 = load u8 %a35
    %y35 = load u8 %b35
    %same35 = cmp eq u8 %x35, %y35
    branch %same35, ^step35, ^done35

  block ^step35:
    %n35 = binary add i64 %i35, 1
    store i64 %n35, $i
    %end35 = cmp eq i64 %n35, 6
    branch %end35, ^match35, ^loop35

  block ^match35:
    store i1 1, $hit
    jump ^done35

  block ^done35:
    %h35 = load i1 $hit
    branch %h35, ^found35, ^try36

  block ^found35:
    store i32 36, $r
    jump ^exit


  block ^try36:
    %is36 = cmp eq i64 %length, 7
    %w36 = addr @word36
    store i64 0, $i
    store i1 0, $hit
    branch %is36, ^loop36, ^done36

  block ^loop36:
    %i36 = load i64 $i
    %a36 = index u8 %text, %i36
    %b36 = index u8 %w36, %i36
    %x36 = load u8 %a36
    %y36 = load u8 %b36
    %same36 = cmp eq u8 %x36, %y36
    branch %same36, ^step36, ^done36

  block ^step36:
    %n36 = binary add i64 %i36, 1
    store i64 %n36, $i
    %end36 = cmp eq i64 %n36, 7
    branch %end36, ^match36, ^loop36

  block ^match36:
    store i1 1, $hit
    jump ^done36

  block ^done36:
    %h36 = load i1 $hit
    branch %h36, ^found36, ^try37

  block ^found36:
    store i32 37, $r
    jump ^exit


  block ^try37:
    %is37 = cmp eq i64 %length, 8
    %w37 = addr @word37
    store i64 0, $i
    store i1 0, $hit
    branch %is37, ^loop37, ^done37

  block ^loop37:
    %i37 = load i64 $i
    %a37 = index u8 %text, %i37
    %b37 = index u8 %w37, %i37
    %x37 = load u8 %a37
    %y37 = load u8 %b37
    %same37 = cmp eq u8 %x37, %y37
    branch %same37, ^step37, ^done37

  block ^step37:
    %n37 = binary add i64 %i37, 1
    store i64 %n37, $i
    %end37 = cmp eq i64 %n37, 8
    branch %end37, ^match37, ^loop37

  block ^match37:
    store i1 1, $hit
    jump ^done37

  block ^done37:
    %h37 = load i1 $hit
    branch %h37, ^found37, ^try38

  block ^found37:
    store i32 38, $r
    jump ^exit


  block ^try38:
    %is38 = cmp eq i64 %length, 9
    %w38 = addr @word38
    store i64 0, $i
    store i1 0, $hit
    branch %is38, ^loop38, ^done38

  block ^loop38:
    %i38 = load i64 $i
    %a38 = index u8 %text, %i38
    %b38 = index u8 %w38, %i38
    %x38 = load u8 %a38
    %y38 = load u8 %b38
    %same38 = cmp eq u8 %x38, %y38
    branch %same38, ^step38, ^done38

  block ^step38:
    %n38 = binary add i64 %i38, 1
    store i64 %n38, $i
    %end38 = cmp eq i64 %n38, 9
    branch %end38, ^match38, ^loop38

  block ^match38:
    store i1 1, $hit
    jump ^done38

  block ^done38:
    %h38 = load i1 $hit
    branch %h38, ^found38, ^try39

  block ^found38:
    store i32 39, $r
    jump ^exit


  block ^try39:
    %is39 = cmp eq i64 %length, 10
    %w39 = addr @word39
    store i64 0, $i
    store i1 0, $hit
    branch %is39, ^loop39, ^done39

  block ^loop39:
    %i39 = load i64 $i
    %a39 = index u8 %text, %i39
    %b39 = index u8 %w39, %i39
    %x39 = load u8 %a39
    %y39 = load u8 %b39
    %same39 = cmp eq u8 %x39, %y39
    branch %same39, ^step39, ^done39

  block ^step39:
    %n39 = binary add i64 %i39, 1
    store i64 %n39, $i
    %end39 = cmp eq i64 %n39, 10
    branch %end39, ^match39, ^loop39

  block ^match39:
    store i1 1, $hit
    jump ^done39

  block ^done39:
    %h39 = load i1 $hit
    branch %h39, ^found39, ^none

  block ^found39:
    store i32 40, $r
    jump ^exit


  block ^none:
    store i32 0, $r
    jump ^exit

  block ^exit:
    %result = load i32 $r
    return i32 %result
}
