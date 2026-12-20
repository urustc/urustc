declare function @abort() -> void [return=noreturn, unwind=no]

function @relative_ptr_ne(%base : ptr, %idx : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %off = binary mul i64 %idx, 64
    %elem = index u8 %base, %off
    %a = index u8 %elem, 24
    %b = index u8 %elem, 48
    %ne = cmp ne ptr %a, %b
    return i64 %ne
}

function @known_bits_phi_and(%flag : i1, %x : u8) -> i64 [no_inline=yes] {
  block ^entry:
    branch %flag, ^left, ^right
  block ^left:
    jump ^merge
  block ^right:
    %m = binary and u8 %x, 1
    jump ^merge
  block ^merge:
    %v = phi u8 [^left: 0, ^right: %m]
    %eq = cmp eq u8 %v, 2
    return i64 %eq
}

function @known_bits_unsigned_bound(%x : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %m = binary and u32 %x, 3
    %lt = cmp ult u32 %m, 4
    return i64 %lt
}

function @bitmask_nonzero_bound(%x : i64, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %nz = cmp ne i64 %n, 0
    branch %nz, ^work, ^zero
  block ^zero:
    return i64 0
  block ^work:
    %mask = binary sub i64 %n, 1
    %idx = binary and i64 %x, %mask
    %ok = cmp ult i64 %idx, %n
    branch %ok, ^done, ^trap
  block ^done:
    return i64 %idx
  block ^trap:
    call void @abort()
    unreachable
}

function @reverse_slice_bound(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %empty = cmp eq i64 %n, 0
    branch %empty, ^done, ^pre
  block ^pre:
    %last = binary sub i64 %n, 1
    jump ^loop
  block ^loop:
    %i = phi i64 [^pre: 0, ^body: %next]
    %acc = phi i64 [^pre: 0, ^body: %sum]
    %more = cmp ult i64 %i, %n
    branch %more, ^check, ^done
  block ^check:
    %rev = binary sub i64 %last, %i
    %ok = cmp ult i64 %rev, %n
    branch %ok, ^body, ^trap
  block ^body:
    %ptr = index u32 %p, %rev
    %v = load u32 %ptr
    %ext = convert zext i64 u32 %v
    %sum = binary add i64 %acc, %ext
    %next = binary add i64 %i, 1
    jump ^loop
  block ^done:
    %out = phi i64 [^entry: 0, ^loop: %acc]
    return i64 %out
  block ^trap:
    call void @abort()
    unreachable
}

function @u8_range_select(%c : u8) -> u8 [no_inline=yes] {
  block ^entry:
    %ge = cmp uge u8 %c, 34
    %le = cmp ule u8 %c, 39
    %le8 = convert trunc u8 i64 %le
    %res = select u8 %ge, %le8, 0
    return u8 %res
}

function @u8_range_select_trunc(%c : u8) -> u8 [no_inline=yes] {
  block ^entry:
    %ge = cmp uge u8 %c, 48
    %ge8 = convert trunc u8 i64 %ge
    %le = cmp ule u8 %c, 57
    %le8 = convert trunc u8 i64 %le
    %res = select u8 %ge8, %le8, 0
    return u8 %res
}

function @u8_range_and(%c : u8) -> u8 [no_inline=yes] {
  block ^entry:
    %ge = cmp uge u8 %c, 65
    %ge8 = convert trunc u8 i64 %ge
    %le = cmp ule u8 %c, 90
    %le8 = convert trunc u8 i64 %le
    %res = binary and u8 %ge8, %le8
    return u8 %res
}

function @u8_nonbool_select_kept(%c : u8) -> u8 [no_inline=yes] {
  block ^entry:
    %ge = cmp uge u8 %c, 10
    %ge8 = convert trunc u8 i64 %ge
    %res = select u8 %ge8, 5, 0
    return u8 %res
}

function @noalias_loop_store_sink(%acc : ptr [alias=noalias], %slice : i128) -> void [no_inline=yes] {
  block ^entry:
    %lo = convert trunc i64 i128 %slice
    %hi_sh = binary ushr i128 %slice, 64
    %len = convert trunc i64 i128 %hi_sh
    %ptr = copy ptr %lo
    %more0 = cmp ult i64 0, %len
    branch %more0, ^loop, ^exit
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %elem = index i64 %ptr, %i
    %val = load i64 %elem
    %cur = load i64 %acc
    %sh = binary shl i64 %cur, 1
    %mix = binary xor i64 %sh, %val
    %sum = binary add i64 %cur, %mix
    store i64 %sum, %acc
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, %len
    branch %more, ^loop, ^exit
  block ^exit:
    return void
}

function @main() -> i32 {
  slot $buf : obj<128x8>
  slot $arr : obj<16x4>
  slot $nums : obj<32x8>
  slot $acc : i64
  block ^entry:
    %bp = addr $buf
    %r1 = call i64 @relative_ptr_ne(%bp, 1)
    %b1 = cmp ne i64 %r1, 1
    branch %b1, ^fail, ^t2
  block ^t2:
    %r2a = call i64 @known_bits_phi_and(0, 255)
    %r2b = call i64 @known_bits_phi_and(1, 3)
    %s2 = binary or i64 %r2a, %r2b
    %b2 = cmp ne i64 %s2, 0
    branch %b2, ^fail, ^t3
  block ^t3:
    %r3 = call i64 @known_bits_unsigned_bound(1234567)
    %b3 = cmp ne i64 %r3, 1
    branch %b3, ^fail, ^t4
  block ^t4:
    %r4a = call i64 @bitmask_nonzero_bound(19, 8)
    %r4b = call i64 @bitmask_nonzero_bound(19, 0)
    %b4a = cmp ne i64 %r4a, 3
    branch %b4a, ^fail, ^t4b
  block ^t4b:
    %b4b = cmp ne i64 %r4b, 0
    branch %b4b, ^fail, ^t5
  block ^t5:
    %ap = addr $arr
    %a0 = index u32 %ap, 0
    %a1 = index u32 %ap, 1
    %a2 = index u32 %ap, 2
    %a3 = index u32 %ap, 3
    store u32 10, %a0
    store u32 20, %a1
    store u32 30, %a2
    store u32 40, %a3
    %r5 = call i64 @reverse_slice_bound(%ap, 4)
    %b5 = cmp ne i64 %r5, 100
    branch %b5, ^fail, ^t6
  block ^t6:
    %r6a = call u8 @u8_range_select(33)
    %r6b = call u8 @u8_range_select(34)
    %r6c = call u8 @u8_range_select(39)
    %r6d = call u8 @u8_range_select(40)
    %t6a = cmp ne u8 %r6a, 0
    branch %t6a, ^fail, ^t6b
  block ^t6b:
    %t6b_c = cmp ne u8 %r6b, 1
    branch %t6b_c, ^fail, ^t6c
  block ^t6c:
    %t6c_c = cmp ne u8 %r6c, 1
    branch %t6c_c, ^fail, ^t6d
  block ^t6d:
    %t6d_c = cmp ne u8 %r6d, 0
    branch %t6d_c, ^fail, ^t6e
  block ^t6e:
    %r6e = call u8 @u8_range_select_trunc(47)
    %r6f = call u8 @u8_range_select_trunc(48)
    %r6g = call u8 @u8_range_select_trunc(57)
    %r6h = call u8 @u8_range_select_trunc(58)
    %t6e_c = cmp ne u8 %r6e, 0
    branch %t6e_c, ^fail, ^t6f
  block ^t6f:
    %t6f_c = cmp ne u8 %r6f, 1
    branch %t6f_c, ^fail, ^t6g
  block ^t6g:
    %t6g_c = cmp ne u8 %r6g, 1
    branch %t6g_c, ^fail, ^t6h
  block ^t6h:
    %t6h_c = cmp ne u8 %r6h, 0
    branch %t6h_c, ^fail, ^t7
  block ^t7:
    %r7a = call u8 @u8_range_and(64)
    %r7b = call u8 @u8_range_and(65)
    %r7c = call u8 @u8_range_and(90)
    %r7d = call u8 @u8_range_and(91)
    %t7a = cmp ne u8 %r7a, 0
    branch %t7a, ^fail, ^t7b
  block ^t7b:
    %t7b_c = cmp ne u8 %r7b, 1
    branch %t7b_c, ^fail, ^t7c
  block ^t7c:
    %t7c_c = cmp ne u8 %r7c, 1
    branch %t7c_c, ^fail, ^t7d
  block ^t7d:
    %t7d_c = cmp ne u8 %r7d, 0
    branch %t7d_c, ^fail, ^t8
  block ^t8:
    %r8a = call u8 @u8_nonbool_select_kept(9)
    %r8b = call u8 @u8_nonbool_select_kept(10)
    %t8a = cmp ne u8 %r8a, 0
    branch %t8a, ^fail, ^t8b
  block ^t8b:
    %t8b_c = cmp ne u8 %r8b, 5
    branch %t8b_c, ^fail, ^t9
  block ^t9:
    %np = addr $nums
    %n0 = index i64 %np, 0
    %n1 = index i64 %np, 1
    %n2 = index i64 %np, 2
    %n3 = index i64 %np, 3
    store i64 3, %n0
    store i64 7, %n1
    store i64 11, %n2
    store i64 19, %n3
    store i64 5, $acc
    %np_i = copy i64 %np
    %lo128 = convert zext i128 i64 %np_i
    %len128 = convert zext i128 i64 4
    %hi128 = binary shl i128 %len128, 64
    %slice = binary or i128 %lo128, %hi128
    %accp = addr $acc
    call void @noalias_loop_store_sink(%accp, %slice)
    %got = load i64 $acc
    %b9 = cmp ne i64 %got, 409
    branch %b9, ^fail, ^ok
  block ^ok:
    return i32 0
  block ^fail:
    return i32 1
}
