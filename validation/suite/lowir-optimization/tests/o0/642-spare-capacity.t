declare function @abort() -> void [return=noreturn]

# A full buffer takes a slow edge. Only that edge needs a second check.
function @reserve(%used : i64, %cap : i64, %fresh : ptr, %index : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %full = cmp eq i64 %used, %cap
    branch unlikely %full, ^reload, ^join
  block ^reload:
    %a = load i64 %fresh
    %p = index u8 %fresh, 8
    %b = load i64 %p
    jump ^join
  block ^join:
    %size = phi i64 [^entry: %used, ^reload: %a]
    %limit = phi i64 [^reload: %b, ^entry: %cap]
    %base = load i64 %index
    %space = binary sub i64 %limit, %size
    %empty = cmp eq i64 %space, 0
    branch %empty, ^fail, ^use
  block ^use:
    %address = binary add i64 %base, %size
    return i64 %address
  block ^fail:
    call void @abort()
    unreachable
}

# Even when the guard matches, a volatile read must run on failure.
function @observed(%used : i64, %cap : i64, %fresh : ptr, %index : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %space = cmp ne i64 %used, %cap
    branch %space, ^join, ^reload
  block ^reload:
    %a = load i64 %fresh
    %p = index u8 %fresh, 8
    %b = load i64 %p
    jump ^join
  block ^join:
    %size = phi i64 [^entry: %used, ^reload: %a]
    %limit = phi i64 [^entry: %cap, ^reload: %b]
    %seen = load volatile i64 %index
    %ok = cmp ne i64 %size, %limit
    branch %ok, ^use, ^fail
  block ^use:
    store i64 %size, %index
    return i64 %seen
  block ^fail:
    return i64 -1
}

# A zero test of a single-use XOR is another equality test.
function @different(%x : i64, %y : i64, %z : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %bits = binary xor i64 %x, %y
    %neq = cmp ne i64 %bits, 0
    branch %neq, ^keep, ^change
  block ^keep:
    return i64 %x
  block ^change:
    return i64 %z
}

function @main() -> i32 {
  slot $data : obj<24x8>
  block ^entry:
    %p = addr $data
    %q = index u8 %p, 8
    %r = index u8 %p, 16
    store i64 8, %p
    store i64 12, %q
    store i64 40, %r
    %a = call i64 @reserve(4, 10, %p, %r)
    %b = call i64 @reserve(5, 5, %p, %r)
    %c = call i64 @different(4, 3, 2)
    store i64 8, %q
    %d = call i64 @observed(5, 5, %p, %r)
    %x = cmp eq i64 %a, 44
    %y = cmp eq i64 %b, 48
    %z = cmp eq i64 %c, 4
    %xy = binary and i64 %x, %y
    %w = cmp eq i64 %d, -1
    %wz = binary and i64 %w, %z
    %ok = binary and i64 %xy, %wz
    %exit = select i32 %ok, 0, 1
    return i32 %exit
}
