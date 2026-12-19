# Batch 97: nonzero propagation through trunc/zext for ctz(v | 0x10000),
# pmovmskb trunc+zext narrowing across integer widths, and group-unrolling
# of nested inner loops.  (Batch 97 left out the inner loops whose bounds
# the outer loop loads; Batch 110 unrolls them again: the exception was
# worth nothing measurable to the compiler it was made for and cost sparse
# products 13 to 17 percent.)

function @pmovmskb_ctz_nonzero(%v : v128) -> i32 {
  block ^entry:
    %m32 = vector pmovmskb %v
    %m16 = convert trunc u16 i32 %m32
    %nz = cmp ne u16 %m16, 0
    branch %nz, ^hit, ^miss
  block ^hit:
    %ext = convert zext i32 u16 %m16
    %seeded = binary or i32 %ext, 65536
    %tz = unary ctz i32 %seeded
    return i32 %tz
  block ^miss:
    return i32 16
}

function @phi_u16_ctz_nonzero(%m16 : u16) -> i32 {
  block ^entry:
    %nz = cmp ne u16 %m16, 0
    branch %nz, ^hit, ^miss
  block ^hit:
    %ext = convert zext i32 u16 %m16
    %seeded = binary or i32 %ext, 65536
    %tz = unary ctz i32 %seeded
    return i32 %tz
  block ^miss:
    return i32 16
}

function @pmovmskb_zext_i64(%v : v128) -> i64 {
  block ^entry:
    %m32 = vector pmovmskb %v
    %m16 = convert trunc u16 i32 %m32
    %ext64 = convert zext i64 u16 %m16
    return i64 %ext64
}

function @nested_csr_inner_loop(%offsets : ptr, %edges : ptr, %counts : ptr, %n : i64) -> i64 {
  block ^entry:
    %has_outer = cmp ult i64 0, %n
    branch %has_outer, ^outer, ^done
  block ^outer:
    %b = phi i64 [^entry: 0, ^outer_latch: %b_next]
    %p_start = index u32 %offsets, %b
    %start32 = load u32 %p_start
    %b_next = binary add nowrap i64 %b, 1
    %p_end = index u32 %offsets, %b_next
    %end32 = load u32 %p_end
    %start = convert zext i64 u32 %start32
    %end = convert zext i64 u32 %end32
    %has_inner = cmp ult i64 %start, %end
    branch %has_inner, ^inner, ^outer_latch
  block ^inner:
    %k = phi i64 [^outer: %start, ^inner: %k_next]
    %pe = index u32 %edges, %k
    %dst32 = load u32 %pe
    %dst = convert zext i64 u32 %dst32
    %pc = index u32 %counts, %dst
    %old = load u32 %pc
    %inc = binary add u32 %old, 1
    store u32 %inc, %pc
    %k_next = binary add nowrap i64 %k, 1
    %more = cmp ult i64 %k_next, %end
    branch %more, ^inner, ^outer_latch
  block ^outer_latch:
    %more_outer = cmp ult i64 %b_next, %n
    branch %more_outer, ^outer, ^done
  block ^done:
    return i64 0
}

function @nested_dense_inner_loop(%rows : ptr, %counts : ptr, %n : i64, %m : i64) -> i64 {
  block ^entry:
    %has_outer = cmp ult i64 0, %n
    branch %has_outer, ^outer, ^done
  block ^outer:
    %i = phi i64 [^entry: 0, ^outer_latch: %i_next]
    %pr = index ptr %rows, %i
    %row = load ptr %pr
    %has_inner = cmp ult i64 0, %m
    branch %has_inner, ^inner, ^outer_latch
  block ^inner:
    %j = phi i64 [^outer: 0, ^inner: %j_next]
    %pe = index u32 %row, %j
    %dst32 = load u32 %pe
    %dst = convert zext i64 u32 %dst32
    %pc = index u32 %counts, %dst
    %old = load u32 %pc
    %inc = binary add u32 %old, 1
    store u32 %inc, %pc
    %j_next = binary add nowrap i64 %j, 1
    %more = cmp ult i64 %j_next, %m
    branch %more, ^inner, ^outer_latch
  block ^outer_latch:
    %i_next = binary add nowrap i64 %i, 1
    %more_outer = cmp ult i64 %i_next, %n
    branch %more_outer, ^outer, ^done
  block ^done:
    return i64 0
}

function @main() -> i32 {
  slot $buf : obj<16x16>
  slot $offsets : obj<16x4>
  slot $edges : obj<16x4>
  slot $counts : obj<16x4>
  slot $rows : obj<16x8>
  block ^entry:
    %bp = addr $buf
    zeroinit 16x16 %bp
    %b3 = index u8 %bp, 3
    store u8 128, %b3
    %v = load v128 %bp
    %z = vector pzero
    %c_hit = call i32 @pmovmskb_ctz_nonzero(%v)
    %c_miss = call i32 @pmovmskb_ctz_nonzero(%z)
    %p_hit = call i32 @phi_u16_ctz_nonzero(40)
    %p_miss = call i32 @phi_u16_ctz_nonzero(0)
    %ext = call i64 @pmovmskb_zext_i64(%v)

    %op = addr $offsets
    store u32 0, %op
    %o1 = index u32 %op, 1
    store u32 1, %o1
    %o2 = index u32 %op, 2
    store u32 3, %o2
    %o3 = index u32 %op, 3
    store u32 3, %o3

    %ep = addr $edges
    store u32 1, %ep
    %e1 = index u32 %ep, 1
    store u32 0, %e1
    %e2 = index u32 %ep, 2
    store u32 1, %e2

    %cp = addr $counts
    zeroinit 16x4 %cp
    %ig0 = call i64 @nested_csr_inner_loop(%op, %ep, %cp, 3)

    %rp = addr $rows
    store ptr %ep, %rp
    %r1 = index ptr %rp, 1
    store ptr %ep, %r1
    %ig1 = call i64 @nested_dense_inner_loop(%rp, %cp, 2, 2)

    %cnt0 = load u32 %cp
    %cp1 = index u32 %cp, 1
    %cnt1 = load u32 %cp1

    %c0 = convert zext i64 i32 %c_hit
    %c1 = convert zext i64 i32 %c_miss
    %c2 = convert zext i64 i32 %p_hit
    %c3 = convert zext i64 i32 %p_miss
    %c4 = convert zext i64 u32 %cnt0
    %c5 = convert zext i64 u32 %cnt1
    %s0 = binary add i64 %c0, %c1
    %s1 = binary add i64 %s0, %c2
    %s2 = binary add i64 %s1, %c3
    %s3 = binary add i64 %s2, %ext
    %s4 = binary add i64 %s3, %c4
    %s5 = binary add i64 %s4, %c5
    %ok = cmp eq i64 %s5, 53
    branch %ok, ^pass, ^fail
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
