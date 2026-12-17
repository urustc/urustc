function @unordered_range(%x : u8) -> i32 [no_inline=yes] {
  block ^entry:
    %c0 = cmp eq u8 %x, 4
    branch %c0, ^hit, ^b1
  block ^b1:
    %c1 = cmp eq u8 %x, 3
    branch %c1, ^hit, ^b2
  block ^b2:
    %c2 = cmp eq u8 %x, 6
    branch %c2, ^hit, ^b3
  block ^b3:
    %c3 = cmp eq u8 %x, 5
    branch %c3, ^hit, ^miss
  block ^hit:
    return i32 1
  block ^miss:
    return i32 0
}

function @sparse_mask(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %end = index u8 %p, %n
    jump ^loop
  block ^loop:
    %cur = phi ptr [^entry: %p, ^step: %next]
    %done = cmp eq ptr %cur, %end
    branch %done, ^miss, ^c0
  block ^c0:
    %v = load u8 %cur
    %t0 = cmp eq u8 %v, 70
    branch %t0, ^hit, ^c1
  block ^c1:
    %t1 = cmp eq u8 %v, 87
    branch %t1, ^hit, ^step
  block ^step:
    %t2 = cmp eq u8 %v, 56
    %next = index u8 %cur, 1
    branch %t2, ^hit, ^loop
  block ^hit:
    return i64 1
  block ^miss:
    return i64 0
}

function @distinct_phis(%x : u8) -> i32 [no_inline=yes] {
  block ^entry:
    %c0 = cmp eq u8 %x, 1
    branch %c0, ^join, ^b1
  block ^b1:
    %c1 = cmp eq u8 %x, 2
    branch %c1, ^join, ^b2
  block ^b2:
    %c2 = cmp eq u8 %x, 3
    branch %c2, ^join, ^miss
  block ^miss:
    jump ^join
  block ^join:
    %r = phi i32 [^entry: 10, ^b1: 20, ^b2: 30, ^miss: 40]
    return i32 %r
}

function @main() -> i32 [role=entry] {
  slot $arr : obj<8x8>
  block ^entry:
    %p = addr $arr
    store i64 0, %p
    %a0 = call i32 @unordered_range(2)
    %a1 = call i32 @unordered_range(3)
    %a2 = call i32 @unordered_range(6)
    %a3 = call i32 @unordered_range(7)
    %p2 = index i8 %p, 2
    store u8 56, %p2
    %s0 = call i64 @sparse_mask(%p, 8)
    store u8 87, %p2
    %s1 = call i64 @sparse_mask(%p, 8)
    store u8 70, %p2
    %s2 = call i64 @sparse_mask(%p, 8)
    store u8 71, %p2
    %s3 = call i64 @sparse_mask(%p, 8)
    %d0 = call i32 @distinct_phis(1)
    %d1 = call i32 @distinct_phis(2)
    %d2 = call i32 @distinct_phis(3)
    %d3 = call i32 @distinct_phis(4)
    %e0 = cmp ne i32 %a0, 0
    %e1 = cmp ne i32 %a1, 1
    %e2 = cmp ne i32 %a2, 1
    %e3 = cmp ne i32 %a3, 0
    %e4 = cmp ne i64 %s0, 1
    %e5 = cmp ne i64 %s1, 1
    %e6 = cmp ne i64 %s2, 1
    %e7 = cmp ne i64 %s3, 0
    %e8 = cmp ne i32 %d0, 10
    %e9 = cmp ne i32 %d1, 20
    %e10 = cmp ne i32 %d2, 30
    %e11 = cmp ne i32 %d3, 40
    %x0 = binary or i1 %e0, %e1
    %x1 = binary or i1 %e2, %e3
    %x2 = binary or i1 %e4, %e5
    %x3 = binary or i1 %e6, %e7
    %x4 = binary or i1 %e8, %e9
    %x5 = binary or i1 %e10, %e11
    %y0 = binary or i1 %x0, %x1
    %y1 = binary or i1 %x2, %x3
    %y2 = binary or i1 %x4, %x5
    %z0 = binary or i1 %y0, %y1
    %bad = binary or i1 %z0, %y2
    %code = select i32 %bad, 1, 0
    return i32 %code
}
