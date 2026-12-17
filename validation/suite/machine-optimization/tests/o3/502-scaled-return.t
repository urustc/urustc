# Use a scaled input only in the returned sum.
function @scaled(%a : u32, %b : u32, %c : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %first = binary add u32 %a, %c
    %scale = binary mul u32 %b, 8
    %sum = binary add u32 %first, %scale
    return u32 %sum
}

# Both arms share a return block.
function @checked(%a : u32, %b : u32, %c : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %in = cmp ult u32 %b, 128
    branch %in, ^work, ^exit
  block ^work:
    %first = binary add u32 %a, %c
    %scale = binary mul u32 %b, 4
    %sum = binary add u32 %first, %scale
    jump ^exit
  block ^exit:
    %out = phi u32 [^entry: 512, ^work: %sum]
    return u32 %out
}

# The caller observes the scaled value as well as the sum.
function @save(%a : u32, %b : u32, %c : u32, %p : ptr) -> u32 [no_inline=yes] {
  block ^entry:
    %first = binary add u32 %a, %c
    %scale = binary mul u32 %b, 8
    %sum = binary add u32 %first, %scale
    store volatile u32 %scale, %p
    return u32 %sum
}

function @main() -> i32 [role=entry] {
  slot $out : obj<4x4>
  block ^entry:
    %slot = addr $out
    %a = call u32 @scaled(3, 11, 5)
    %b = call u32 @scaled(2, 536870911, 7)
    %c = call u32 @save(2, 5, 3, %slot)
    %d = load volatile u32 %slot
    %e = call u32 @checked(3, 64, 5)
    %f = call u32 @checked(3, 128, 5)
    %ee = cmp eq u32 %e, 264
    %ff = cmp eq u32 %f, 512
    %ef = binary and i64 %ee, %ff
    %aa = cmp eq u32 %a, 96
    %bb = cmp eq u32 %b, 1
    %cc = cmp eq u32 %c, 45
    %dd = cmp eq u32 %d, 40
    %ab = binary and i64 %aa, %bb
    %cd = binary and i64 %cc, %dd
    %abcd = binary and i64 %ab, %cd
    %ok = binary and i64 %abcd, %ef
    branch %ok, ^yes, ^no
  block ^yes:
    return i32 0
  block ^no:
    return i32 1
}
