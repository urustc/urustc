# Batch 106: a result made of a tag word and two payload words, the tag read
# as the pointer it holds each time it is tested, is merged with a cached
# result, tested, perhaps recomputed, merged again and tested again.  The
# phis of each join are what the phis of the next join take from it.  The
# lookup's own test of the tag decides both later tests, so a tag it found
# goes straight to the stores of the result.  `@find` walks a chain to its
# root and then tests whether it moved: rotation copies the walk's first
# test in front of the loop, and the exit of that copy has not moved.

declare function @abort() -> void [return=noreturn, linkage=c]

function @fill(%r : ptr, %m : ptr) -> void [no_inline=yes] {
  block ^entry:
    %key = load i64 %m
    store i64 %key, %r
    %f1 = index u8 %r, 8
    %mv = index u8 %m, 16
    %a = load i64 %mv
    store i64 %a, %f1
    %f2 = index u8 %r, 16
    %mw = index u8 %m, 24
    %b = load i64 %mw
    store i64 %b, %f2
    return void
}

function @lookup(%out : ptr, %m : ptr, %sel : u32) -> void [no_inline=yes] {
  slot $r : obj<24x8>
  block ^entry:
    %rp = addr $r
    %c = cmp ne u32 %sel, 0
    branch %c, ^cached, ^probe
  block ^probe:
    call void @fill(%rp, %m)
    %tag = load i64 %rp
    %f1 = index u8 %rp, 8
    %a = load i64 %f1
    %f2 = index u8 %rp, 16
    %b = load i64 %f2
    %tp = copy ptr %tag
    %none = cmp eq ptr %tp, 0
    branch %none, ^miss, ^first
  block ^miss:
    jump ^merge
  block ^cached:
    %ca = load i64 %m
    %mf = index u8 %m, 8
    %cb = load i64 %mf
    jump ^merge
  block ^merge:
    %ma = phi i64 [^cached: %ca, ^miss: %a]
    %mb = phi i64 [^cached: %cb, ^miss: %b]
    jump ^first
  block ^first:
    %x = phi i64 [^merge: %ma, ^probe: %a]
    %y = phi i64 [^merge: %mb, ^probe: %b]
    %t = phi i64 [^merge: 0, ^probe: %tag]
    %tq = copy ptr %t
    %empty = cmp eq ptr %tq, 0
    branch %empty, ^work, ^second
  block ^work:
    %w = binary add i64 %x, %y
    %small = cmp ult i64 %w, 100
    branch %small, ^second, ^fail
  block ^fail:
    store i64 7, %out
    return void
  block ^second:
    %x2 = phi i64 [^work: %w, ^first: %x]
    %y2 = phi i64 [^work: 0, ^first: %y]
    %t2 = phi i64 [^work: 0, ^first: %t]
    %tr = copy ptr %t2
    %empty2 = cmp eq ptr %tr, 0
    branch %empty2, ^slow, ^found
  block ^found:
    store i64 %t2, %out
    %o1 = index u8 %out, 8
    store i64 %x2, %o1
    %o2 = index u8 %out, 16
    store i64 %y2, %o2
    return void
  block ^slow:
    %s2 = binary mul i64 %x2, 3
    store i64 0, %out
    %o3 = index u8 %out, 8
    store i64 %s2, %o3
    return void
}

function @sink(%p : ptr, %v : u32) -> void [no_inline=yes] {
  block ^entry:
    %q = index u8 %p, 24
    store u32 %v, %q
    return void
}

function @find(%s : ptr, %x : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %tab = load ptr %s
    %lp = index u8 %s, 16
    %len = load i64 %lp
    jump ^head
  block ^head:
    %cur = phi u32 [^entry: %x, ^step: %par]
    %hi = binary and u32 %cur, 2147483648
    branch %hi, ^done, ^check
  block ^check:
    %cw = convert zext i64 u32 %cur
    %oob = cmp uge i64 %cw, %len
    branch %oob, ^trap, ^probe
  block ^probe:
    %e = index obj<8x4> %tab, %cw
    %tag = load u8 %e
    %linked = cmp eq u8 %tag, 1
    branch %linked, ^step, ^done
  block ^step:
    %pp = index u8 %e, 4
    %par = load u32 %pp
    jump ^head
  block ^trap:
    call void @abort()
    unreachable
  block ^done:
    %same = cmp eq u32 %x, %cur
    branch %same, ^ret, ^compress
  block ^ret:
    return u32 %cur
  block ^compress:
    call void @sink(%s, %cur)
    return u32 %cur
}

function @main() -> i32 {
  slot $m : obj<32x8>
  slot $out : obj<24x8>
  slot $tab : obj<32x4>
  slot $s : obj<32x8>
  block ^entry:
    %mp = addr $m
    %op = addr $out
    %m8 = index u8 %mp, 8
    %m16 = index u8 %mp, 16
    %m24 = index u8 %mp, 24
    %o8 = index u8 %op, 8
    %o16 = index u8 %op, 16
    store i64 5, %mp
    store i64 30, %m8
    store i64 11, %m16
    store i64 22, %m24
    zeroinit 24x8 %op
    call void @lookup(%op, %mp, 0)
    %r0 = load i64 %op
    %r1 = load i64 %o8
    %r2 = load i64 %o16
    %k0 = cmp ne i64 %r0, 5
    branch %k0, ^bad1, ^a1
  block ^a1:
    %k1 = cmp ne i64 %r1, 11
    branch %k1, ^bad1, ^a2
  block ^a2:
    %k2 = cmp ne i64 %r2, 22
    branch %k2, ^bad1, ^b0
  block ^bad1:
    return i32 1
  block ^b0:
    zeroinit 24x8 %op
    call void @lookup(%op, %mp, 1)
    %s0 = load i64 %op
    %s1 = load i64 %o8
    %k3 = cmp ne i64 %s0, 0
    branch %k3, ^bad2, ^b1
  block ^b1:
    %k4 = cmp ne i64 %s1, 105
    branch %k4, ^bad2, ^c0
  block ^bad2:
    return i32 2
  block ^c0:
    store i64 0, %mp
    store i64 9, %op
    call void @lookup(%op, %mp, 0)
    %u0 = load i64 %op
    %u1 = load i64 %o8
    %k5 = cmp ne i64 %u0, 0
    branch %k5, ^bad3, ^c1
  block ^c1:
    %k6 = cmp ne i64 %u1, 99
    branch %k6, ^bad3, ^d0
  block ^bad3:
    return i32 3
  block ^d0:
    store i64 90, %m16
    call void @lookup(%op, %mp, 0)
    %v0 = load i64 %op
    %k7 = cmp ne i64 %v0, 7
    branch %k7, ^bad4, ^e0
  block ^bad4:
    return i32 4
  block ^e0:
    %tp = addr $tab
    %sp = addr $s
    zeroinit 32x4 %tp
    zeroinit 32x8 %sp
    store u8 1, %tp
    %t0p = index u8 %tp, 4
    store u32 1, %t0p
    %t1 = index u8 %tp, 8
    store u8 1, %t1
    %t1p = index u8 %tp, 12
    store u32 2, %t1p
    %t3 = index u8 %tp, 24
    store u8 1, %t3
    %t3p = index u8 %tp, 28
    store u32 2147483655, %t3p
    store ptr %tp, %sp
    %sl = index u8 %sp, 16
    store i64 4, %sl
    %cell = index u8 %sp, 24
    %f0 = call u32 @find(%sp, 2)
    %w0 = load u32 %cell
    %k8 = cmp ne u32 %f0, 2
    %k9 = cmp ne u32 %w0, 0
    %k89 = binary or i1 %k8, %k9
    branch %k89, ^bad5, ^e1
  block ^bad5:
    return i32 5
  block ^e1:
    %f1 = call u32 @find(%sp, 0)
    %w1 = load u32 %cell
    %k10 = cmp ne u32 %f1, 2
    %k11 = cmp ne u32 %w1, 2
    %k1011 = binary or i1 %k10, %k11
    branch %k1011, ^bad6, ^e2
  block ^bad6:
    return i32 6
  block ^e2:
    store u32 0, %cell
    %f2 = call u32 @find(%sp, 2147483651)
    %w2 = load u32 %cell
    %k12 = cmp ne u32 %f2, 2147483651
    %k13 = cmp ne u32 %w2, 0
    %k1213 = binary or i1 %k12, %k13
    branch %k1213, ^bad7, ^e3
  block ^bad7:
    return i32 7
  block ^e3:
    %f3 = call u32 @find(%sp, 3)
    %w3 = load u32 %cell
    %k14 = cmp ne u32 %f3, 2147483655
    %k15 = cmp ne u32 %w3, 2147483655
    %k1415 = binary or i1 %k14, %k15
    branch %k1415, ^bad8, ^ok
  block ^bad8:
    return i32 8
  block ^ok:
    return i32 0
}
