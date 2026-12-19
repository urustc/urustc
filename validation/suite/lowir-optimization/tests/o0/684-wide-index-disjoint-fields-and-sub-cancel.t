# Batch 96: wide object index lowering after field-test widening, disjoint
# bitfield constant test merging, algebraic (a - b) - (a - c) cancellation,
# and object-index/split-latch induction-step sinking.

function @wide_elem_eq(%arr : ptr, %idx : i64, %want : i64) -> i64 {
  block ^entry:
    %elem = index obj<40x8> %arr, %idx
    %a = load u32 %elem
    %want_lo = convert trunc u32 i64 %want
    %c0 = cmp eq u32 %a, %want_lo
    branch %c0, ^second, ^no
  block ^second:
    %p4 = index u8 %elem, 4
    %b = load u32 %p4
    %hi64 = binary ushr i64 %want, 32
    %want_hi = convert trunc u32 i64 %hi64
    %c1 = cmp eq u32 %b, %want_hi
    branch %c1, ^yes, ^no
  block ^yes:
    return i64 1
  block ^no:
    return i64 0
}

function @disjoint_zero_short_circuit(%x : i64, %out : ptr) -> i64 {
  block ^entry:
    %lo = convert trunc i32 i64 %x
    %c0 = cmp ne i32 %lo, 0
    branch %c0, ^nonzero, ^hi_check
  block ^hi_check:
    %hi = binary ushr i64 %x, 32
    %c1 = cmp eq i64 %hi, 0
    branch %c1, ^zero, ^nonzero
  block ^zero:
    store i64 7, %out
    return i64 7
  block ^nonzero:
    store i64 9, %out
    return i64 9
}

function @disjoint_zero_branchless(%x : i64) -> i64 {
  block ^entry:
    %lo = convert trunc i32 i64 %x
    %hi = binary ushr i64 %x, 32
    %c0 = cmp eq i32 %lo, 0
    %c1 = cmp eq i64 %hi, 0
    %both = binary and i64 %c0, %c1
    return i64 %both
}

function @cancel_sub_pattern(%end : i64, %cur : i64, %next : i64) -> i64 {
  block ^entry:
    %rem_cur = binary sub i64 %end, %cur
    %rem_next = binary sub i64 %end, %next
    %delta = binary sub i64 %rem_cur, %rem_next
    %back = binary sub i64 %end, %rem_next
    %sum = binary add i64 %delta, %back
    return i64 %sum
}

function @sink_obj_step_and_split_latch(%arr : ptr, %n : i64, %out : ptr) -> i64 {
  block ^entry:
    %c0 = cmp ult i64 0, %n
    branch %c0, ^loop, ^done
  block ^loop:
    %p = phi ptr [^entry: %arr, ^back_fast: %p_next, ^back_slow: %p_next]
    %i = phi i64 [^entry: 0, ^back_fast: %i_next, ^back_slow: %i_next]
    %p_next = index obj<8x4> %p, 1
    %i_next = binary add nowrap i64 %i, 1
    %tag = load u8 %p
    %is_hit = cmp eq u8 %tag, 3
    branch %is_hit, ^slow, ^fast
  block ^fast:
    %more_f = cmp ult i64 %i_next, %n
    branch %more_f, ^back_fast, ^done
  block ^back_fast:
    jump ^loop
  block ^slow:
    %p4 = index u8 %p, 4
    %pv = load u32 %p4
    %pv64 = convert zext i64 u32 %pv
    %acc = binary add i64 %i, %pv64
    store i64 %acc, %out
    %more_s = cmp ult i64 %i_next, %n
    branch %more_s, ^back_slow, ^done
  block ^back_slow:
    jump ^loop
  block ^done:
    return i64 0
}

function @main() -> i32 {
  slot $elems : obj<120x8>
  slot $tags : obj<32x8>
  slot $last : i64
  block ^entry:
    %ep = addr $elems
    %e1 = index obj<40x8> %ep, 1
    store u32 111, %e1
    %e1_hi = index u8 %e1, 4
    store u32 222, %e1_hi
    %w1 = call i64 @wide_elem_eq(%ep, 1, 953482739823)
    %w0 = call i64 @wide_elem_eq(%ep, 1, 957777707119)
    %lp = addr $last
    %d0 = call i64 @disjoint_zero_short_circuit(0, %lp)
    %d1 = call i64 @disjoint_zero_short_circuit(4294967296, %lp)
    %d2 = call i64 @disjoint_zero_short_circuit(5, %lp)
    %b0 = call i64 @disjoint_zero_branchless(0)
    %b1 = call i64 @disjoint_zero_branchless(4294967296)
    %cs = call i64 @cancel_sub_pattern(100, 10, 17)
    %tp = addr $tags
    store i64 0, %tp
    store u8 1, %tp
    %t1 = index obj<8x4> %tp, 1
    store i64 0, %t1
    store u8 3, %t1
    %t2 = index obj<8x4> %tp, 2
    store i64 0, %t2
    store u8 3, %t2
    store i64 99, %lp
    %ig = call i64 @sink_obj_step_and_split_latch(%tp, 3, %lp)
    %lv = load i64 %lp
    %s0 = binary add i64 %w1, %w0
    %s1 = binary add i64 %s0, %d0
    %s2 = binary add i64 %s1, %d1
    %s3 = binary add i64 %s2, %d2
    %s4 = binary add i64 %s3, %b0
    %s5 = binary add i64 %s4, %b1
    %s6 = binary add i64 %s5, %cs
    %s7 = binary add i64 %s6, %lv
    %ok = cmp eq i64 %s7, 53
    branch %ok, ^pass, ^fail
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
