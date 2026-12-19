function @trap_oob() -> void [no_inline=yes, return=noreturn] {
  block ^entry:
    unreachable
}

function @hash_ctz_bounds(%mask : i64, %len : i64, %h : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %ok_len = cmp ne i64 %len, 0
    branch %ok_len, ^has_len, ^done
  block ^has_len:
    %m = binary sub i64 %len, 1
    %idx = binary and i64 %h, %m
    %oob = cmp uge i64 %idx, %len
    branch %oob, ^trap, ^inb
  block ^trap:
    call void @trap_oob()
    unreachable
  block ^inb:
    %nz = cmp ne i64 %mask, 0
    branch %nz, ^hit, ^done
  block ^hit:
    %sent = binary or i64 %mask, -9223372036854775808
    %tz = unary ctz i64 %sent
    %slot = binary ushr i64 %tz, 3
    %bad = cmp uge i64 %slot, 8
    branch %bad, ^trap, ^good
  block ^good:
    %res = binary add i64 %idx, %slot
    return i64 %res
  block ^done:
    return i64 0
}

function @u32_add_no_wrap(%a : u32, %b : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %ea = convert zext i64 u32 %a
    %eb = convert zext i64 u32 %b
    %sum = binary add i64 %ea, %eb
    %ov = cmp ult i64 %sum, %ea
    branch %ov, ^trap, ^ok
  block ^trap:
    call void @trap_oob()
    unreachable
  block ^ok:
    %diff = binary sub i64 %sum, %ea
    return i64 %diff
}

function @zero_ctz_guard(%mask : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %sent = binary or i64 %mask, -9223372036854775808
    %tz = unary ctz i64 %sent
    return i64 %tz
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %r0 = call i64 @hash_ctz_bounds(65536, 16, 37)
    %r1 = call i64 @u32_add_no_wrap(4000000000, 3000000000)
    %r2 = call i64 @zero_ctz_guard(0)
    %e0 = cmp ne i64 %r0, 7
    %e1 = cmp ne i64 %r1, 3000000000
    %e2 = cmp ne i64 %r2, 63
    %a0 = binary or i64 %e0, %e1
    %bad = binary or i64 %a0, %e2
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
