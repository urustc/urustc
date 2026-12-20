global @drop_sum : i64 [binding=internal] = 0

function @drop_item(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %v = load i64 %p
    %cur = load i64 @drop_sum
    %next = binary add i64 %cur, %v
    store i64 %next, @drop_sum
    return void
}

function @drop_ladder(%c0 : i32, %c1 : i32, %c2 : i32, %a : i64, %b : i64, %c : i64) -> i32 [no_inline=yes] {
  slot $s0 : obj<16x8>
  slot $s1 : obj<16x8>
  slot $s2 : obj<16x8>
  block ^entry:
    %p0 = addr $s0
    store i64 %a, %p0
    %k0 = cmp eq i32 %c0, 0
    branch %k0, ^err0, ^step1
  block ^err0:
    %e0_0 = addr $s0
    call void @drop_item(%e0_0)
    return i32 1
  block ^step1:
    %p1 = addr $s1
    store i64 %b, %p1
    %k1 = cmp eq i32 %c1, 0
    branch %k1, ^err1, ^step2
  block ^err1:
    %e1_1 = addr $s1
    call void @drop_item(%e1_1)
    %e1_0 = addr $s0
    call void @drop_item(%e1_0)
    return i32 1
  block ^step2:
    %p2 = addr $s2
    store i64 %c, %p2
    %k2 = cmp eq i32 %c2, 0
    branch %k2, ^err2, ^ok
  block ^err2:
    %e2_2 = addr $s2
    call void @drop_item(%e2_2)
    %e2_1 = addr $s1
    call void @drop_item(%e2_1)
    %e2_0 = addr $s0
    call void @drop_item(%e2_0)
    return i32 1
  block ^ok:
    %ok_2 = addr $s2
    call void @drop_item(%ok_2)
    %ok_1 = addr $s1
    call void @drop_item(%ok_1)
    %ok_0 = addr $s0
    call void @drop_item(%ok_0)
    return i32 0
}

function @pred_eq(%ctx : ptr, %idx : i64) -> i1 [binding=internal] {
  block ^entry:
    %target = load i64 %ctx
    %eq = cmp eq i64 %idx, %target
    %bit = convert trunc i1 i64 %eq
    return i1 %bit
}

global @pred_vtable : obj<16x8> [binding=internal, storage=readonly] = {
    i64 16
    ptr addr @pred_eq
}

# Size-padded hinted loop helper calling a vtable method through a parameter
# (mirrors hashbrown::RawTableInner::find_or_find_insert_slot_inner).
function @find_with_vtable(%n : i64, %seed : i64, %ctx : ptr, %vtable : ptr) -> i64 [binding=internal, inline_hint=yes] {
  block ^entry:
    %acc0 = binary xor i64 %seed, 19
    %acc1 = binary add i64 %acc0, 3
    %acc2 = binary xor i64 %acc1, 7
    %acc3 = binary add i64 %acc2, 11
    %acc4 = binary xor i64 %acc3, 13
    %acc5 = binary add i64 %acc4, 17
    %acc6 = binary xor i64 %acc5, 23
    %acc7 = binary add i64 %acc6, 29
    %acc8 = binary xor i64 %acc7, 31
    %acc9 = binary add i64 %acc8, 37
    %acc10 = binary xor i64 %acc9, 41
    %acc11 = binary add i64 %acc10, 43
    %acc12 = binary xor i64 %acc11, 47
    %acc13 = binary add i64 %acc12, 53
    %acc14 = binary xor i64 %acc13, 59
    %acc15 = binary add i64 %acc14, 61
    %acc16 = binary xor i64 %acc15, 67
    %acc17 = binary add i64 %acc16, 71
    %acc18 = binary xor i64 %acc17, 73
    %acc19 = binary add i64 %acc18, 79
    %acc20 = binary xor i64 %acc19, 83
    %acc21 = binary add i64 %acc20, 89
    %acc22 = binary xor i64 %acc21, 97
    %acc23 = binary add i64 %acc22, 101
    %acc24 = binary xor i64 %acc23, 103
    %acc25 = binary add i64 %acc24, 107
    %acc26 = binary xor i64 %acc25, 109
    %acc27 = binary add i64 %acc26, 113
    %acc28 = binary xor i64 %acc27, 127
    %acc29 = binary add i64 %acc28, 131
    %acc30 = binary xor i64 %acc29, 137
    %acc31 = binary add i64 %acc30, 139
    %acc32 = binary xor i64 %acc31, 149
    %acc33 = binary add i64 %acc32, 151
    %acc34 = binary xor i64 %acc33, 157
    %acc35 = binary add i64 %acc34, 163
    %acc36 = binary xor i64 %acc35, 167
    %acc37 = binary add i64 %acc36, 173
    %acc38 = binary xor i64 %acc37, 179
    %acc39 = binary add i64 %acc38, 181
    %acc40 = binary xor i64 %acc39, 191
    %acc41 = binary add i64 %acc40, 193
    %acc42 = binary xor i64 %acc41, 197
    %acc43 = binary add i64 %acc42, 199
    %acc44 = binary xor i64 %acc43, 211
    %acc45 = binary add i64 %acc44, 223
    %acc46 = binary xor i64 %acc45, 227
    %acc47 = binary add i64 %acc46, 229
    %acc48 = binary xor i64 %acc47, 233
    %acc49 = binary add i64 %acc48, 239
    %acc50 = binary xor i64 %acc49, 241
    %acc51 = binary add i64 %acc50, 251
    %acc52 = binary xor i64 %acc51, 257
    %acc53 = binary add i64 %acc52, 263
    %acc54 = binary xor i64 %acc53, 269
    %acc55 = binary add i64 %acc54, 271
    %acc56 = binary xor i64 %acc55, 277
    %acc57 = binary add i64 %acc56, 281
    %acc58 = binary xor i64 %acc57, 283
    %acc59 = binary add i64 %acc58, 293
    %acc60 = binary xor i64 %acc59, 307
    %acc61 = binary add i64 %acc60, 311
    %acc62 = binary xor i64 %acc61, 313
    %acc63 = binary add i64 %acc62, 317
    %acc64 = binary xor i64 %acc63, 331
    %acc65 = binary add i64 %acc64, 337
    %acc66 = binary xor i64 %acc65, 347
    %acc67 = binary add i64 %acc66, 349
    %acc68 = binary xor i64 %acc67, 353
    %acc69 = binary add i64 %acc68, 359
    %acc70 = binary xor i64 %acc69, 367
    %acc71 = binary add i64 %acc70, 373
    %acc72 = binary xor i64 %acc71, 379
    %acc73 = binary add i64 %acc72, 383
    %acc74 = binary xor i64 %acc73, 389
    %acc75 = binary add i64 %acc74, 397
    %acc76 = binary xor i64 %acc75, 401
    %acc77 = binary add i64 %acc76, 409
    %acc78 = binary xor i64 %acc77, 419
    %acc79 = binary add i64 %acc78, 421
    %acc80 = binary xor i64 %acc79, 431
    %acc81 = binary add i64 %acc80, 433
    %acc82 = binary xor i64 %acc81, 439
    %acc83 = binary add i64 %acc82, 443
    %acc84 = binary xor i64 %acc83, 449
    %acc85 = binary add i64 %acc84, 457
    %acc86 = binary xor i64 %acc85, 461
    %acc87 = binary add i64 %acc86, 463
    %acc88 = binary xor i64 %acc87, 467
    %acc89 = binary add i64 %acc88, 479
    %acc90 = binary xor i64 %acc89, 487
    %bias = binary and i64 %acc90, 1
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^step: %next]
    %done = cmp uge i64 %i, %n
    branch %done, ^miss, ^body
  block ^body:
    %slot = index u8 %vtable, 8
    %fp = load ptr %slot
    %hit = call i1 %fp(%ctx, %i) as (%c : ptr, %k : i64) -> i1
    branch %hit, ^found, ^step
  block ^step:
    %next = binary add i64 %i, 1
    jump ^loop
  block ^found:
    %res = binary add i64 %i, %bias
    return i64 %res
  block ^miss:
    return i64 -1
}

function @caller_devirt(%n : i64, %seed : i64, %target : i64) -> i64 [no_inline=yes] {
  slot $ctx : i64
  block ^entry:
    %p = addr $ctx
    store i64 %target, %p
    %vt = addr @pred_vtable
    %r = call i64 @find_with_vtable(%n, %seed, %p, %vt)
    return i64 %r
}

function @caller_devirt_two(%n : i64, %seed : i64, %target : i64) -> i64 [no_inline=yes] {
  slot $ctx : i64
  block ^entry:
    %p = addr $ctx
    store i64 %target, %p
    %vt = addr @pred_vtable
    %r = call i64 @find_with_vtable(%n, %seed, %p, %vt)
    return i64 %r
}

function @low32_via_shifts(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %a = binary shl i64 %x, 32
    %b = binary ushr i64 %a, 32
    return i64 %b
}

function @two_run_tag(%op : u8, %out : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %d0 = binary sub u8 %op, 22
    %c0 = cmp ule u8 %d0, 1
    branch %c0, ^yes, ^second
  block ^second:
    %d1 = binary sub u8 %op, 34
    %c1 = cmp ule u8 %d1, 7
    branch %c1, ^yes, ^no
  block ^yes:
    store i32 11, %out
    return i32 1
  block ^no:
    store i32 22, %out
    return i32 0
}

function @main() -> i32 [role=entry] {
  block ^entry:
    store i64 0, @drop_sum
    %d0 = call i32 @drop_ladder(0, 1, 1, 10, 20, 30)
    %d1 = call i32 @drop_ladder(1, 0, 1, 10, 20, 30)
    %d2 = call i32 @drop_ladder(1, 1, 0, 10, 20, 30)
    %d3 = call i32 @drop_ladder(1, 1, 1, 10, 20, 30)
    %sum = load i64 @drop_sum
    %ok_drop = cmp eq i64 %sum, 160
    %ok_d0 = cmp eq i32 %d0, 1
    %ok_d3 = cmp eq i32 %d3, 0
    %ok_a = binary and i64 %ok_drop, %ok_d0
    %ok_b = binary and i64 %ok_a, %ok_d3
    branch %ok_b, ^t_devirt, ^fail
  block ^t_devirt:
    %r0 = call i64 @caller_devirt(10, 5, 6)
    %r1 = call i64 @caller_devirt_two(10, 5, 99)
    %ok_r0 = cmp uge i64 %r0, 6
    %ok_r0b = cmp ule i64 %r0, 7
    %ok_r1 = cmp eq i64 %r1, -1
    %ok_c = binary and i64 %ok_r0, %ok_r0b
    %ok_d = binary and i64 %ok_c, %ok_r1
    branch %ok_d, ^t_shift, ^fail
  block ^t_shift:
    %s0 = call i64 @low32_via_shifts(-1)
    %ok_s0 = cmp eq i64 %s0, 4294967295
    branch %ok_s0, ^t_tag, ^fail
  block ^t_tag:
    %p_tag = addr @drop_sum
    %g0 = call i32 @two_run_tag(22, %p_tag)
    %g1 = call i32 @two_run_tag(23, %p_tag)
    %g2 = call i32 @two_run_tag(24, %p_tag)
    %g3 = call i32 @two_run_tag(34, %p_tag)
    %g4 = call i32 @two_run_tag(41, %p_tag)
    %g5 = call i32 @two_run_tag(42, %p_tag)
    %t0 = binary add i32 %g0, %g1
    %t1 = binary add i32 %t0, %g3
    %t2 = binary add i32 %t1, %g4
    %f0 = binary or i32 %g2, %g5
    %ok_t = cmp eq i32 %t2, 4
    %ok_f = cmp eq i32 %f0, 0
    %ok_e = binary and i64 %ok_t, %ok_f
    branch %ok_e, ^pass, ^fail
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
