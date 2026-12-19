# Batch 110: three places where the -O3 result for C++ had fallen behind
# the compiler this one was forked from.
#
# A step of an outer loop was sunk into the loop's latch even when that
# latch is a block of an inner loop (the inner loop's way out being the
# outer loop's way back), so it ran for every pass of the inner loop.  It
# stays outside the inner loop.
#
# A function all of whose paths end in a throw was taken for cold, like one
# that ends by stopping the program, and so was kept out of the try block
# that catches what it throws.  A throw leaves for a handler and the
# function runs as often as its caller: it is inlined like any other.
#
# An inner loop whose length the outer loop loads was left out of
# unrolling.  Rows of a sparse product are such loops; they are unrolled
# like the others.

declare global @__external_rtti_vtable____class_type_info [role=rtti_class, binding=strong, object=_ZTVN10__cxxabiv117__class_type_infoE]

declare function @__external_runtime____cxa_allocate_exception(%arg0 : i64) -> ptr [role=eh_allocate_exception, linkage=c, binding=strong, object=__cxa_allocate_exception]
declare function @__external_runtime____cxa_throw(%arg0 : ptr, %arg1 : ptr, %arg2 : ptr) -> void [return=noreturn, role=eh_throw, linkage=c, binding=strong, object=__cxa_throw]
declare function @__external_runtime____cxa_begin_catch(%arg0 : ptr) -> ptr [role=eh_begin_catch, linkage=c, binding=strong, object=__cxa_begin_catch]
declare function @__external_runtime____cxa_end_catch() -> void [role=eh_end_catch, linkage=c, binding=strong, object=__cxa_end_catch]

global @caught : i64 [binding=strong] = zero
global @__typeinfo_name__struct_Low [storage=readonly, binding=weak, object=_ZTS3Low] = {
  i8 51
  i8 76
  i8 111
  i8 119
  i8 0
}
global @__rtti_struct_Low [storage=readonly, binding=weak, object=_ZTI3Low] = {
  ptr addr @__external_rtti_vtable____class_type_info + 16
  ptr addr @__typeinfo_name__struct_Low
}

# Each of five records with every later one.
function @advance(%bodies : ptr, %scale : ptr) -> void [binding=strong, object=advance, no_inline=yes] {
  block ^entry:
    jump ^outer_cond
  block ^outer_cond:
    %i = phi i64 [^entry: 0, ^outer_step: %i1]
    %more = cmp ult i64 %i, 5
    branch %more, ^outer_body, ^done
  block ^outer_body:
    %first = binary add i64 %i, 1
    jump ^inner_cond
  block ^inner_cond:
    %j = phi i64 [^outer_body: %first, ^inner_body: %j1]
    %again = cmp ult i64 %j, 5
    branch %again, ^inner_body, ^outer_step
  block ^inner_body:
    %k = binary mul i64 %i, 5
    %at = binary add i64 %k, %j
    %ps = index inbounds f64 [projection=array_element] %scale, %at
    %s = load typed f64 %ps
    %oj = binary mul i64 %j, 96
    %bj = index inbounds i8 [projection=array_element] %bodies, %oj
    %oi = binary mul i64 %i, 96
    %bi = index inbounds i8 [projection=array_element] %bodies, %oi
    %ma0 = index inbounds i8 [projection=field] %bj, 56
    %xa0 = load typed f64 %ma0
    %da0 = binary mul f64 %s, %xa0
    %va0 = index inbounds i8 [projection=field] %bi, 32
    %oa0 = load typed f64 %va0
    %na0 = binary sub f64 %oa0, %da0
    store typed f64 %na0, %va0
    %ma1 = index inbounds i8 [projection=field] %bj, 0
    %xa1 = load typed f64 %ma1
    %da1 = binary mul f64 %s, %xa1
    %va1 = index inbounds i8 [projection=field] %bi, 40
    %oa1 = load typed f64 %va1
    %na1 = binary sub f64 %oa1, %da1
    store typed f64 %na1, %va1
    %ma2 = index inbounds i8 [projection=field] %bj, 8
    %xa2 = load typed f64 %ma2
    %da2 = binary mul f64 %s, %xa2
    %va2 = index inbounds i8 [projection=field] %bi, 48
    %oa2 = load typed f64 %va2
    %na2 = binary sub f64 %oa2, %da2
    store typed f64 %na2, %va2
    %mb0 = index inbounds i8 [projection=field] %bi, 56
    %xb0 = load typed f64 %mb0
    %db0 = binary mul f64 %s, %xb0
    %vb0 = index inbounds i8 [projection=field] %bj, 32
    %ob0 = load typed f64 %vb0
    %nb0 = binary add f64 %ob0, %db0
    store typed f64 %nb0, %vb0
    %mb1 = index inbounds i8 [projection=field] %bi, 0
    %xb1 = load typed f64 %mb1
    %db1 = binary mul f64 %s, %xb1
    %vb1 = index inbounds i8 [projection=field] %bj, 40
    %ob1 = load typed f64 %vb1
    %nb1 = binary add f64 %ob1, %db1
    store typed f64 %nb1, %vb1
    %mb2 = index inbounds i8 [projection=field] %bi, 8
    %xb2 = load typed f64 %mb2
    %db2 = binary mul f64 %s, %xb2
    %vb2 = index inbounds i8 [projection=field] %bj, 48
    %ob2 = load typed f64 %vb2
    %nb2 = binary add f64 %ob2, %db2
    store typed f64 %nb2, %vb2
    %j1 = binary add i64 %j, 1
    jump ^inner_cond
  block ^outer_step:
    %i1 = binary add i64 %i, 1
    jump ^outer_cond
  block ^done:
    return void
}

# Never returns: every path throws.
function @blowup(%n : i64) -> void [binding=strong, object=blowup] {
  block ^entry:
    %e = call ptr @__external_runtime____cxa_allocate_exception(8)
    store typed i64 %n, %e
    %info = addr @__rtti_struct_Low
    call void @__external_runtime____cxa_throw(%e, %info, 0)
    unreachable
}

function @attempt(%n : i64) -> void [binding=strong, object=attempt] {
  block ^entry:
    eh_try ^catch_dispatch
    call void @blowup(%n)
    eh_end
    jump ^try_end
  block ^catch_dispatch:
    eh_catch @__rtti_struct_Low, 1
    jump ^catch_entry
  block ^catch_entry:
    %x = exception ptr
    %sel = exception_selector i32
    %mine = cmp eq i32 %sel, 1
    branch %mine, ^catch_body, ^catch_next
  block ^catch_body:
    %obj = call ptr @__external_runtime____cxa_begin_catch(%x)
    eh_cleanup ^catch_cleanup
    %value = load typed i64 %obj
    %old = load typed i64 @caught
    %sum = binary add i64 %old, %value
    store typed i64 %sum, @caught
    eh_end
    call void @__external_runtime____cxa_end_catch()
    jump ^try_end
  block ^catch_cleanup:
    call void @__external_runtime____cxa_end_catch()
    eh_end
    resume
  block ^catch_next:
    resume
  block ^try_end:
    return void
}

# y = A x, each row with its own length, values and columns.
function @sparse_rows(%vals : ptr, %inds : ptr, %counts : ptr, %x : ptr, %y : ptr, %n : i64) -> void [binding=strong, object=sparse_rows, no_inline=yes] {
  block ^entry:
    jump ^outer_cond
  block ^outer_cond:
    %i = phi i64 [^entry: 0, ^outer_step: %i1]
    %more = cmp ult i64 %i, %n
    branch %more, ^outer_body, ^done
  block ^outer_body:
    %pv = index ptr %vals, %i
    %row = load ptr %pv
    %pi = index ptr %inds, %i
    %cols = load ptr %pi
    %pc = index i64 %counts, %i
    %len = load i64 %pc
    jump ^inner_cond
  block ^inner_cond:
    %j = phi i64 [^outer_body: 0, ^inner_body: %j1]
    %sum = phi f64 [^outer_body: 0, ^inner_body: %acc]
    %again = cmp ult i64 %j, %len
    branch %again, ^inner_body, ^outer_step
  block ^inner_body:
    %pe = index f64 %row, %j
    %v = load f64 %pe
    %pk = index i64 %cols, %j
    %k = load i64 %pk
    %px = index f64 %x, %k
    %xv = load f64 %px
    %prod = binary mul f64 %v, %xv
    %acc = binary add f64 %sum, %prod
    %j1 = binary add i64 %j, 1
    jump ^inner_cond
  block ^outer_step:
    %py = index f64 %y, %i
    store f64 %sum, %py
    %i1 = binary add i64 %i, 1
    jump ^outer_cond
  block ^done:
    return void
}
