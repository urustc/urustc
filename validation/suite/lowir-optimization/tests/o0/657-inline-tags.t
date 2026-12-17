global @last : u32 = 0

function @step(%x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %r = binary add u32 %x, 1
    return u32 %r
}

function @dispatch(%tag : u32, %x : u32) -> u32 {
  block ^entry:
    store volatile u32 %tag, @last
    %ok = cmp ugt u32 6, %tag
    branch %ok, ^small, ^large
  block ^small:
    %z = binary add u32 %x, %tag
    return u32 %z
  block ^large:
    %r0 = call u32 @step(%x)
    %r1 = call u32 @step(%r0)
    %r2 = call u32 @step(%r1)
    %r3 = call u32 @step(%r2)
    %r4 = call u32 @step(%r3)
    %r5 = call u32 @step(%r4)
    %r6 = call u32 @step(%r5)
    %r7 = call u32 @step(%r6)
    %r8 = call u32 @step(%r7)
    %r9 = call u32 @step(%r8)
    return u32 %r9
}

function @small(%k : u32, %x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %first = cmp eq u32 %k, 0
    %tag = select u32 %first, 2, 5
    %v = call u32 @dispatch(%tag, %x)
    return u32 %v
}

function @mixed(%k : u32, %x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %first = cmp eq u32 %k, 0
    %tag = select u32 %first, 2, 6
    %v = call u32 @dispatch(%tag, %x)
    return u32 %v
}

function @main() -> i32 {
  block ^entry:
    %a = call u32 @small(0, 11)
    %b = call u32 @small(1, 13)
    %c = call u32 @mixed(1, 17)
    %d = binary xor u32 %a, 13
    %e = binary xor u32 %b, 18
    %f = binary xor u32 %c, 27
    %g = binary or u32 %d, %e
    %h = binary or u32 %g, %f
    return i32 %h
}
