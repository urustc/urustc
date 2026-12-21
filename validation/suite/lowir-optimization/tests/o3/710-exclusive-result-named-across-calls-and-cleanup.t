# Naming a returned local slot as the caller's exclusive indirect result
# eliminates staged copies across unkept helper calls and post-copy local
# cleanups.
#
# @chain_and_deferred_drop builds a 560-byte object across three slots,
# mutates it through unkept helpers across a cleanup region, and copies it
# into %out before running an unrelated cleanup: zero 560-byte slots and
# zero copyobj remain.  @captured_before_drop escapes the slot before a
# post-copy cleanup mutates the captured pointer, @partial_return leaves
# %out untouched on one path, and @post_copy_handler_read observes the slot
# during a post-copy unwind: all three controls keep their slot and copy.

declare global @__external_rtti_vtable____class_type_info [role=rtti_class, binding=strong, object=_ZTVN10__cxxabiv117__class_type_infoE]

declare function @__external_runtime____cxa_allocate_exception(%arg0 : i64) -> ptr [role=eh_allocate_exception, linkage=c, binding=strong, object=__cxa_allocate_exception]
declare function @__external_runtime____cxa_throw(%arg0 : ptr, %arg1 : ptr, %arg2 : ptr) -> void [return=noreturn, role=eh_throw, linkage=c, binding=strong, object=__cxa_throw]
declare function @__external_runtime____cxa_begin_catch(%arg0 : ptr) -> ptr [role=eh_begin_catch, linkage=c, binding=strong, object=__cxa_begin_catch]
declare function @__external_runtime____cxa_end_catch() -> void [role=eh_end_catch, linkage=c, binding=strong, object=__cxa_end_catch]

global @__typeinfo_name__struct_Err [storage=readonly, binding=weak, object=_ZTS3Err] = {
  i8 51
  i8 69
  i8 114
  i8 114
  i8 0
}
global @__rtti_struct_Err [storage=readonly, binding=weak, object=_ZTI3Err] = {
  ptr addr @__external_rtti_vtable____class_type_info + 16
  ptr addr @__typeinfo_name__struct_Err
}

global @three : obj<8x8> [binding=internal] = {
  i64 3
}
global @five : obj<8x8> [binding=internal] = {
  i64 5
}
global @eleven : obj<8x8> [binding=internal] = {
  i64 11
}
global @zero : obj<8x8> [binding=internal] = {
  i64 0
}
global @one : obj<8x8> [binding=internal] = {
  i64 1
}
global @saved_ptr : ptr [binding=internal] = zero
global @drop_log : i64 [binding=internal] = zero

function @maybe_throw(%flag : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %nz = cmp ne i64 %flag, 0
    branch %nz, ^throw, ^ok
  block ^throw:
    %e = call ptr @__external_runtime____cxa_allocate_exception(8)
    store i64 %flag, %e
    %info = addr @__rtti_struct_Err
    call void @__external_runtime____cxa_throw(%e, %info, 0)
    unreachable
  block ^ok:
    return void
}

function @init_big(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %v : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    zeroinit 560x8 %out
    store i64 %v, %out
    %q = index i64 %out, 69
    %t = binary add i64 %v, 69
    store i64 %t, %q
    return void
}

function @bump_big(%p : ptr) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %b = binary add i64 %a, 1
    store i64 %b, %p
    return void
}

function @sum_big(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %q = index i64 %p, 69
    %b = load i64 %q
    %s = binary add i64 %a, %b
    return i64 %s
}

function @record_drop(%p : ptr) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %v = load i64 %p
    %cur = load i64 @drop_log
    %next = binary add i64 %cur, %v
    store i64 %next, @drop_log
    return void
}

function @capture_ptr(%p : ptr) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    store ptr %p, @saved_ptr
    return void
}

function @drop_clobbers_saved(%p : ptr) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    call void @record_drop(%p)
    %q = load ptr @saved_ptr
    store i64 9999, %q
    return void
}

function @chain_and_deferred_drop(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %v : i64, %cond : i1, %flag : i64) -> void [binding=internal, no_inline=yes] {
  slot $s0 : obj<560x8>
  slot $s1 : obj<560x8>
  slot $s2 : obj<560x8>
  slot $other : obj<8x8>
  block ^entry:
    %a0 = addr $s0
    call void @init_big(%a0, %v)
    %ao = addr $other
    store i64 %v, %ao
    eh_cleanup ^clean1
    call void @maybe_throw(%flag)
    eh_end
    call void @bump_big(%a0)
    %a1 = addr $s1
    copyobj 560x8 %a0, %a1
    call void @bump_big(%a1)
    %a2 = addr $s2
    copyobj 560x8 %a1, %a2
    branch %cond, ^left, ^right
  block ^left:
    copyobj 560x8 %a2, %out
    call void @record_drop(%ao)
    return void
  block ^right:
    copyobj 560x8 %a2, %out
    call void @record_drop(%ao)
    return void
  block ^clean1:
    call void @record_drop(%ao)
    eh_end
    resume
}

function @captured_before_drop(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %v : i64) -> void [binding=internal, no_inline=yes] {
  slot $s0 : obj<560x8>
  slot $other : obj<8x8>
  block ^entry:
    %a0 = addr $s0
    call void @init_big(%a0, %v)
    call void @capture_ptr(%a0)
    %ao = addr $other
    store i64 %v, %ao
    copyobj 560x8 %a0, %out
    call void @drop_clobbers_saved(%ao)
    return void
}

function @partial_return(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %v : i64, %cond : i1) -> void [binding=internal, no_inline=yes] {
  slot $s0 : obj<560x8>
  slot $other : obj<8x8>
  block ^entry:
    %a0 = addr $s0
    call void @init_big(%a0, %v)
    %ao = addr $other
    store i64 %v, %ao
    branch %cond, ^do_copy, ^skip
  block ^do_copy:
    copyobj 560x8 %a0, %out
    call void @record_drop(%ao)
    return void
  block ^skip:
    call void @record_drop(%ao)
    return void
}

function @post_copy_handler_read(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=560], %v : i64, %flag : i64) -> void [binding=internal, no_inline=yes] {
  slot $s0 : obj<560x8>
  slot $tmp : obj<8x8>
  block ^entry:
    %a0 = addr $s0
    call void @init_big(%a0, %v)
    copyobj 560x8 %a0, %out
    eh_cleanup ^clean1
    call void @maybe_throw(%flag)
    eh_end
    return void
  block ^clean1:
    %s = call i64 @sum_big(%a0)
    %at = addr $tmp
    store i64 %s, %at
    call void @record_drop(%at)
    eh_end
    resume
}

function @call_post_copy(%out : ptr, %v : i64, %flag : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    eh_try ^catch_dispatch
    call void @post_copy_handler_read(%out, %v, %flag)
    eh_end
    return i64 0
  block ^catch_dispatch:
    eh_catch @__rtti_struct_Err, 1
    jump ^catch_entry
  block ^catch_entry:
    %x = exception ptr
    %sel = exception_selector i32
    %mine = cmp eq i32 %sel, 1
    branch %mine, ^catch_body, ^catch_next
  block ^catch_body:
    %obj = call ptr @__external_runtime____cxa_begin_catch(%x)
    %val = load i64 %obj
    call void @__external_runtime____cxa_end_catch()
    return i64 %val
  block ^catch_next:
    resume
}

function @main() -> i32 [role=entry] {
  slot $buf : obj<560x8>
  block ^entry:
    %three = load volatile i64 @three
    %five = load volatile i64 @five
    %eleven = load volatile i64 @eleven
    %zero = load volatile i64 @zero
    %one = load volatile i64 @one
    %t = cmp ne i64 %one, 0
    %f = cmp ne i64 %zero, 0
    %p = addr $buf
    call void @chain_and_deferred_drop(%p, %five, %t, %zero)
    %r0 = call i64 @sum_big(%p)
    call void @chain_and_deferred_drop(%p, %three, %f, %zero)
    %r1 = call i64 @sum_big(%p)
    call void @captured_before_drop(%p, %five)
    %r2 = call i64 @sum_big(%p)
    call void @init_big(%p, %eleven)
    call void @partial_return(%p, %five, %f)
    %r3 = call i64 @sum_big(%p)
    call void @partial_return(%p, %five, %t)
    %r4 = call i64 @sum_big(%p)
    %c0 = call i64 @call_post_copy(%p, %three, %zero)
    %r5 = call i64 @sum_big(%p)
    %c1 = call i64 @call_post_copy(%p, %three, %one)
    %log = load i64 @drop_log
    %e0 = binary xor i64 %r0, 81
    %e1 = binary xor i64 %r1, 77
    %e2 = binary xor i64 %r2, 79
    %e3 = binary xor i64 %r3, 91
    %e4 = binary xor i64 %r4, 79
    %e5 = binary xor i64 %c0, 0
    %e6 = binary xor i64 %r5, 75
    %e7 = binary xor i64 %c1, 1
    %e8 = binary xor i64 %log, 98
    %o1 = binary or i64 %e0, %e1
    %o2 = binary or i64 %o1, %e2
    %o3 = binary or i64 %o2, %e3
    %o4 = binary or i64 %o3, %e4
    %o5 = binary or i64 %o4, %e5
    %o6 = binary or i64 %o5, %e6
    %o7 = binary or i64 %o6, %e7
    %o8 = binary or i64 %o7, %e8
    %bad = cmp ne i64 %o8, 0
    %code = convert zext i32 i1 %bad
    return i32 %code
}
