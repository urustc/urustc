function @sink(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %s = binary add i64 %x, %y
    %r = binary xor i64 %s, 17
    return i64 %r
}

function @cross_block_lea_store(%base : ptr, %idx : i64, %val : u32, %flag : i1) -> i64 [no_inline=yes] {
  block ^entry:
    branch %flag, ^store_it, ^skip
  block ^store_it:
    %s = binary mul i64 %idx, 4
    %p = index i8 %base, %s
    %q = index i8 %p, 8
    store u32 %val, %q
    jump ^done
  block ^skip:
    jump ^done
  block ^done:
    %n = call i64 @sink(%idx, 1)
    return i64 %n
}

function @live_cross_block_lea(%base : ptr, %idx : i64, %val : u32) -> ptr [no_inline=yes] {
  block ^entry:
    %p = index u32 %base, %idx
    store u32 %val, %p
    jump ^done
  block ^done:
    return ptr %p
}

function @subfield_frame_share(%a0 : i64, %a1 : i64, %b0 : i64, %b1 : i64) -> i64 [no_inline=yes] {
  slot $first : obj<16x8>
  slot $second : obj<16x8>
  block ^entry:
    %p0 = addr $first
    store i64 %a0, %p0
    %p0_8 = index i8 %p0, 8
    store i64 %a1, %p0_8
    %c0 = call i64 @sink(%a0, %a1)
    %r0 = load i64 %p0
    %r1 = load i64 %p0_8
    %s0 = binary add i64 %r0, %r1
    %s1 = binary add i64 %s0, %c0
    %p1 = addr $second
    store i64 %b0, %p1
    %p1_8 = index i8 %p1, 8
    store i64 %b1, %p1_8
    %c1 = call i64 @sink(%b0, %b1)
    %r2 = load i64 %p1
    %r3 = load i64 %p1_8
    %s2 = binary add i64 %r2, %r3
    %s3 = binary add i64 %s2, %c1
    %out = binary add i64 %s1, %s3
    return i64 %out
}

function @overlapping_subfield_kept(%a0 : i64, %a1 : i64, %b0 : i64, %b1 : i64) -> i64 [no_inline=yes] {
  slot $first : obj<16x8>
  slot $second : obj<16x8>
  block ^entry:
    %p0 = addr $first
    store i64 %a0, %p0
    %p1 = addr $second
    store i64 %b0, %p1
    %p1_8 = index i8 %p1, 8
    store i64 %b1, %p1_8
    %c0 = call i64 @sink(%b0, %b1)
    %r2 = load i64 %p1
    %r3 = load i64 %p1_8
    %p0_8 = index i8 %p0, 8
    store i64 %a1, %p0_8
    %c1 = call i64 @sink(%a0, %a1)
    %r0 = load i64 %p0
    %r1 = load i64 %p0_8
    %s0 = binary add i64 %r0, %r1
    %s1 = binary add i64 %r2, %r3
    %s2 = binary add i64 %s0, %s1
    %s3 = binary add i64 %s2, %c0
    %out = binary add i64 %s3, %c1
    return i64 %out
}

function @copybytes_subfield_offset_kept(%a : u32, %b : u32, %c : u32) -> i64 [no_inline=yes] {
  slot $src : obj<16x4>
  slot $dst : obj<20x4>
  block ^entry:
    %ps = addr $src
    store u32 %a, %ps
    %ps4 = index i8 %ps, 4
    store u32 %b, %ps4
    %ps8 = index i8 %ps, 8
    store u32 %c, %ps8
    %ps12 = index i8 %ps, 12
    store u32 7, %ps12
    %pd = addr $dst
    store u32 1, %pd
    %pd4 = index i8 %pd, 4
    copyobj 16x4 %ps, %pd4
    %k = call i64 @sink(1, 2)
    %r0 = load u32 %pd4
    %pd8 = index i8 %pd, 8
    %r1 = load u32 %pd8
    %pd12 = index i8 %pd, 12
    %r2 = load u32 %pd12
    %pd16 = index i8 %pd, 16
    %r3 = load u32 %pd16
    %s0 = binary add u32 %r0, %r1
    %s1 = binary add u32 %r2, %r3
    %s2 = binary add u32 %s0, %s1
    %s3 = convert zext i64 u32 %s2
    %out = binary add i64 %s3, %k
    return i64 %out
}

function @main() -> i32 [role=entry] {
  slot $arr : obj<32x8>
  block ^entry:
    %a = addr $arr
    zeroinit 32x8 %a
    %r0 = call i64 @cross_block_lea_store(%a, 1, 77, 1)
    %a12 = index i8 %a, 12
    %v0 = load u32 %a12
    %p = call ptr @live_cross_block_lea(%a, 2, 99)
    %v1 = load u32 %p
    %r2 = call i64 @subfield_frame_share(10, 20, 30, 40)
    %r3 = call i64 @overlapping_subfield_kept(10, 20, 30, 40)
    %r4 = call i64 @copybytes_subfield_offset_kept(11, 22, 33)
    %e0 = cmp ne i64 %r0, 19
    %e1 = cmp ne u32 %v0, 77
    %e2 = cmp ne u32 %v1, 99
    %e3 = cmp ne i64 %r2, 202
    %e4 = cmp ne i64 %r3, 202
    %e5 = cmp ne i64 %r4, 91
    %b0 = binary or i64 %e0, %e1
    %b1 = binary or i64 %e2, %e3
    %b2 = binary or i64 %b0, %b1
    %b3 = binary or i64 %b2, %e4
    %bad = binary or i64 %b3, %e5
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
