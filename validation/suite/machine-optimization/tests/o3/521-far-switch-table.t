# A dense switch needs a jump table also where its values lie far from zero:
# index the table with the distance from the first value, which can wrap.
# The tags of an enum in the unused values of a length.
function @tags(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    switch %x, ^other, -9223372036854775808:^t0, -9223372036854775807:^t1, -9223372036854775806:^t2, -9223372036854775805:^t3, -9223372036854775804:^t4, -9223372036854775803:^t5, -9223372036854775802:^t6
  block ^t0:
    %a0 = binary mul i64 %y, 2
    %b0 = binary add i64 %a0, 0
    return i64 %b0
  block ^t1:
    %a1 = binary mul i64 %y, 3
    %b1 = binary add i64 %a1, 1
    return i64 %b1
  block ^t2:
    %a2 = binary mul i64 %y, 4
    %b2 = binary add i64 %a2, 2
    return i64 %b2
  block ^t3:
    %a3 = binary mul i64 %y, 5
    %b3 = binary add i64 %a3, 3
    return i64 %b3
  block ^t4:
    %a4 = binary mul i64 %y, 6
    %b4 = binary add i64 %a4, 4
    return i64 %b4
  block ^t5:
    %a5 = binary mul i64 %y, 7
    %b5 = binary add i64 %a5, 5
    return i64 %b5
  block ^t6:
    %a6 = binary mul i64 %y, 8
    %b6 = binary add i64 %a6, 6
    return i64 %b6
  block ^other:
    return i64 %y
}
# The last values of all.
function @last(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    switch %x, ^other, 9223372036854775801:^t0, 9223372036854775802:^t1, 9223372036854775803:^t2, 9223372036854775804:^t3, 9223372036854775805:^t4, 9223372036854775806:^t5, 9223372036854775807:^t6
  block ^t0:
    %a0 = binary mul i64 %y, 2
    %b0 = binary add i64 %a0, 0
    return i64 %b0
  block ^t1:
    %a1 = binary mul i64 %y, 3
    %b1 = binary add i64 %a1, 1
    return i64 %b1
  block ^t2:
    %a2 = binary mul i64 %y, 4
    %b2 = binary add i64 %a2, 2
    return i64 %b2
  block ^t3:
    %a3 = binary mul i64 %y, 5
    %b3 = binary add i64 %a3, 3
    return i64 %b3
  block ^t4:
    %a4 = binary mul i64 %y, 6
    %b4 = binary add i64 %a4, 4
    return i64 %b4
  block ^t5:
    %a5 = binary mul i64 %y, 7
    %b5 = binary add i64 %a5, 5
    return i64 %b5
  block ^t6:
    %a6 = binary mul i64 %y, 8
    %b6 = binary add i64 %a6, 6
    return i64 %b6
  block ^other:
    return i64 %y
}
# Narrow values that no signed 32-bit immediate holds.
function @word(%x : u32, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    switch %x, ^other, 4294967041:^t0, 4294967042:^t1, 4294967043:^t2, 4294967044:^t3, 4294967045:^t4, 4294967046:^t5, 4294967047:^t6
  block ^t0:
    %a0 = binary mul i64 %y, 2
    %b0 = binary add i64 %a0, 0
    return i64 %b0
  block ^t1:
    %a1 = binary mul i64 %y, 3
    %b1 = binary add i64 %a1, 1
    return i64 %b1
  block ^t2:
    %a2 = binary mul i64 %y, 4
    %b2 = binary add i64 %a2, 2
    return i64 %b2
  block ^t3:
    %a3 = binary mul i64 %y, 5
    %b3 = binary add i64 %a3, 3
    return i64 %b3
  block ^t4:
    %a4 = binary mul i64 %y, 6
    %b4 = binary add i64 %a4, 4
    return i64 %b4
  block ^t5:
    %a5 = binary mul i64 %y, 7
    %b5 = binary add i64 %a5, 5
    return i64 %b5
  block ^t6:
    %a6 = binary mul i64 %y, 8
    %b6 = binary add i64 %a6, 6
    return i64 %b6
  block ^other:
    return i64 %y
}
# One value between the cases has none, and goes to the default. The value that
# is dispatched on is still needed behind the switch.
function @again(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    switch %x, ^other, -9223372036854775807:^t0, -9223372036854775806:^t1, -9223372036854775805:^t2, -9223372036854775803:^t3, -9223372036854775802:^t4, -9223372036854775801:^t5, -9223372036854775800:^t6
  block ^t0:
    jump ^end
  block ^t1:
    jump ^end
  block ^t2:
    jump ^end
  block ^t3:
    jump ^end
  block ^t4:
    jump ^end
  block ^t5:
    jump ^end
  block ^t6:
    jump ^end
  block ^other:
    jump ^end
  block ^end:
    %part = phi i64 [^t0: 5, ^t1: 3, ^t2: 8, ^t3: 1, ^t4: 9, ^t5: 2, ^t6: 7, ^other: 0]
    %both = binary xor i64 %x, %part
    return i64 %both
}
# Asks for the values around the cases, and for those 2^32 further on, which
# have the same low half.
function @main() -> i32 [role=entry] {
  block ^entry:
    jump ^next
  block ^next:
    %i = phi i64 [^entry: -1, ^next: %n]
    %h = phi i64 [^entry: 0, ^next: %h5]
    %x0 = binary add i64 %i, -9223372036854775808
    %r0 = call i64 @tags(%x0, 7)
    %m0 = binary mul i64 %h, 31
    %h0 = binary add i64 %m0, %r0
    %x1 = binary add i64 %i, -9223372032559808512
    %r1 = call i64 @tags(%x1, 7)
    %m1 = binary mul i64 %h0, 31
    %h1 = binary add i64 %m1, %r1
    %x2 = binary add i64 %i, 9223372036854775801
    %r2 = call i64 @last(%x2, 7)
    %m2 = binary mul i64 %h1, 31
    %h2 = binary add i64 %m2, %r2
    %x3 = binary add i64 %i, -9223372032559808519
    %r3 = call i64 @last(%x3, 7)
    %m3 = binary mul i64 %h2, 31
    %h3 = binary add i64 %m3, %r3
    %x4 = binary add i64 %i, 4294967041
    %w4 = convert trunc u32 i64 %x4
    %r4 = call i64 @word(%w4, 7)
    %m4 = binary mul i64 %h3, 31
    %h4 = binary add i64 %m4, %r4
    %r5 = call i64 @again(%x0)
    %m5 = binary mul i64 %h4, 31
    %h5 = binary add i64 %m5, %r5
    %n = binary add i64 %i, 1
    %more = cmp ne i64 %n, 9
    branch %more, ^next, ^done
  block ^done:
    %wrong = cmp ne i64 %h5, 683870924333413897
    %result = convert zext i32 i1 %wrong
    return i32 %result
}
