global @src_pair : obj<16x8> [storage=readonly, binding=internal] = {
  i64 111
  i64 222
}

function @sink_pair(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %q = index i8 %p, 8
    %b = load i64 %q
    %s = binary add i64 %a, %b
    return i64 %s
}

function @overwrite_zero(%dst : ptr, %a : i64, %b : i64) -> void [no_inline=yes] {
  block ^entry:
    zeroinit 16x8 %dst
    store i64 %a, %dst
    %hi = index i8 %dst, 8
    store i64 %b, %hi
    return void
}

function @overwrite_by_copy(%src : ptr, %a : i64) -> i64 [no_inline=yes] {
  slot $tmp : obj<16x8>
  block ^entry:
    %dst = addr $tmp
    store i64 %a, %dst
    copyobj 16x8 %src, %dst
    %r = call i64 @sink_pair(%dst)
    return i64 %r
}

function @initless_byte_copy(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  slot $word : i64
  block ^entry:
    %base = index u8 %p, %n
    %out = addr $word
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %src = index u8 %base, %i
    %dst = index u8 %out, %i
    %byte = load u8 %src
    store u8 %byte, %dst
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, 8
    branch %more, ^loop, ^done
  block ^done:
    %value = load i64 $word
    return i64 %value
}

function @copy_reads_first(%p : ptr, %dst : ptr, %a : i64) -> void [no_inline=yes] {
  block ^entry:
    store i64 %a, %p
    copyobj 16x8 %p, %dst
    return void
}

function @main() -> i32 [role=entry] {
  slot $a : obj<16x8>
  slot $b : obj<16x8>
  block ^entry:
    %pa = addr $a
    %pb = addr $b
    call void @overwrite_zero(%pa, 10, 20)
    %r0 = call i64 @sink_pair(%pa)
    %r1 = call i64 @overwrite_by_copy(@src_pair, 999)
    %r2 = call i64 @initless_byte_copy(@src_pair, 0)
    call void @copy_reads_first(%pa, %pb, 77)
    %r3 = call i64 @sink_pair(%pb)
    %e0 = cmp ne i64 %r0, 30
    %e1 = cmp ne i64 %r1, 333
    %e2 = cmp ne i64 %r2, 111
    %e3 = cmp ne i64 %r3, 97
    %t0 = binary or i64 %e0, %e1
    %t1 = binary or i64 %e2, %e3
    %bad = binary or i64 %t0, %t1
    %code = convert trunc i32 i64 %bad
    return i32 %code
}
