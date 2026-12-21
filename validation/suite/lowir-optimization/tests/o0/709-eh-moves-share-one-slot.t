# Non-escaping slot sharing and move joining work across exception-handling
# regions by tracking active handler stacks and unwinding liveness edges.
#
# @eh_chain moves a 320-byte object across two cleanup regions into three
# slots: one slot and no copyobj remain.  @eh_dead_after_throw reads the
# source in a cleanup handler before the move, then moves it to a second
# slot: still one slot and no copyobj.  @eh_handler_reads_source reads the
# source in a cleanup handler after the destination is mutated, and
# @eh_overwritten_after_throw overwrites a handler-live slot after a call
# that may throw: both keep two slots apart so unwinding reads the original
# bytes.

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
global @zero : obj<8x8> [binding=internal] = {
  i64 0
}
global @one : obj<8x8> [binding=internal] = {
  i64 1
}
global @cleanup_log : i64 [binding=internal] = zero
global @handler_sum : i64 [binding=internal] = zero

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

function @drop_other(%p : ptr) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %v = load i64 %p
    %cur = load i64 @cleanup_log
    %next = binary add i64 %cur, %v
    store i64 %next, @cleanup_log
    return void
}

function @record_sum(%v : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %cur = load i64 @handler_sum
    %next = binary add i64 %cur, %v
    store i64 %next, @handler_sum
    return void
}

function @make(%out : ptr, %seed : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    store i64 %seed, %out
    %q = index i64 %out, 39
    %t = binary add i64 %seed, 39
    store i64 %t, %q
    return void
}

function @bump(%p : ptr) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %b = binary add i64 %a, 1
    store i64 %b, %p
    return void
}

function @sum(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %q = index i64 %p, 39
    %b = load i64 %q
    %s = binary add i64 %a, %b
    return i64 %s
}

function @eh_chain(%seed : i64, %flag : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $s0 : obj<320x8>
  slot $s1 : obj<320x8>
  slot $s2 : obj<320x8>
  slot $other : obj<8x8>
  block ^entry:
    %a0 = addr $s0
    call void @make(%a0, %seed)
    %ao = addr $other
    store i64 %seed, %ao
    eh_cleanup ^clean1
    call void @maybe_throw(%flag)
    eh_end
    call void @bump(%a0)
    %a1 = addr $s1
    copyobj 320x8 %a0, %a1
    eh_cleanup ^clean2
    call void @maybe_throw(%flag)
    eh_end
    call void @bump(%a1)
    %a2 = addr $s2
    copyobj 320x8 %a1, %a2
    %r = call i64 @sum(%a2)
    call void @drop_other(%ao)
    return i64 %r
  block ^clean1:
    call void @drop_other(%ao)
    eh_end
    resume
  block ^clean2:
    call void @drop_other(%ao)
    eh_end
    resume
}

function @eh_dead_after_throw(%seed : i64, %flag : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $first : obj<320x8>
  slot $second : obj<320x8>
  block ^entry:
    %a = addr $first
    call void @make(%a, %seed)
    eh_cleanup ^clean1
    call void @maybe_throw(%flag)
    eh_end
    %b = addr $second
    copyobj 320x8 %a, %b
    call void @bump(%b)
    %r = call i64 @sum(%b)
    return i64 %r
  block ^clean1:
    %d = call i64 @sum(%a)
    call void @record_sum(%d)
    eh_end
    resume
}

function @eh_handler_reads_source(%seed : i64, %flag : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $first : obj<320x8>
  slot $second : obj<320x8>
  block ^entry:
    %a = addr $first
    call void @make(%a, %seed)
    %b = addr $second
    copyobj 320x8 %a, %b
    store i64 999, %b
    eh_cleanup ^clean1
    call void @maybe_throw(%flag)
    eh_end
    %r = call i64 @sum(%b)
    return i64 %r
  block ^clean1:
    %d = call i64 @sum(%a)
    call void @record_sum(%d)
    eh_end
    resume
}

function @eh_overwritten_after_throw(%seed : i64, %flag : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $first : obj<320x8>
  slot $other : obj<320x8>
  block ^entry:
    %a = addr $first
    call void @make(%a, %seed)
    %b = addr $other
    call void @make(%b, 50)
    eh_cleanup ^clean1
    call void @maybe_throw(%flag)
    eh_end
    zeroinit 320x8 %a
    store i64 7, %a
    %x = call i64 @sum(%a)
    %y = call i64 @sum(%b)
    %r = binary add i64 %x, %y
    return i64 %r
  block ^clean1:
    %d = call i64 @sum(%a)
    call void @record_sum(%d)
    eh_end
    resume
}

function @run_catching(%which : i64, %seed : i64, %flag : i64) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    eh_try ^catch_dispatch
    switch %which, ^case3, 0:^case0, 1:^case1, 2:^case2
  block ^case0:
    %r0 = call i64 @eh_chain(%seed, %flag)
    eh_end
    return i64 %r0
  block ^case1:
    %r1 = call i64 @eh_dead_after_throw(%seed, %flag)
    eh_end
    return i64 %r1
  block ^case2:
    %r2 = call i64 @eh_handler_reads_source(%seed, %flag)
    eh_end
    return i64 %r2
  block ^case3:
    %r3 = call i64 @eh_overwritten_after_throw(%seed, %flag)
    eh_end
    return i64 %r3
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
  block ^entry:
    %three = load volatile i64 @three
    %five = load volatile i64 @five
    %zero = load volatile i64 @zero
    %one = load volatile i64 @one
    %r0 = call i64 @run_catching(0, %five, %zero)
    %c0 = call i64 @run_catching(0, %three, %one)
    %r1 = call i64 @run_catching(1, %five, %zero)
    %c1 = call i64 @run_catching(1, %three, %one)
    %r2 = call i64 @run_catching(2, %five, %zero)
    %c2 = call i64 @run_catching(2, %three, %one)
    %r3 = call i64 @run_catching(3, %five, %zero)
    %c3 = call i64 @run_catching(3, %three, %one)
    %log = load i64 @cleanup_log
    %hsum = load i64 @handler_sum
    %e0 = binary xor i64 %r0, 51
    %e1 = binary xor i64 %c0, 1
    %e2 = binary xor i64 %r1, 50
    %e3 = binary xor i64 %c1, 1
    %e4 = binary xor i64 %r2, 1043
    %e5 = binary xor i64 %c2, 1
    %e6 = binary xor i64 %r3, 146
    %e7 = binary xor i64 %c3, 1
    %e8 = binary xor i64 %log, 8
    %e9 = binary xor i64 %hsum, 135
    %o1 = binary or i64 %e0, %e1
    %o2 = binary or i64 %o1, %e2
    %o3 = binary or i64 %o2, %e3
    %o4 = binary or i64 %o3, %e4
    %o5 = binary or i64 %o4, %e5
    %o6 = binary or i64 %o5, %e6
    %o7 = binary or i64 %o6, %e7
    %o8 = binary or i64 %o7, %e8
    %o9 = binary or i64 %o8, %e9
    %bad = cmp ne i64 %o9, 0
    %code = convert zext i32 i1 %bad
    return i32 %code
}
