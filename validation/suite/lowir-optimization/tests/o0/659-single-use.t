# A private round has a single use. Removing the call does not duplicate
# the expanded sequence of steps. Keep every step in order.
function @step(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %y = binary add u32 %x, 1
    return u32 %y
}

function @block(%x : u32) -> u32 [binding=internal, force_inline=yes] {
  block ^entry:
    %s0 = call u32 @step(%x)
    %s1 = call u32 @step(%s0)
    %s2 = call u32 @step(%s1)
    %s3 = call u32 @step(%s2)
    %s4 = call u32 @step(%s3)
    %s5 = call u32 @step(%s4)
    %s6 = call u32 @step(%s5)
    %s7 = call u32 @step(%s6)
    %s8 = call u32 @step(%s7)
    %s9 = call u32 @step(%s8)
    %s10 = call u32 @step(%s9)
    %s11 = call u32 @step(%s10)
    %s12 = call u32 @step(%s11)
    %s13 = call u32 @step(%s12)
    %s14 = call u32 @step(%s13)
    %s15 = call u32 @step(%s14)
    %s16 = call u32 @step(%s15)
    %s17 = call u32 @step(%s16)
    %s18 = call u32 @step(%s17)
    %s19 = call u32 @step(%s18)
    %s20 = call u32 @step(%s19)
    %s21 = call u32 @step(%s20)
    %s22 = call u32 @step(%s21)
    %s23 = call u32 @step(%s22)
    %s24 = call u32 @step(%s23)
    %s25 = call u32 @step(%s24)
    %s26 = call u32 @step(%s25)
    %s27 = call u32 @step(%s26)
    %s28 = call u32 @step(%s27)
    %s29 = call u32 @step(%s28)
    %s30 = call u32 @step(%s29)
    %s31 = call u32 @step(%s30)
    return u32 %s31
}

function @round(%x : u32) -> u32 [binding=internal] {
  block ^entry:
    %s0 = call u32 @block(%x)
    %s1 = call u32 @block(%s0)
    %s2 = call u32 @block(%s1)
    %s3 = call u32 @block(%s2)
    %s4 = call u32 @block(%s3)
    %s5 = call u32 @block(%s4)
    %s6 = call u32 @block(%s5)
    %s7 = call u32 @block(%s6)
    %s8 = call u32 @block(%s7)
    %s9 = call u32 @block(%s8)
    %s10 = call u32 @block(%s9)
    %s11 = call u32 @block(%s10)
    %s12 = call u32 @block(%s11)
    %s13 = call u32 @block(%s12)
    %s14 = call u32 @block(%s13)
    %s15 = call u32 @block(%s14)
    %s16 = call u32 @block(%s15)
    %s17 = call u32 @block(%s16)
    %s18 = call u32 @block(%s17)
    %s19 = call u32 @block(%s18)
    %s20 = call u32 @block(%s19)
    %s21 = call u32 @block(%s20)
    %s22 = call u32 @block(%s21)
    %s23 = call u32 @block(%s22)
    %s24 = call u32 @block(%s23)
    %s25 = call u32 @block(%s24)
    %s26 = call u32 @block(%s25)
    %s27 = call u32 @block(%s26)
    %s28 = call u32 @block(%s27)
    %s29 = call u32 @block(%s28)
    %s30 = call u32 @block(%s29)
    %s31 = call u32 @block(%s30)
    %s32 = call u32 @block(%s31)
    return u32 %s32
}

function @run(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %s0 = call u32 @round(%x)
    return u32 %s0
}

function @main() -> i32 {
  block ^entry:
    %v = call u32 @run(9)
    %s = binary xor u32 %v, 1065
    return i32 %s
}
