function @ctz_zext(%x : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %nz = cmp ne u32 %x, 0
    branch %nz, ^go, ^zero
  block ^go:
    %c = unary ctz u32 %x
    %w = convert zext i64 u32 %c
    return i64 %w
  block ^zero:
    return i64 32
}

function @pmovmskb_zext(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %v = load v128 %p
    %m = vector pmovmskb %v
    %m16 = convert trunc u16 i32 %m
    %w = convert zext i64 u16 %m16
    return i64 %w
}

function @masked_u32_shl(%x : u32, %s : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %k = binary and u32 %s, 31
    %sh = binary shl u32 %x, %k
    %w = convert zext i64 u32 %sh
    return i64 %w
}

function @swar_imm64(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %a = binary and i64 %x, 9187201950435737471
    %b = binary add i64 %a, 9187201950435737471
    %c = binary or i64 %x, %b
    %d = unary bitnot i64 %c
    %e = binary and i64 %d, -9187201950435737472
    return i64 %e
}

function @main() -> i32 [role=entry] {
  slot $v : obj<16x16>
  block ^entry:
    %vp = addr $v
    store i64 -1, %vp
    %vp8 = index i8 %vp, 8
    store i64 0, %vp8
    %r0 = call i64 @ctz_zext(40)
    %r1 = call i64 @pmovmskb_zext(%vp)
    %r2 = call i64 @masked_u32_shl(1, 35)
    %r3 = call i64 @swar_imm64(72340172838076673)
    %e0 = cmp ne i64 %r0, 3
    %e1 = cmp ne i64 %r1, 255
    %e2 = cmp ne i64 %r2, 8
    %e3 = cmp ne i64 %r3, 0
    %a0 = binary or i64 %e0, %e1
    %a1 = binary or i64 %e2, %e3
    %bad = binary or i64 %a0, %a1
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
