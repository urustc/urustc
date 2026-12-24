# `total` adds four numbers and throws at the first one above 100. The loop
# has four known passes, so each of them is written out. The block that throws
# reads its number from the pass that found it. It also opens a cleanup, and
# the handler reads `%over`, which that block makes. A copy of the block for
# each pass would leave the handler without the value.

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

global @small : obj<32x8> [binding=internal] = {
  i64 1
  i64 20
  i64 100
  i64 3
}
global @large : obj<32x8> [binding=internal] = {
  i64 1
  i64 20
  i64 107
  i64 300
}
global @recorded : i64 [binding=internal] = zero

function @throw(%value : i64) -> void [return=noreturn, binding=internal, no_inline=yes] {
  block ^entry:
    %e = call ptr @__external_runtime____cxa_allocate_exception(8)
    store i64 %value, %e
    %info = addr @__rtti_struct_Err
    call void @__external_runtime____cxa_throw(%e, %info, 0)
    unreachable
}

function @record(%over : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    store i64 %over, @recorded
    return void
}

function @total(%numbers : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    jump ^test

  block ^test:
    %i = phi i64 [^entry: 0, ^next: %i_next]
    %sum = phi i64 [^entry: 0, ^next: %sum_next]
    %more = cmp ult i64 %i, 4
    branch %more, ^number, ^done

  block ^number:
    %at = index i64 %numbers, %i
    %value = load i64 %at
    %large = cmp ugt i64 %value, 100
    branch %large, ^fail, ^next

  block ^next:
    %sum_next = binary add i64 %sum, %value
    %i_next = binary add i64 %i, 1
    jump ^test

  block ^done:
    return i64 %sum

  block ^fail:
    %over = binary sub i64 %value, 100
    eh_cleanup ^undo
    call void @throw(%i)
    unreachable

  block ^undo:
    call void @record(%over)
    eh_end
    resume
}

# The position of the first large number, or 9 without one.
function @position(%numbers : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    eh_try ^caught
    %sum = call i64 @total(%numbers)
    eh_end
    return i64 9

  block ^caught:
    eh_catch @__rtti_struct_Err, 1
    %x = exception ptr
    %object = call ptr @__external_runtime____cxa_begin_catch(%x)
    %at = load i64 %object
    call void @__external_runtime____cxa_end_catch()
    eh_end
    return i64 %at
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %small = addr @small
    %large = addr @large
    %sum = call i64 @total(%small)
    %sum_bad = cmp ne i64 %sum, 124
    branch %sum_bad, ^one, ^second

  block ^second:
    %none = call i64 @position(%small)
    %none_bad = cmp ne i64 %none, 9
    branch %none_bad, ^two, ^third

  block ^third:
    %at = call i64 @position(%large)
    %at_bad = cmp ne i64 %at, 2
    branch %at_bad, ^three, ^fourth

  block ^fourth:
    %over = load i64 @recorded
    %over_bad = cmp ne i64 %over, 7
    branch %over_bad, ^four, ^good

  block ^good:
    return i32 0

  block ^one:
    return i32 1

  block ^two:
    return i32 2

  block ^three:
    return i32 3

  block ^four:
    return i32 4
}
