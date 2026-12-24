# A fused multiply-add is one instruction. It can keep its result in the place
# of a factor or of the addend, and it can read a constant from memory.
# `@main` calls none of these functions, because the processor may lack FMA.
function @sum_of_products(%n : i64, %x : ptr, %y : ptr) -> v128 [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %sum = phi v128 [^entry: 0, ^loop: %more]
    %px = index i64 %x, %i
    %py = index i64 %y, %i
    %a = load v128 %px
    %b = load v128 %py
    %more = vector fmaddps %a, %b, %sum
    %next = binary add i64 %i, 2
    %again = cmp ult i64 %next, %n
    branch %again, ^loop, ^done
  block ^done:
    return v128 %more
}
function @polynomial(%x : v128, %a : v128, %b : v128, %c : v128) -> v128 [no_inline=yes] {
  block ^entry:
    %ax = vector fmaddpd %a, %x, %b
    %r = vector fmaddpd %ax, %x, %c
    return v128 %r
}
function @all_live(%a : v128, %b : v128, %c : v128) -> v128 [no_inline=yes] {
  block ^entry:
    %f = vector fmaddps %a, %b, %c
    %ab = vector addps %a, %b
    %abc = vector addps %ab, %c
    %r = vector mulps %f, %abc
    return v128 %r
}
function @scalars(%a : f32, %b : f32, %c : f32) -> f32 [no_inline=yes] {
  block ^entry:
    %first = fma f32 %a, %b, %c
    %r = fma f32 %first, %first, 0x1p+0
    return f32 %r
}
function @doubles(%a : f64, %b : f64) -> f64 [no_inline=yes] {
  block ^entry:
    %r = fma f64 %a, %a, %b
    return f64 %r
}
# The caller found out whether the processor has FMA. The product of the
# unchanging operands must stay behind that test.
function @where_available(%has : i32, %n : i64, %a : v128, %p : ptr) -> void [no_inline=yes] {
  block ^entry:
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^rest: %next]
    %at = index i64 %p, %i
    branch %has, ^fused, ^plain
  block ^fused:
    %f = vector fmaddps %a, %a, %a
    store v128 %f, %at
    jump ^rest
  block ^plain:
    store v128 %a, %at
    jump ^rest
  block ^rest:
    %next = binary add i64 %i, 2
    %again = cmp ult i64 %next, %n
    branch %again, ^loop, ^done
  block ^done:
    return void
}
function @main() -> i32 [role=entry] {
  block ^entry:
    return i32 0
}
