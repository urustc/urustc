function @fill_res(%out : ptr, %tag : i64, %v : i64) -> void [no_inline=yes] {
  block ^entry:
    store i64 %tag, %out
    %p16 = index i8 %out, 16
    store i64 %v, %p16
    %p24 = index i8 %out, 24
    %v2 = binary add i64 %v, 1
    store i64 %v2, %p24
    %p32 = index i8 %out, 32
    %v3 = binary add i64 %v, 2
    store i64 %v3, %p32
    %p40 = index i8 %out, 40
    %v4 = binary add i64 %v, 3
    store i64 %v4, %p40
    return void
}

function @drop_buf(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    store i64 99, %p
    return void
}

function @sink_past_diamond(%ret : ptr, %buf : ptr, %cap : i64, %tag : i64, %v : i64) -> i64 [no_inline=yes] {
  slot $res : obj<64x8>
  block ^entry:
    %a = addr $res
    call void @fill_res(%a, %tag, %v)
    %t = load i64 %a
    %p16 = index i8 %a, 16
    %v1 = load v128 %p16
    %p32 = index i8 %a, 32
    %v2 = load v128 %p32
    %ok = cmp eq i64 %t, 0
    branch %ok, ^fast, ^err
  block ^fast:
    store i64 0, %ret
    return i64 1
  block ^err:
    %no_drop = cmp eq i64 %cap, 0
    branch %no_drop, ^err_ret, ^do_drop
  block ^do_drop:
    call void @drop_buf(%buf)
    jump ^err_ret
  block ^err_ret:
    store i64 %t, %ret
    %r16 = index i8 %ret, 16
    store v128 %v1, %r16
    %r32 = index i8 %ret, 32
    store v128 %v2, %r32
    return i64 2
}

function @keep_multi_pred(%ret : ptr, %tag : i64, %v : i64) -> i64 [no_inline=yes] {
  slot $res : obj<64x8>
  block ^entry:
    %a = addr $res
    call void @fill_res(%a, %tag, %v)
    %t = load i64 %a
    %p16 = index i8 %a, 16
    %v1 = load v128 %p16
    %ok = cmp eq i64 %t, 0
    branch %ok, ^fast, ^err
  block ^fast:
    store i64 0, %ret
    jump ^join
  block ^err:
    store i64 %t, %ret
    jump ^join
  block ^join:
    %r16 = index i8 %ret, 16
    store v128 %v1, %r16
    return i64 %t
}

function @main() -> i32 [role=entry] {
  slot $ret : obj<64x8>
  slot $buf : obj<8x8>
  block ^entry:
    %rp = addr $ret
    %bp = addr $buf
    store i64 0, %bp
    %a = call i64 @sink_past_diamond(%rp, %bp, 0, 0, 10)
    %b = call i64 @sink_past_diamond(%rp, %bp, 1, 7, 20)
    %r16 = index i8 %rp, 16
    %w1 = load i64 %r16
    %r32 = index i8 %rp, 32
    %w2 = load i64 %r32
    %bw = load i64 %bp
    %c = call i64 @keep_multi_pred(%rp, 5, 30)
    %w3 = load i64 %r16
    %e0 = cmp ne i64 %a, 1
    %e1 = cmp ne i64 %b, 2
    %e2 = cmp ne i64 %w1, 20
    %e3 = cmp ne i64 %w2, 22
    %e4 = cmp ne i64 %bw, 99
    %e5 = cmp ne i64 %c, 5
    %e6 = cmp ne i64 %w3, 30
    %o0 = binary or i64 %e0, %e1
    %o1 = binary or i64 %e2, %e3
    %o2 = binary or i64 %e4, %e5
    %o3 = binary or i64 %o0, %o1
    %o4 = binary or i64 %o2, %e6
    %bad = binary or i64 %o3, %o4
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
