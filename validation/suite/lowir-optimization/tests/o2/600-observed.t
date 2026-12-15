# Share the load while keeping the function stored in @address callable.
global @address : ptr = addr @observed
function @local(%p : ptr) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %v = load i32 %p
    return i32 %v
}
function @observed(%q : ptr) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %x = load i32 %q
    return i32 %x
}
function @use(%p : ptr) -> i32 {
  block ^entry:
    %result = call i32 @local(%p)
    return i32 %result
}
