function @cold_fail(%code : i32) -> void [no_inline=yes, cold=yes, return=noreturn] {
  block ^entry:
    unreachable
}

function @tail_helper(%p : ptr, %idx : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %q = index i64 %p, %idx
    %v = load i64 %q
    %r = binary add i64 %v, 7
    return i64 %r
}

function @fast_ret_cold_call(%p : ptr, %len : i64, %idx : i64) -> f64 [no_inline=yes] {
  block ^entry:
    %ok = cmp ult i64 %idx, %len
    branch %ok, ^hit, ^fail
  block ^hit:
    %q = index f64 %p, %idx
    %v = load f64 %q
    %r = binary add f64 %v, 1.5
    return f64 %r
  block ^fail:
    call void @cold_fail(1)
    unreachable
}

function @fast_tail_cold_call(%p : ptr, %len : i64, %idx : i64, %flag : i32) -> i64 [no_inline=yes] {
  block ^entry:
    %ok = cmp ult i64 %idx, %len
    branch %ok, ^check, ^fail
  block ^check:
    %z = cmp eq i32 %flag, 0
    branch %z, ^fast, ^tail
  block ^fast:
    %q = index i64 %p, %idx
    %v = load i64 %q
    return i64 %v
  block ^tail:
    %t = call i64 @tail_helper(%p, %idx)
    return i64 %t
  block ^fail:
    call void @cold_fail(2)
    unreachable
}

function @hot_entry_call(%p : ptr, %idx : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %v = call i64 @tail_helper(%p, %idx)
    %r = binary add i64 %v, 1
    return i64 %r
}

function @main() -> i32 [role=entry] {
  slot $fs : obj<16x8>
  slot $is : obj<16x8>
  block ^entry:
    %fp = addr $fs
    %ip = addr $is
    store f64 2.5, %fp
    %fp8 = index i8 %fp, 8
    store f64 4.5, %fp8
    store i64 10, %ip
    %ip8 = index i8 %ip, 8
    store i64 20, %ip8
    %f = call f64 @fast_ret_cold_call(%fp, 2, 1)
    %fi = convert fptosi i64 f64 %f
    %t0 = call i64 @fast_tail_cold_call(%ip, 2, 1, 0)
    %t1 = call i64 @fast_tail_cold_call(%ip, 2, 1, 1)
    %h0 = call i64 @hot_entry_call(%ip, 0)
    %e0 = cmp ne i64 %fi, 6
    %e1 = cmp ne i64 %t0, 20
    %e2 = cmp ne i64 %t1, 27
    %e3 = cmp ne i64 %h0, 18
    %a0 = binary or i64 %e0, %e1
    %a1 = binary or i64 %e2, %e3
    %bad = binary or i64 %a0, %a1
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
