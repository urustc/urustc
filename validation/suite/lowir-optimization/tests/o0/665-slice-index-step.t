function @sink_slice_step(%p : ptr, %end : ptr, %out : ptr) -> u32 [no_inline=yes] {
  block ^entry:
    %empty = cmp eq ptr %p, %end
    branch %empty, ^done, ^loop
  block ^loop:
    %cur = phi ptr [^entry: %p, ^loop: %next]
    %acc = phi u32 [^entry: 0, ^loop: %sum]
    %nn = copy nonnull ptr %cur
    %next = index u8 %cur, 4
    %val = load u32 %nn
    %xor = binary xor u32 %acc, %val
    %sum = binary mul u32 %xor, 16777619
    store u32 %sum, %out
    %fin = cmp eq ptr %end, %next
    branch %fin, ^done, ^loop
  block ^done:
    %res = phi u32 [^entry: 0, ^loop: %sum]
    return u32 %res
}

function @keep_live_base(%p : ptr, %end : ptr, %out : ptr) -> ptr [no_inline=yes] {
  block ^entry:
    %empty = cmp eq ptr %p, %end
    branch %empty, ^done, ^loop
  block ^loop:
    %cur = phi ptr [^entry: %p, ^cont: %next]
    %nn = copy nonnull ptr %cur
    %next = index u8 %cur, 4
    %val = load u32 %nn
    store u32 %val, %out
    %hit = cmp eq u32 %val, 42
    branch %hit, ^found, ^cont
  block ^cont:
    %fin = cmp eq ptr %end, %next
    branch %fin, ^done, ^loop
  block ^found:
    return ptr %cur
  block ^done:
    return ptr %end
}

function @main() -> i32 [role=entry] {
  slot $arr : obj<16x4>
  slot $out : obj<4x4>
  block ^entry:
    %p = addr $arr
    %o = addr $out
    store u32 3, %p
    %p1 = index u8 %p, 4
    store u32 42, %p1
    %p2 = index u8 %p, 8
    store u32 9, %p2
    %p3 = index u8 %p, 12
    store u32 5, %p3
    %end = index u8 %p, 16
    %h = call u32 @sink_slice_step(%p, %end, %o)
    %f = call ptr @keep_live_base(%p, %end, %o)
    %e0 = cmp eq u32 %h, 0
    %e1 = cmp ne ptr %f, %p1
    %bad = binary or i64 %e0, %e1
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
