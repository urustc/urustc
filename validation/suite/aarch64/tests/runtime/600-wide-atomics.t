function @wide_load(%p : ptr, %o : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %v = atomic_load i128 %p, 2
    store i128 %v, %o
    return void
}
function @wide_load_ordered(%p : ptr, %o : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %v = atomic_load i128 %p, 5
    store i128 %v, %o
    return void
}
function @wide_store(%p : ptr, %q : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %v = load i128 %q
    atomic_store i128 %v, %p, 3
    return void
}
function @wide_exchange(%p : ptr, %q : ptr, %o : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %v = load i128 %q
    %r = atomic_exchange i128 %p, %v, 4
    store i128 %r, %o
    return void
}
function @wide_add(%p : ptr, %q : ptr, %o : ptr) -> void [linkage=c, binding=strong] {
  block ^entry:
    %v = load i128 %q
    %r = atomic_add_fetch i128 %p, %v, 5
    store i128 %r, %o
    return void
}
function @wide_compare_exchange(%p : ptr, %e : ptr, %q : ptr) -> i32 [linkage=c, binding=strong] {
  block ^entry:
    %v = load i128 %q
    %r = atomic_compare_exchange i128 %p, %e, %v, 5, 0
    %w = convert zext i32 i1 %r
    return i32 %w
}
