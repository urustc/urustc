# Only the least value overflows when 1 is subtracted, so a comparison with 1
# tells it from all others, and the 64-bit constant needs no register.
function @other(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %y = binary mul i64 %x, 3
    return i64 %y
}
function @jump(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %least = cmp eq i64 %x, -9223372036854775808
    branch %least, ^none, ^some
  block ^none:
    return i64 1
  block ^some:
    %y = call i64 @other(%x)
    return i64 %y
}
function @memory(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %x = load i64 %p
    %some = cmp ne i64 %x, -9223372036854775808
    %r = select i64 %some, 5, 9
    return i64 %r
}
function @kept(%p : ptr) -> i1 [no_inline=yes] {
  block ^entry:
    %x = load i64 %p
    %least = cmp eq i64 %x, -9223372036854775808
    return i1 %least
}
function @choose(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %least = cmp eq i64 %x, -9223372036854775808
    %r = select i64 %least, %y, %x
    return i64 %r
}

# An order needs the constant itself, and 32 bits fit into the instruction.
function @order(%x : i64) -> i1 [no_inline=yes] {
  block ^entry:
    %above = cmp ugt i64 %x, -9223372036854775808
    return i1 %above
}
function @narrow(%x : i32) -> i1 [no_inline=yes] {
  block ^entry:
    %least = cmp eq i32 %x, -2147483648
    return i1 %least
}

function @main() -> i32 [role=entry] {
  slot $data : obj<16x8>
  block ^entry:
    %data = addr $data
    store i64 -9223372036854775808, %data
    %other = index i64 %data, 1
    store i64 9223372036854775807, %other
    jump ^try1
  block ^try1:
    %r1 = call i64 @jump(-9223372036854775808)
    %bad1 = cmp ne i64 %r1, 1
    branch %bad1, ^fail1, ^try2
  block ^fail1:
    return i32 1
  block ^try2:
    %r2 = call i64 @jump(1)
    %bad2 = cmp ne i64 %r2, 3
    branch %bad2, ^fail2, ^try3
  block ^fail2:
    return i32 2
  block ^try3:
    %r3 = call i64 @jump(9223372036854775807)
    %bad3 = cmp ne i64 %r3, 9223372036854775805
    branch %bad3, ^fail3, ^try4
  block ^fail3:
    return i32 3
  block ^try4:
    %r4 = call i64 @jump(-9223372036854775807)
    %bad4 = cmp ne i64 %r4, -9223372036854775805
    branch %bad4, ^fail4, ^try5
  block ^fail4:
    return i32 4
  block ^try5:
    %r5 = call i64 @memory(%data)
    %bad5 = cmp ne i64 %r5, 9
    branch %bad5, ^fail5, ^try6
  block ^fail5:
    return i32 5
  block ^try6:
    %r6 = call i64 @memory(%other)
    %bad6 = cmp ne i64 %r6, 5
    branch %bad6, ^fail6, ^try7
  block ^fail6:
    return i32 6
  block ^try7:
    %r7 = call i1 @kept(%data)
    %bad7 = cmp ne i1 %r7, 1
    branch %bad7, ^fail7, ^try8
  block ^fail7:
    return i32 7
  block ^try8:
    %r8 = call i1 @kept(%other)
    %bad8 = cmp ne i1 %r8, 0
    branch %bad8, ^fail8, ^try9
  block ^fail8:
    return i32 8
  block ^try9:
    %r9 = call i64 @choose(-9223372036854775808, 4)
    %bad9 = cmp ne i64 %r9, 4
    branch %bad9, ^fail9, ^try10
  block ^fail9:
    return i32 9
  block ^try10:
    %r10 = call i64 @choose(9223372036854775807, 4)
    %bad10 = cmp ne i64 %r10, 9223372036854775807
    branch %bad10, ^fail10, ^try11
  block ^fail10:
    return i32 10
  block ^try11:
    %r11 = call i64 @choose(0, 4)
    %bad11 = cmp ne i64 %r11, 0
    branch %bad11, ^fail11, ^try12
  block ^fail11:
    return i32 11
  block ^try12:
    %r12 = call i1 @order(-9223372036854775808)
    %bad12 = cmp ne i1 %r12, 0
    branch %bad12, ^fail12, ^try13
  block ^fail12:
    return i32 12
  block ^try13:
    %r13 = call i1 @order(-1)
    %bad13 = cmp ne i1 %r13, 1
    branch %bad13, ^fail13, ^try14
  block ^fail13:
    return i32 13
  block ^try14:
    %r14 = call i1 @order(1)
    %bad14 = cmp ne i1 %r14, 0
    branch %bad14, ^fail14, ^try15
  block ^fail14:
    return i32 14
  block ^try15:
    %r15 = call i1 @narrow(-2147483648)
    %bad15 = cmp ne i1 %r15, 1
    branch %bad15, ^fail15, ^try16
  block ^fail15:
    return i32 15
  block ^try16:
    %r16 = call i1 @narrow(1)
    %bad16 = cmp ne i1 %r16, 0
    branch %bad16, ^fail16, ^good
  block ^fail16:
    return i32 16
  block ^good:
    return i32 0
}
