# Batch 100: rotate conditional-latch loops at -O3, sink single-latch steps
# even without extra IV uses (for dec+jne fusion), sink header IV steps into
# dominated loop-exit blocks, and follow Copy chains in intra-block sinking.

function @on_hit(%idx : i64, %p : ptr, %acc : ptr) -> void [no_inline=yes] {
  block ^entry:
    %cur = load i64 %acc
    %v = load i64 %p
    %s = binary add i64 %cur, %idx
    %s2 = binary add i64 %s, %v
    store i64 %s2, %acc
    return void
}

function @find_pair_cond_latch(%base : ptr, %len : i64, %target : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^header
  block ^header:
    %rem = phi i64 [^entry: %len, ^body: %rem_next]
    %p = phi ptr [^entry: %base, ^body: %p_next]
    %done = cmp eq i64 %rem, 0
    branch %done, ^not_found, ^body
  block ^body:
    %rem_next = binary sub i64 %rem, 1
    %p_nn = copy nonnull ptr %p
    %p_next = index u8 %p, 16
    %k = load i64 %p_nn
    %hit = cmp eq i64 %k, %target
    branch %hit, ^found, ^header
  block ^found:
    %vp = index u8 %p_nn, 8
    %v = load i64 %vp
    return i64 %v
  block ^not_found:
    return i64 -1
}

function @scan_exit_uses_next(%base : ptr, %end : ptr, %out_val : ptr) -> ptr [no_inline=yes] {
  block ^entry:
    jump ^header
  block ^header:
    %p = phi ptr [^entry: %base, ^body: %p_next]
    %done = cmp eq ptr %p, %end
    branch %done, ^miss, ^body
  block ^body:
    %p_next = index u8 %p, 24
    %tag = load u8 %p
    %hit = cmp eq u8 %tag, 255
    branch %hit, ^found, ^header
  block ^found:
    %vp = index u8 %p, 4
    %v = load u32 %vp
    store u32 %v, %out_val
    return ptr %p_next
  block ^miss:
    return ptr nullptr
}

function @multi_latch_cond_scan(%base : ptr, %end : ptr, %acc : ptr) -> void [no_inline=yes] {
  block ^entry:
    jump ^header
  block ^header:
    %i = phi i64 [^entry: 0, ^body: %i_next, ^hit: %i_next]
    %p = phi ptr [^entry: %base, ^body: %p_next, ^hit: %p_next]
    %done = cmp eq ptr %p, %end
    branch %done, ^exit, ^body
  block ^body:
    %i_next = binary add i64 %i, 1
    %p_next = index u8 %p, 8
    %tag = load u8 %p
    %is_hit = cmp eq u8 %tag, 3
    branch %is_hit, ^hit, ^header
  block ^hit:
    call void @on_hit(%i, %p, %acc)
    jump ^header
  block ^exit:
    return void
}

function @main() -> i32 {
  slot $pairs : obj<64x8>
  slot $recs : obj<72x8>
  slot $words : obj<32x8>
  slot $out : u32
  slot $acc : i64
  block ^entry:
    %pp = addr $pairs
    zeroinit 64x8 %pp
    store i64 10, %pp
    %p0v = index u8 %pp, 8
    store i64 100, %p0v
    %p1k = index u8 %pp, 16
    store i64 20, %p1k
    %p1v = index u8 %pp, 24
    store i64 200, %p1v
    %p2k = index u8 %pp, 32
    store i64 30, %p2k
    %p2v = index u8 %pp, 40
    store i64 300, %p2v
    %f0 = call i64 @find_pair_cond_latch(%pp, 4, 20)
    %f1 = call i64 @find_pair_cond_latch(%pp, 4, 99)

    %rp = addr $recs
    zeroinit 72x8 %rp
    %r1 = index u8 %rp, 24
    store u8 255, %r1
    %r1v = index u8 %r1, 4
    store u32 777, %r1v
    %rend = index u8 %rp, 72
    %op = addr $out
    store u32 0, %op
    %nextp = call ptr @scan_exit_uses_next(%rp, %rend, %op)
    %wantp = index u8 %rp, 48
    %gotv = load u32 %op

    %wp = addr $words
    zeroinit 32x8 %wp
    store i64 3, %wp
    %w2 = index u8 %wp, 16
    store i64 3, %w2
    %wend = index u8 %wp, 32
    %ap = addr $acc
    store i64 0, %ap
    call void @multi_latch_cond_scan(%wp, %wend, %ap)
    %got_acc = load i64 %ap

    %e0 = cmp ne i64 %f0, 200
    %e1 = cmp ne i64 %f1, -1
    %e2 = cmp ne ptr %nextp, %wantp
    %e3 = cmp ne u32 %gotv, 777
    %e4 = cmp ne i64 %got_acc, 8
    %o0 = binary or i1 %e0, %e1
    %o1 = binary or i1 %e2, %e3
    %o2 = binary or i1 %o0, %o1
    %err = binary or i1 %o2, %e4
    %rc = convert zext i32 i1 %err
    return i32 %rc
}
