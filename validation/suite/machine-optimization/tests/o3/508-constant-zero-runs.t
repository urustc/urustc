function @indexed_zeros(%base : ptr, %idx : i64) -> void [no_inline=yes] {
  block ^entry:
    %p0 = index i64 %base, %idx
    %p1 = index i8 %p0, 16
    %p2 = index i8 %p0, 24
    %p3 = index i8 %p0, 32
    %p4 = index i8 %p0, 40
    %p5 = index i8 %p0, 48
    %p6 = index i8 %p0, 56
    store i64 0, %p1
    store i64 0, %p2
    store i64 0, %p3
    store i64 0, %p4
    store i64 0, %p5
    store i64 0, %p6
    return void
}

function @wide_zeros(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %p1 = index i8 %p, 8
    %p2 = index i8 %p, 16
    %p3 = index i8 %p, 24
    %p4 = index i8 %p, 32
    %p5 = index i8 %p, 40
    %p6 = index i8 %p, 48
    %p7 = index i8 %p, 56
    %p8 = index i8 %p, 64
    %p9 = index i8 %p, 72
    %p10 = index i8 %p, 80
    %p11 = index i8 %p, 88
    store i64 0, %p
    store i64 0, %p1
    store i64 0, %p2
    store i64 0, %p3
    store i64 0, %p4
    store i64 0, %p5
    store i64 0, %p6
    store i64 0, %p7
    store i64 0, %p8
    store i64 0, %p9
    store i64 0, %p10
    store i64 0, %p11
    return void
}

function @volatile_zeros(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %p1 = index i8 %p, 8
    %p2 = index i8 %p, 16
    %p3 = index i8 %p, 24
    store volatile i64 0, %p
    store volatile i64 0, %p1
    store volatile i64 0, %p2
    store volatile i64 0, %p3
    return void
}

function @main() -> i32 [role=entry] {
  slot $buf : obj<128x8>
  block ^entry:
    %p = addr $buf
    jump ^fill
  block ^fill:
    %i = phi i64 [^entry: 0, ^fill: %next]
    %q = index i64 %p, %i
    store i64 77, %q
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, 16
    branch %more, ^fill, ^run
  block ^run:
    call void @indexed_zeros(%p, 2)
    %g0 = index i8 %p, 24
    %v0 = load i64 %g0
    %g1 = index i8 %p, 32
    %v1 = load i64 %g1
    %g2 = index i8 %p, 72
    %v2 = load i64 %g2
    %g3 = index i8 %p, 80
    %v3 = load i64 %g3
    call void @wide_zeros(%p)
    %w0 = load i64 %p
    %w1 = index i8 %p, 88
    %v4 = load i64 %w1
    %w2 = index i8 %p, 96
    %v5 = load i64 %w2
    call void @volatile_zeros(%p)
    %v6 = load volatile i64 %p
    %e0 = cmp ne i64 %v0, 77
    %e1 = cmp ne i64 %v1, 0
    %e2 = cmp ne i64 %v2, 0
    %e3 = cmp ne i64 %v3, 77
    %e4 = cmp ne i64 %w0, 0
    %e5 = cmp ne i64 %v4, 0
    %e6 = cmp ne i64 %v5, 77
    %e7 = cmp ne i64 %v6, 0
    %a0 = binary or i1 %e0, %e1
    %a1 = binary or i1 %e2, %e3
    %a2 = binary or i1 %e4, %e5
    %a3 = binary or i1 %e6, %e7
    %b0 = binary or i1 %a0, %a1
    %b1 = binary or i1 %a2, %a3
    %bad = binary or i1 %b0, %b1
    %code = select i32 %bad, 1, 0
    return i32 %code
}
