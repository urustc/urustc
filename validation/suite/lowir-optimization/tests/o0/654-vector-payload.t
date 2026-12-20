# The tag selects whether to forward two words together. A load moved
# into the copy arm must still precede its first store.
function @forward(%src : ptr, %out : ptr) -> void [no_inline=yes] {
  block ^entry:
    %tag = load i64 %src
    %data = index u8 %src, 8
    %pair = load v128 %data
    branch %tag, ^copy, ^skip
  block ^copy:
    store volatile i64 77, %data
    store v128 %pair, %out
    return void
  block ^skip:
    return void
}

# The same overwrite before the branch blocks the move.
function @snapshot(%src : ptr, %out : ptr, %take : i1) -> void [no_inline=yes] {
  block ^entry:
    %pair = load v128 %src
    store volatile i64 99, %src
    branch %take, ^copy, ^skip
  block ^copy:
    store v128 %pair, %out
    return void
  block ^skip:
    return void
}

function @main() -> i32 [role=entry] {
  slot $record : obj<24x8>
  slot $target : obj<16x8>
  block ^entry:
    %p = addr $record
    %a = index u8 %p, 8
    %b = index u8 %p, 16
    %q = addr $target
    %c = index u8 %q, 8
    store i64 0, %p
    store i64 13, %a
    store i64 29, %b
    store i64 3, %q
    call void @forward(%p, %q)
    %skip = load i64 %q
    store i64 1, %p
    call void @forward(%p, %q)
    %lo = load i64 %q
    %hi = load i64 %c
    call void @snapshot(%a, %q, 1)
    %old = load i64 %q
    %new = load i64 %a
    %r = cmp eq i64 %skip, 3
    %s = cmp eq i64 %lo, 13
    %t = cmp eq i64 %hi, 29
    %u = cmp eq i64 %old, 77
    %v = cmp eq i64 %new, 99
    %w = binary and i1 %r, %s
    %x = binary and i1 %t, %u
    %y = binary and i1 %w, %x
    %ok = binary and i1 %y, %v
    %code = select i32 %ok, 0, 1
    return i32 %code
}
