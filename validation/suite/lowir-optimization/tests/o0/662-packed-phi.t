function @opt_u32(%k : i32, %x : u32, %y : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %c = cmp eq i32 %k, 0
    branch %c, ^left, ^right
  block ^left:
    %lx = convert zext i64 u32 %x
    %ls = binary shl i64 %lx, 32
    %lp = binary or i64 %ls, 1
    jump ^join
  block ^right:
    %ry = convert zext i64 u32 %y
    %rs = binary shl i64 %ry, 32
    %rp = binary or i64 %rs, 1
    jump ^join
  block ^join:
    %packed = phi i64 [^left: %lp, ^right: %rp]
    %tag = convert trunc u8 i64 %packed
    %ok = cmp eq u8 %tag, 1
    branch %ok, ^some, ^none
  block ^some:
    %hi = binary ushr i64 %packed, 32
    %val = convert trunc u32 i64 %hi
    return u32 %val
  block ^none:
    return u32 999
}

function @byte_stages(%c : i32, %d : i32, %a : u8) -> u32 [no_inline=yes] {
  block ^entry:
    %k0 = cmp eq i32 %c, 0
    branch %k0, ^a0, ^a1
  block ^a0:
    %za = convert zext u32 u8 %a
    %sa = binary shl u32 %za, 24
    %p0 = binary or u32 %sa, 1049604
    jump ^m0
  block ^a1:
    jump ^m0
  block ^m0:
    %w0 = phi u32 [^a0: %p0, ^a1: 269486088]
    %b1s = binary ushr u32 %w0, 8
    %b1 = convert trunc u8 u32 %b1s
    %b2s = binary ushr u32 %w0, 16
    %b2 = convert trunc u8 u32 %b2s
    %b3 = binary ushr u32 %w0, 24
    %z1 = convert zext u32 u8 %b1
    %s1 = binary shl u32 %z1, 8
    %z2 = convert zext u32 u8 %b2
    %s2 = binary shl u32 %z2, 16
    %s3 = binary shl u32 %b3, 24
    %t0 = binary or u32 %s1, %s2
    %repack = binary or u32 %t0, %s3
    %k1 = cmp eq i32 %d, 0
    branch %k1, ^m1, ^a2
  block ^a2:
    jump ^m1
  block ^m1:
    %w1 = phi u32 [^m0: %repack, ^a2: 134744072]
    %x1s = binary ushr u32 %w1, 8
    %x1 = convert trunc u8 u32 %x1s
    %x2s = binary ushr u32 %w1, 16
    %x2 = convert trunc u8 u32 %x2s
    %x3s = binary ushr u32 %w1, 24
    %x3 = convert trunc u8 u32 %x3s
    %u1 = convert zext u32 u8 %x1
    %u2 = convert zext u32 u8 %x2
    %u3 = convert zext u32 u8 %x3
    %s01 = binary add u32 %u1, %u2
    %sum = binary add u32 %s01, %u3
    return u32 %sum
}

function @escape_packed(%k : i32, %x : u32, %y : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %c = cmp eq i32 %k, 0
    branch %c, ^left, ^right
  block ^left:
    %lx = convert zext i64 u32 %x
    %ls = binary shl i64 %lx, 32
    %lp = binary or i64 %ls, 1
    jump ^join
  block ^right:
    %ry = convert zext i64 u32 %y
    %rs = binary shl i64 %ry, 32
    %rp = binary or i64 %rs, 2
    jump ^join
  block ^join:
    %packed = phi i64 [^left: %lp, ^right: %rp]
    return i64 %packed
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %r0 = call u32 @opt_u32(0, 17, 29)
    %r1 = call u32 @opt_u32(1, 17, 29)
    %r2 = call u32 @byte_stages(0, 0, 5)
    %r3 = call u32 @byte_stages(1, 0, 5)
    %r4 = call u32 @byte_stages(0, 1, 5)
    %r5 = call i64 @escape_packed(0, 3, 4)
    %r6 = call i64 @escape_packed(1, 3, 4)
    %e0 = cmp ne u32 %r0, 17
    %e1 = cmp ne u32 %r1, 29
    %e2 = cmp ne u32 %r2, 25
    %e3 = cmp ne u32 %r3, 40
    %e4 = cmp ne u32 %r4, 24
    %e5 = cmp ne i64 %r5, 12884901889
    %e6 = cmp ne i64 %r6, 17179869186
    %a0 = binary or i1 %e0, %e1
    %a1 = binary or i1 %e2, %e3
    %a2 = binary or i1 %e4, %e5
    %b0 = binary or i1 %a0, %a1
    %b1 = binary or i1 %a2, %e6
    %bad = binary or i1 %b0, %b1
    %code = select i32 %bad, 1, 0
    return i32 %code
}
