function @grow_hook(%v : ptr) -> void [no_inline=yes] {
  block ^entry:
    store i64 1, %v
    return void
}

function @trap_hook() -> void [no_inline=yes, return=noreturn] {
  block ^entry:
    unreachable
}

function @thread_vec_push(%v : ptr, %len : i64, %cap : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %eq1 = cmp eq i64 %len, %cap
    branch %eq1, ^check_max, ^join
  block ^check_max:
    %ov = cmp uge i64 %len, 4294967295
    branch %ov, ^trap, ^join
  block ^trap:
    call void @trap_hook()
    unreachable
  block ^join:
    %eq2 = cmp eq i64 %len, %cap
    branch %eq2, ^do_grow, ^fast
  block ^do_grow:
    call void @grow_hook(%v)
    return i64 1
  block ^fast:
    return i64 0
}

function @dom_pair_fold(%a : i64, %b : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %gt = cmp ugt i64 %a, %b
    branch %gt, ^hi, ^lo
  block ^hi:
    return i64 1
  block ^lo:
    %le = cmp ule i64 %a, %b
    branch %le, ^ok, ^trap
  block ^trap:
    call void @trap_hook()
    unreachable
  block ^ok:
    return i64 0
}

function @merge_or_cmp(%a : u32, %b : u32) -> u8 [no_inline=yes] {
  block ^entry:
    %c1 = cmp uge u32 %a, %b
    %t1 = convert trunc u8 i64 %c1
    %c2 = cmp ult u32 %b, %a
    %t2 = convert trunc u8 i64 %c2
    %r = binary or u8 %t1, %t2
    return u8 %r
}

function @sub_index_diff(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %end = index u8 %p, %n
    %a = copy i64 %p
    %b = copy i64 %end
    %d = binary sub i64 %b, %a
    return i64 %d
}

function @cross_sign_guard(%a : i64, %b : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %s = cmp lt i64 %a, %b
    branch %s, ^yes, ^no
  block ^yes:
    %u = cmp ult i64 %a, %b
    return i64 %u
  block ^no:
    return i64 2
}

function @main() -> i32 [role=entry] {
  slot $slot : obj<8x8>
  block ^entry:
    %p = addr $slot
    store i64 0, %p
    %r0 = call i64 @thread_vec_push(%p, 3, 8)
    %r1 = call i64 @thread_vec_push(%p, 8, 8)
    %r2 = call i64 @dom_pair_fold(2, 5)
    %r3 = call i64 @dom_pair_fold(7, 5)
    %r4 = call u8 @merge_or_cmp(9, 4)
    %r5 = call u8 @merge_or_cmp(3, 4)
    %r6 = call i64 @sub_index_diff(%p, 24)
    %r7 = call i64 @cross_sign_guard(-1, 1)
    %e0 = cmp ne i64 %r0, 0
    %e1 = cmp ne i64 %r1, 1
    %e2 = cmp ne i64 %r2, 0
    %e3 = cmp ne i64 %r3, 1
    %e4 = cmp ne u8 %r4, 1
    %e5 = cmp ne u8 %r5, 0
    %e6 = cmp ne i64 %r6, 24
    %e7 = cmp ne i64 %r7, 0
    %a0 = binary or i64 %e0, %e1
    %a1 = binary or i64 %e2, %e3
    %a2 = binary or i64 %e4, %e5
    %a3 = binary or i64 %e6, %e7
    %b0 = binary or i64 %a0, %a1
    %b1 = binary or i64 %a2, %a3
    %bad = binary or i64 %b0, %b1
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
