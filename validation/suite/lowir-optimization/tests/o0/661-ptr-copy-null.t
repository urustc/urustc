function @opt_ptr(%p : ptr) -> ptr [no_inline=yes] {
  block ^entry:
    %bits = copy i64 %p
    %is_null = cmp eq i64 %bits, 0
    %res = select ptr %is_null, 0, %p
    return ptr %res
}

function @pair_eq(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %q = index inbounds i8 %p, 8
    %a = copy i64 %p
    %b = copy i64 %q
    %eq = cmp eq i64 %a, %b
    return i64 %eq
}

function @non_zero(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %bits = copy i64 %p
    %is_one = cmp eq i64 %bits, 1
    return i64 %is_one
}

function @main() -> i32 [role=entry] {
  slot $buf : obj<16x8>
  block ^entry:
    %p = addr $buf
    %r0 = call ptr @opt_ptr(%p)
    %r1 = call ptr @opt_ptr(0)
    %r2 = call i64 @pair_eq(%p)
    %r3 = call i64 @non_zero(%p)
    %e0 = cmp ne ptr %r0, %p
    %e1 = cmp ne ptr %r1, 0
    %e2 = cmp ne i64 %r2, 0
    %e3 = cmp ne i64 %r3, 0
    %o0 = binary or i1 %e0, %e1
    %o1 = binary or i1 %e2, %e3
    %bad = binary or i1 %o0, %o1
    %code = select i32 %bad, 1, 0
    return i32 %code
}
