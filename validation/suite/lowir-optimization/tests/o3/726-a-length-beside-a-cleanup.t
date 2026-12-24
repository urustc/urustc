# A list holds its capacity, its data and its length in three words. The
# numbers from %n down to 1 go into it one by one, and only a full list calls
# @grow, which can throw: a cleanup is around each round. The marks where the
# region begins and ends write no memory. So the length is what the round
# before has stored, and none reads it again (@filled). It is stored in every
# round all the same, for the cleanup reads it.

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

global @small : obj<16x8> [binding=internal] = zero
global @large : obj<64x8> [binding=internal] = zero
global @left : i64 [binding=internal] = zero

# Two places become eight, in other memory. Eight are all there are.
function @grow(%list : ptr) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %cap = load i64 %list
    %first = cmp eq i64 %cap, 2
    branch %first, ^larger, ^full
  block ^larger:
    copyobj 16x8 @small, @large
    store i64 8, %list
    %data = index u8 %list, 8
    %to = addr @large
    store ptr %to, %data
    return void
  block ^full:
    %e = call ptr @__external_runtime____cxa_allocate_exception(8)
    store i64 -1, %e
    %info = addr @__rtti_struct_Err
    call void @__external_runtime____cxa_throw(%e, %info, 0)
    unreachable
}

function @filled(%list : ptr, %n : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %length = index u8 %list, 16
    store i64 0, %length
    branch %n, ^round, ^done
  block ^round:
    %i = phi i64 [^entry: %n, ^put: %less]
    eh_cleanup ^cleanup
    %at = load i64 %length
    %cap = load i64 %list
    %full = cmp eq i64 %at, %cap
    branch %full, ^more, ^put
  block ^more:
    call void @grow(%list)
    jump ^put
  block ^put:
    %place = index u8 %list, 8
    %data = load ptr %place
    %to = index i64 %data, %at
    store i64 %i, %to
    %next = binary add i64 %at, 1
    store i64 %next, %length
    eh_end
    %less = binary sub i64 %i, 1
    branch %less, ^round, ^done
  block ^cleanup:
    %so_far = load i64 %length
    store i64 %so_far, @left
    eh_end
    resume
  block ^done:
    return void
}

# Takes the last number off again if it is even.
function @only_odd(%list : ptr) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %length = index u8 %list, 16
    %n = load i64 %length
    %last = binary sub i64 %n, 1
    %place = index u8 %list, 8
    %data = load ptr %place
    %from = index i64 %data, %last
    %value = load i64 %from
    %bit = binary and i64 %value, 1
    %kept = binary add i64 %last, %bit
    store i64 %kept, %length
    return void
}

# Here a call in the region writes the length.
function @filled_with_odd(%list : ptr, %n : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %length = index u8 %list, 16
    store i64 0, %length
    branch %n, ^round, ^done
  block ^round:
    %i = phi i64 [^entry: %n, ^put: %less]
    eh_cleanup ^cleanup
    %at = load i64 %length
    %cap = load i64 %list
    %full = cmp eq i64 %at, %cap
    branch %full, ^more, ^put
  block ^more:
    call void @grow(%list)
    jump ^put
  block ^put:
    %place = index u8 %list, 8
    %data = load ptr %place
    %to = index i64 %data, %at
    store i64 %i, %to
    %next = binary add i64 %at, 1
    store i64 %next, %length
    call void @only_odd(%list)
    eh_end
    %less = binary sub i64 %i, 1
    branch %less, ^round, ^done
  block ^cleanup:
    %so_far = load i64 %length
    store i64 %so_far, @left
    eh_end
    resume
  block ^done:
    return void
}

# The length after %n numbers, times 100, and the last of them; or -1 when
# the list is full.
function @length_of(%odd : i64, %n : i64) -> i64 [binding=internal, no_inline=yes] {
  slot $list : obj<24x8>
  block ^entry:
    %list = addr $list
    store i64 2, %list
    %data = index u8 %list, 8
    %start = addr @small
    store ptr %start, %data
    eh_try ^caught
    branch %odd, ^with_odd, ^with_all
  block ^with_odd:
    call void @filled_with_odd(%list, %n)
    eh_end
    jump ^after
  block ^with_all:
    call void @filled(%list, %n)
    eh_end
    jump ^after
  block ^after:
    %length = index u8 %list, 16
    %count = load i64 %length
    %last = binary sub i64 %count, 1
    %now = load ptr %data
    %from = index i64 %now, %last
    %value = load i64 %from
    %hundreds = binary mul i64 %count, 100
    %both = binary add i64 %hundreds, %value
    return i64 %both
  block ^caught:
    eh_catch @__rtti_struct_Err, 1
    %x = exception ptr
    %object = call ptr @__external_runtime____cxa_begin_catch(%x)
    %code = load i64 %object
    call void @__external_runtime____cxa_end_catch()
    return i64 %code
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %two = call i64 @length_of(0, 2)
    %a = cmp ne i64 %two, 201
    branch %a, ^bad, ^b
  block ^b:
    %six = call i64 @length_of(0, 6)
    %c = cmp ne i64 %six, 601
    branch %c, ^bad, ^d
  block ^d:
    %nine = call i64 @length_of(0, 9)
    %e = cmp ne i64 %nine, -1
    branch %e, ^bad, ^f
  block ^f:
    %left = load i64 @left
    %g = cmp ne i64 %left, 8
    branch %g, ^bad, ^h
  block ^h:
    %odd = call i64 @length_of(1, 9)
    %i = cmp ne i64 %odd, 501
    branch %i, ^bad, ^good
  block ^good:
    return i32 0
  block ^bad:
    return i32 1
}
