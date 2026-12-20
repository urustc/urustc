function @sink_spill(%a : i64, %b : i64, %c : i64, %d : i64, %e : i64, %f : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %s0 = binary add i64 %a, %b
    %s1 = binary add i64 %c, %d
    %s2 = binary add i64 %e, %f
    %t0 = binary xor i64 %s0, %s1
    %t1 = binary add i64 %t0, %s2
    return i64 %t1
}

function @home_across_xmm(
  %q : ptr, %a : i64, %b : i64, %c : i64, %d : i64, %e : i64, %p : ptr
) -> i64 [no_inline=yes] {
  block ^entry:
    %r = call i64 @sink_spill(%a, %b, %c, %d, %e, %a)
    %v0 = load i64 %p
    %vec = load v128 %q
    %mask = vector pmovmskb %vec
    %m64 = convert zext i64 i32 %mask
    %p8 = index i8 %p, 8
    %v1 = load i64 %p8
    %s0 = binary add i64 %v0, %v1
    %s1 = binary add i64 %s0, %m64
    %s2 = binary add i64 %s1, %r
    %s3 = binary add i64 %s2, %a
    %s4 = binary add i64 %s3, %b
    %s5 = binary add i64 %s4, %c
    %s6 = binary add i64 %s5, %d
    %s7 = binary add i64 %s6, %e
    %s8 = binary add i64 %s7, %a
    return i64 %s8
}

function @volatile_fmov_keeps_reload(%p : ptr, %q : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %v0 = load volatile v128 %q
    store volatile v128 %v0, %p
    %w = load i64 %p
    %r = binary add i64 %w, %n
    return i64 %r
}

function @lea_add_fold(%base : i64, %idx : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %s = binary shl i64 %idx, 3
    %a = binary add i64 %s, %base
    %r = binary xor i64 %a, %idx
    return i64 %r
}

function @live_lea_kept(%base : ptr, %idx : i64, %out : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %p = index i64 %base, %idx
    %p1 = index i8 %p, 16
    %v = load i64 %p1
    store ptr %p1, %out
    return i64 %v
}

function @main() -> i32 [role=entry] {
  slot $arr : obj<64x16>
  slot $vec : obj<16x16>
  slot $out : obj<8x8>
  block ^entry:
    %a = addr $arr
    %v = addr $vec
    %o = addr $out
    store i64 11, %a
    %a8 = index i8 %a, 8
    store i64 22, %a8
    %a16 = index i8 %a, 16
    store i64 33, %a16
    %a24 = index i8 %a, 24
    store i64 44, %a24
    store i64 -1, %v
    %v8 = index i8 %v, 8
    store i64 0, %v8
    %r0 = call i64 @home_across_xmm(%v, 1, 2, 3, 4, 5, %a)
    %r1 = call i64 @volatile_fmov_keeps_reload(%v, %v, 5)
    %r2 = call i64 @lea_add_fold(100, 3)
    %r3 = call i64 @live_lea_kept(%a, 1, %o)
    %saved = load ptr %o
    %chk = load i64 %saved
    %e0 = cmp ne i64 %r0, 314
    %e1 = cmp ne i64 %r1, 4
    %e2 = cmp ne i64 %r2, 127
    %e3 = cmp ne i64 %r3, 44
    %e4 = cmp ne i64 %chk, 44
    %b0 = binary or i64 %e0, %e1
    %b1 = binary or i64 %e2, %e3
    %b2 = binary or i64 %b0, %b1
    %bad = binary or i64 %b2, %e4
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
