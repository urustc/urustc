# Batch 98: preserve live 64-bit/32-bit rotates through ushr/and projections
# so codegen-native emits rol/ror, and widen zero comparisons of narrow
# truncations whose upper source bits are already known zero.

function @hashbrown_rot26(%x : i64, %mask : i64) -> i64 {
  block ^entry:
    %l = binary shl i64 %x, 26
    %r = binary ushr i64 %x, 38
    %rot = binary or i64 %l, %r
    %h1 = binary and i64 %rot, %mask
    %h2 = binary ushr i64 %rot, 57
    %sum = binary add i64 %h1, %h2
    return i64 %sum
}

function @pmovmskb_wide_zero_test(%v : v128, %a : i32, %b : i32) -> i32 {
  block ^entry:
    %m32 = vector pmovmskb %v
    %m16 = convert trunc u16 i32 %m32
    %nz = cmp ne u16 %m16, 0
    branch %nz, ^yes, ^no
  block ^yes:
    return i32 %a
  block ^no:
    return i32 %b
}

function @main() -> i32 {
  slot $buf : obj<16x16>
  block ^entry:
    %bp = addr $buf
    zeroinit 16x16 %bp
    %b2 = index u8 %bp, 2
    store u8 128, %b2
    %v = load v128 %bp
    %z = vector pzero
    %r0 = call i64 @hashbrown_rot26(4660, 63)
    %r1 = call i64 @hashbrown_rot26(-2401053088876216593, 255)
    %t0 = call i32 @pmovmskb_wide_zero_test(%v, 11, 22)
    %t1 = call i32 @pmovmskb_wide_zero_test(%z, 11, 22)
    %c0 = cmp ne i64 %r0, 0
    %c1 = cmp ne i64 %r1, 346
    %c2 = cmp ne i32 %t0, 11
    %c3 = cmp ne i32 %t1, 22
    %e0 = binary or i1 %c0, %c1
    %e1 = binary or i1 %c2, %c3
    %err = binary or i1 %e0, %e1
    %out = convert zext i32 i1 %err
    return i32 %out
}
