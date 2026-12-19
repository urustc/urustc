# Small constant-length memmove calls (1..=32 bytes) lower at O3 to
# overlap-safe load-all-then-store-all moves, and non-escaping local-slot
# memmove lowers to copyobj.

declare function @memmove(%dst : ptr, %src : ptr, %n : i64) -> ptr [linkage=c]

function @shift_overlap_8(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %dst = index u8 %p, 3
    %r = call ptr @memmove(%dst, %p, 8)
    return void
}

function @shift_overlap_24(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %dst = index u8 %p, 5
    %r = call ptr @memmove(%dst, %p, 24)
    return void
}

function @shift_overlap_12_back(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %src = index u8 %p, 4
    %r = call ptr @memmove(%p, %src, 12)
    return void
}

function @move_slot_40(%dst : ptr, %v : i64) -> void [no_inline=yes] {
  slot $local : obj<40x8>
  block ^entry:
    %p = addr $local
    store i64 %v, %p
    %p8 = index u8 %p, 8
    store i64 77, %p8
    %r = call ptr @memmove(%dst, %p, 40)
    return void
}

function @main() -> i32 {
  slot $buf : obj<48x8>
  block ^entry:
    %base = addr $buf
    # Initialize buf[0..32] with byte values 1..32
    jump ^init
  block ^init:
    %i = phi i64 [^entry: 0, ^init: %ni]
    %bp = index u8 %base, %i
    %val = binary add i64 %i, 1
    %b = convert trunc u8 i64 %val
    store u8 %b, %bp
    %ni = binary add i64 %i, 1
    %more = cmp ult i64 %ni, 32
    branch %more, ^init, ^test1
  block ^test1:
    # Forward overlap 24 bytes: buf[5..29] = old buf[0..24] = 1..24
    call void @shift_overlap_24(%base)
    %p5 = index u8 %base, 5
    %v5 = load u8 %p5
    %p28 = index u8 %base, 28
    %v28 = load u8 %p28
    %ok1a = cmp eq u8 %v5, 1
    %ok1b = cmp eq u8 %v28, 24
    %ok1 = binary and i64 %ok1a, %ok1b
    %c1 = cmp ne i64 %ok1, 0
    branch %c1, ^test2, ^fail
  block ^test2:
    # Forward overlap 8 bytes: buf[3..11] = cur buf[0..8] = {1,2,3,4,5,1,2,3}
    call void @shift_overlap_8(%base)
    %p3 = index u8 %base, 3
    %v3 = load u8 %p3
    %p10 = index u8 %base, 10
    %v10 = load u8 %p10
    %ok2a = cmp eq u8 %v3, 1
    %ok2b = cmp eq u8 %v10, 3
    %ok2 = binary and i64 %ok2a, %ok2b
    %c2 = cmp ne i64 %ok2, 0
    branch %c2, ^test3, ^fail
  block ^test3:
    # Backward overlap 12 bytes: buf[0..12] = cur buf[4..16]
    # cur buf[4] = 2 (from old buf[1]), cur buf[15] = 11 (from old buf[10])
    call void @shift_overlap_12_back(%base)
    %v0 = load u8 %base
    %p11 = index u8 %base, 11
    %v11 = load u8 %p11
    %ok3a = cmp eq u8 %v0, 2
    %ok3b = cmp eq u8 %v11, 11
    %ok3 = binary and i64 %ok3a, %ok3b
    %c3 = cmp ne i64 %ok3, 0
    branch %c3, ^test4, ^fail
  block ^test4:
    call void @move_slot_40(%base, 12345)
    %w0 = load i64 %base
    %p8 = index u8 %base, 8
    %w1 = load i64 %p8
    %ok4a = cmp eq i64 %w0, 12345
    %ok4b = cmp eq i64 %w1, 77
    %ok4 = binary and i64 %ok4a, %ok4b
    %c4 = cmp ne i64 %ok4, 0
    branch %c4, ^pass, ^fail
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
