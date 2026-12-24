# One target for several values of a small range is a bit test, also where the
# values lie far from zero.
function @tags(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    switch %x, ^other, -9223372036854775808:^t0, -9223372036854775807:^t0, -9223372036854775803:^t0, -9223372036854775802:^t0, -9223372036854775798:^t0, -9223372036854775793:^t0
  block ^t0:
    %a0 = binary mul i64 %y, 2
    %b0 = binary add i64 %a0, 0
    return i64 %b0
  block ^other:
    return i64 %y
}
function @two(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    switch %x, ^other, 1099511627776:^t0, 1099511627778:^t0, 1099511627780:^t0, 1099511627782:^t0, 1099511627777:^t1, 1099511627785:^t1, 1099511627806:^t1
  block ^t0:
    %a0 = binary mul i64 %y, 2
    %b0 = binary add i64 %a0, 0
    return i64 %b0
  block ^t1:
    %a1 = binary mul i64 %y, 3
    %b1 = binary add i64 %a1, 1
    return i64 %b1
  block ^other:
    return i64 %y
}
function @word(%x : u32, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    switch %x, ^other, 4294967280:^t0, 4294967283:^t0, 4294967287:^t0, 4294967295:^t0
  block ^t0:
    %a0 = binary mul i64 %y, 2
    %b0 = binary add i64 %a0, 0
    return i64 %b0
  block ^other:
    return i64 %y
}
# The first and the last value are not close.
function @ends(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    switch %x, ^other, -9223372036854775808:^t0, 9223372036854775807:^t0
  block ^t0:
    %a0 = binary mul i64 %y, 2
    %b0 = binary add i64 %a0, 0
    return i64 %b0
  block ^other:
    return i64 %y
}
# Asks for the values around the cases, and for those 2^32 further on, which
# have the same low half.
function @main() -> i32 [role=entry] {
  block ^entry:
    jump ^next
  block ^next:
    %i = phi i64 [^entry: -1, ^next: %n]
    %h = phi i64 [^entry: 0, ^next: %h6]
    %x0 = binary add i64 %i, -9223372036854775808
    %r0 = call i64 @tags(%x0, 7)
    %m0 = binary mul i64 %h, 31
    %h0 = binary add i64 %m0, %r0
    %x1 = binary add i64 %i, -9223372032559808512
    %r1 = call i64 @tags(%x1, 7)
    %m1 = binary mul i64 %h0, 31
    %h1 = binary add i64 %m1, %r1
    %x2 = binary add i64 %i, 1099511627776
    %r2 = call i64 @two(%x2, 7)
    %m2 = binary mul i64 %h1, 31
    %h2 = binary add i64 %m2, %r2
    %x3 = binary add i64 %i, 1103806595072
    %r3 = call i64 @two(%x3, 7)
    %m3 = binary mul i64 %h2, 31
    %h3 = binary add i64 %m3, %r3
    %x4 = binary add i64 %i, 4294967280
    %w4 = convert trunc u32 i64 %x4
    %r4 = call i64 @word(%w4, 7)
    %m4 = binary mul i64 %h3, 31
    %h4 = binary add i64 %m4, %r4
    %x5 = binary add i64 %i, 9223372036854775807
    %r5 = call i64 @ends(%x5, 7)
    %m5 = binary mul i64 %h4, 31
    %h5 = binary add i64 %m5, %r5
    %x6 = binary add i64 %i, -9223372032559808513
    %r6 = call i64 @ends(%x6, 7)
    %m6 = binary mul i64 %h5, 31
    %h6 = binary add i64 %m6, %r6
    %n = binary add i64 %i, 1
    %more = cmp ne i64 %n, 33
    branch %more, ^next, ^done
  block ^done:
    %wrong = cmp ne i64 %h6, -9202218453917843585
    %result = convert zext i32 i1 %wrong
    return i32 %result
}
