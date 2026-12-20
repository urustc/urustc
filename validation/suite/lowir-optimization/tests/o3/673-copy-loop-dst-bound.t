function @copy_dst_bound_u32(%dst : ptr, %src : ptr, %n : i64) -> ptr [no_inline=yes] {
  block ^entry:
    %bytes = binary shl i64 %n, 2
    %end = index i8 %dst, %bytes
    jump ^head
  block ^head:
    %d = phi ptr [^entry: %dst, ^body: %d1]
    %s = phi ptr [^entry: %src, ^body: %s1]
    %more = cmp ne ptr %d, %end
    branch %more, ^body, ^done
  block ^body:
    %v = load u32 %s
    store u32 %v, %d
    %d1 = index i8 %d, 4
    %s1 = index i8 %s, 4
    jump ^head
  block ^done:
    return ptr %s
}

function @copy_dst_bound_f64(%dst : ptr, %src : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %bytes = binary shl i64 %n, 3
    %end = index i8 %dst, %bytes
    jump ^head
  block ^head:
    %d = phi ptr [^entry: %dst, ^body: %d1]
    %s = phi ptr [^entry: %src, ^body: %s1]
    %more = cmp ne ptr %d, %end
    branch %more, ^body, ^done
  block ^body:
    %v = load f64 %s
    store f64 %v, %d
    %d1 = index i8 %d, 8
    %s1 = index i8 %s, 8
    jump ^head
  block ^done:
    return void
}

function @volatile_copy_dst_bound(%dst : ptr, %src : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %bytes = binary shl i64 %n, 2
    %end = index i8 %dst, %bytes
    jump ^head
  block ^head:
    %d = phi ptr [^entry: %dst, ^body: %d1]
    %s = phi ptr [^entry: %src, ^body: %s1]
    %more = cmp ne ptr %d, %end
    branch %more, ^body, ^done
  block ^body:
    %v = load volatile u32 %s
    store volatile u32 %v, %d
    %d1 = index i8 %d, 4
    %s1 = index i8 %s, 4
    jump ^head
  block ^done:
    return void
}

function @main() -> i32 [role=entry] {
  slot $src : obj<64x8>
  slot $dst : obj<64x8>
  slot $fsrc : obj<64x8>
  slot $fdst : obj<64x8>
  block ^entry:
    %sp = addr $src
    %dp = addr $dst
    %s0 = index u32 %sp, 0
    store u32 11, %s0
    %s1 = index u32 %sp, 1
    store u32 22, %s1
    %s2 = index u32 %sp, 2
    store u32 33, %s2
    %s3 = index u32 %sp, 3
    store u32 44, %s3
    %end_s = call ptr @copy_dst_bound_u32(%dp, %sp, 4)
    %want_s = index u32 %sp, 4
    %bad_s = cmp ne ptr %end_s, %want_s
    branch %bad_s, ^fail, ^c1
  block ^c1:
    %d3 = index u32 %dp, 3
    %v3 = load u32 %d3
    %bad3 = cmp ne u32 %v3, 44
    branch %bad3, ^fail, ^c2
  block ^c2:
    %dp1 = index u32 %dp, 1
    %unused = call ptr @copy_dst_bound_u32(%dp1, %dp, 3)
    %v_ov = load u32 %d3
    %bad_ov = cmp ne u32 %v_ov, 11
    branch %bad_ov, ^fail, ^c3
  block ^c3:
    %fsp = addr $fsrc
    %fdp = addr $fdst
    store f64 3.5, %fsp
    %fs1 = index f64 %fsp, 1
    store f64 7.25, %fs1
    call void @copy_dst_bound_f64(%fdp, %fsp, 2)
    %fd1 = index f64 %fdp, 1
    %fv1 = load f64 %fd1
    %bad_f = cmp ne f64 %fv1, 7.25
    branch %bad_f, ^fail, ^c4
  block ^c4:
    call void @volatile_copy_dst_bound(%dp, %sp, 4)
    %v4 = load u32 %d3
    %bad4 = cmp ne u32 %v4, 44
    branch %bad4, ^fail, ^ok
  block ^ok:
    return i32 0
  block ^fail:
    return i32 1
}
