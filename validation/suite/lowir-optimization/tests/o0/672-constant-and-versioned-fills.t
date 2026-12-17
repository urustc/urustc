function @assign_u32(%dst : ptr, %n : i64, %val : u32) -> void [binding=internal] {
  block ^entry:
    %bytes = binary shl i64 %n, 2
    %end = index i8 %dst, %bytes
    jump ^head
  block ^head:
    %p = phi ptr [^entry: %dst, ^body: %next]
    %more = cmp ne ptr %p, %end
    branch %more, ^body, ^done
  block ^body:
    store u32 %val, %p
    %next = index i8 %p, 4
    jump ^head
  block ^done:
    return void
}

function @const_fill_collapse(%dst : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    call void @assign_u32(%dst, %n, 4294967295)
    return void
}

function @const_fill_cloned_literals(%dst : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %bytes = binary mul i64 %n, 4
    %end = index u8 %dst, %bytes
    %chunk = binary and i64 %bytes, -16
    %end16 = index i8 %dst, %chunk
    branch %chunk, ^wide, ^tail
  block ^wide:
    %q = phi ptr [^entry: %dst, ^wide: %q2]
    store i64 -1, %q
    %q8 = index i8 %q, 8
    store i64 -1, %q8
    %q2 = index i8 %q, 16
    %again = cmp ne ptr %end16, %q2
    branch %again, ^wide, ^tail
  block ^tail:
    %p = phi ptr [^entry: %end16, ^wide: %end16, ^body: %next]
    %done = cmp eq ptr %end, %p
    branch %done, ^exit, ^body
  block ^body:
    %pa = copy nonnull ptr %p
    store u32 4294967295, %pa
    %next = index u8 %p, 4
    jump ^tail
  block ^exit:
    return void
}

function @runtime_fill_versioned(%dst : ptr, %n : i64, %v : u32) -> void [no_inline=yes] {
  block ^entry:
    call void @assign_u32(%dst, %n, %v)
    return void
}

function @non_repeated_const_fill(%dst : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    call void @assign_u32(%dst, %n, 305419896)
    return void
}

function @volatile_fill_kept(%dst : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %bytes = binary mul i64 %n, 4
    %end = index u8 %dst, %bytes
    %chunk = binary and i64 %bytes, -16
    %end16 = index i8 %dst, %chunk
    branch %chunk, ^wide, ^tail
  block ^wide:
    %q = phi ptr [^entry: %dst, ^wide: %q2]
    store volatile i64 -1, %q
    %q8 = index i8 %q, 8
    store volatile i64 -1, %q8
    %q2 = index i8 %q, 16
    %again = cmp ne ptr %end16, %q2
    branch %again, ^wide, ^tail
  block ^tail:
    %p = phi ptr [^entry: %end16, ^wide: %end16, ^body: %next]
    %done = cmp eq ptr %end, %p
    branch %done, ^exit, ^body
  block ^body:
    store volatile u32 4294967295, %p
    %next = index u8 %p, 4
    jump ^tail
  block ^exit:
    return void
}

function @check_u32(%buf : ptr, %n : i64, %want : u32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^cont: %i1]
    %more = cmp lt i64 %i, %n
    branch %more, ^body, ^ok
  block ^body:
    %p = index u32 %buf, %i
    %got = load u32 %p
    %bad = cmp ne u32 %got, %want
    branch %bad, ^fail, ^cont
  block ^cont:
    %i1 = binary add i64 %i, 1
    jump ^loop
  block ^ok:
    return i32 0
  block ^fail:
    return i32 1
}

function @main() -> i32 [role=entry] {
  slot $buf : obj<256x8>
  block ^entry:
    %p = addr $buf
    call void @const_fill_collapse(%p, 0)
    call void @const_fill_collapse(%p, 3)
    %c0 = call i32 @check_u32(%p, 3, 4294967295)
    branch %c0, ^fail, ^t1
  block ^t1:
    call void @const_fill_collapse(%p, 41)
    %c1 = call i32 @check_u32(%p, 41, 4294967295)
    branch %c1, ^fail, ^t2
  block ^t2:
    call void @const_fill_cloned_literals(%p, 37)
    %c2 = call i32 @check_u32(%p, 37, 4294967295)
    branch %c2, ^fail, ^t3
  block ^t3:
    call void @runtime_fill_versioned(%p, 43, 1431655765)
    %c3 = call i32 @check_u32(%p, 43, 1431655765)
    branch %c3, ^fail, ^t4
  block ^t4:
    call void @runtime_fill_versioned(%p, 43, 305419896)
    %c4 = call i32 @check_u32(%p, 43, 305419896)
    branch %c4, ^fail, ^t5
  block ^t5:
    call void @non_repeated_const_fill(%p, 39)
    %c5 = call i32 @check_u32(%p, 39, 305419896)
    branch %c5, ^fail, ^t6
  block ^t6:
    call void @volatile_fill_kept(%p, 9)
    %c6 = call i32 @check_u32(%p, 9, 4294967295)
    branch %c6, ^fail, ^ok
  block ^ok:
    return i32 0
  block ^fail:
    return i32 1
}
