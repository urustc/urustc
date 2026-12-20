function @trap_oob() -> void [no_inline=yes, return=noreturn] {
  block ^entry:
    unreachable
}

function @ctz_udiv_bounds(%mask : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %nz = cmp ne i64 %mask, 0
    branch %nz, ^hit, ^done
  block ^hit:
    %tz = unary ctz i64 %mask
    %slot = binary udiv i64 %tz, 8
    %oob = cmp uge i64 %slot, 8
    branch %oob, ^trap, ^good
  block ^trap:
    call void @trap_oob()
    unreachable
  block ^good:
    return i64 %slot
  block ^done:
    return i64 0
}

function @umod_mul_bounds(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %r = binary umod i64 %x, 6
    %scaled = binary mul i64 %r, 4
    %oob = cmp uge i64 %scaled, 32
    branch %oob, ^trap, ^ok
  block ^trap:
    call void @trap_oob()
    unreachable
  block ^ok:
    return i64 %scaled
}

function @ptr_index_diff(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %q = copy nonnull ptr %p
    %end = index u8 %q, %n
    %diff = binary sub ptr %end, %p
    return i64 %diff
}

function @signed_div_guard(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %q = binary div i64 %x, 8
    %oob = cmp uge i64 %q, 8
    branch %oob, ^trap, ^ok
  block ^trap:
    call void @trap_oob()
    unreachable
  block ^ok:
    return i64 %q
}

function @main() -> i32 [role=entry] {
  slot $buf : obj<32x8>
  block ^entry:
    %p = addr $buf
    %r0 = call i64 @ctz_udiv_bounds(65536)
    %r1 = call i64 @umod_mul_bounds(17)
    %r2 = call i64 @ptr_index_diff(%p, 24)
    %r3 = call i64 @signed_div_guard(40)
    %e0 = cmp ne i64 %r0, 2
    %e1 = cmp ne i64 %r1, 20
    %e2 = cmp ne i64 %r2, 24
    %e3 = cmp ne i64 %r3, 5
    %t0 = binary or i64 %e0, %e1
    %t1 = binary or i64 %e2, %e3
    %bad = binary or i64 %t0, %t1
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
