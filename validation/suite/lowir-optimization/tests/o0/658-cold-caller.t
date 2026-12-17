# A cold caller can still benefit from inlining one of its ordinary
# helpers. Calling a cold helper from an ordinary path is different.
function @step(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %r = binary add u32 %x, 1
    return u32 %r
}

function @mix(%x : u32) -> u32 {
  block ^entry:
    %a = call u32 @step(%x)
    %b = binary xor u32 %a, %x
    %c = call u32 @step(%b)
    %d = binary add u32 %c, %a
    %e = call u32 @step(%d)
    %f = binary xor u32 %e, %c
    %g = binary add u32 %f, %b
    return u32 %g
}

function @cold_caller(%x : u32) -> u32 [cold=yes, no_inline=yes] {
  block ^entry:
    %r = call u32 @mix(%x)
    return u32 %r
}

function @rare(%x : u32) -> u32 [cold=yes] {
  block ^entry:
    %a = call u32 @step(%x)
    %b = binary xor u32 %a, %x
    %c = call u32 @step(%b)
    %d = binary add u32 %c, %a
    %e = call u32 @step(%d)
    %f = binary xor u32 %e, %c
    %g = binary add u32 %f, %a
    return u32 %g
}

function @ordinary(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %r = call u32 @rare(%x)
    return u32 %r
}

function @main() -> i32 {
  block ^entry:
    %c = call u32 @cold_caller(9)
    %o = call u32 @ordinary(9)
    %d = binary xor u32 %c, 14
    %e = binary xor u32 %o, 21
    %s = binary or u32 %d, %e
    return i32 %s
}
