function @accumulate(%input : ptr, %state : ptr, %n : i64) -> i64 [no_inline=yes] {
  slot $word : i64
  block ^entry:
    branch %n, ^outer, ^empty
  block ^empty:
    return i64 0
  block ^outer:
    %j = phi i64 [^entry: 0, ^step: %jnext]
    store i64 0, $word
    %offset = binary mul i64 %j, 8
    %base = index u8 %input, %offset
    %out = addr $word
    jump ^loop
  block ^loop:
    %i = phi i64 [^outer: 0, ^loop: %next]
    %src = index u8 %base, %i
    %dst = index u8 %out, %i
    %byte = load u8 %src
    store u8 %byte, %dst
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, 8
    branch %more, ^loop, ^step
  block ^step:
    %acc = load i64 %state
    %value = load i64 $word
    %sum = binary add i64 %acc, %value
    store i64 %sum, %state
    %jnext = binary add i64 %j, 1
    %again = cmp ult i64 %jnext, %n
    branch %again, ^outer, ^done
  block ^done:
    return i64 %sum
}

# A write to the source must not change the copied value.
function @replace(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
  slot $word : i64
  block ^entry:
    store i64 0, $word
    %base = index u8 %p, %n
    %out = addr $word
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %src = index u8 %base, %i
    %dst = index u8 %out, %i
    %byte = load u8 %src
    store u8 %byte, %dst
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, 8
    branch %more, ^loop, ^done
  block ^done:
    store i64 99, %base
    %value = load i64 $word
    return i64 %value
}

function @main() -> i32 [role=entry] {
  slot $arr : obj<32x8>
  slot $state : i64
  block ^entry:
    %zero = call i64 @accumulate(0, 0, 0)
    %a = addr $arr
    %b = index i64 %a, 1
    %c = index i64 %a, 2
    %d = index i64 %a, 3
    store i64 1, %a
    store i64 2, %b
    store i64 3, %c
    store i64 4, %d
    %p = addr $state
    store i64 4294967295, %p
    %wide = call i64 @accumulate(%a, %p, 4)
    %saved = load i64 %p
    # The third iteration must read the updated sum of 6.
    %aliased = call i64 @accumulate(%a, %c, 4)
    %updated = load i64 %c
    %old = call i64 @replace(%a, 0)
    %new = load i64 %a
    %ok0 = cmp eq i64 %zero, 0
    %ok1 = cmp eq i64 %wide, 4294967305
    %ok2 = cmp eq i64 %saved, 4294967305
    %ok3 = cmp eq i64 %aliased, 16
    %ok4 = cmp eq i64 %updated, 16
    %ok5 = cmp eq i64 %old, 1
    %ok6 = cmp eq i64 %new, 99
    %plain = binary and i1 %ok1, %ok2
    %overlap = binary and i1 %ok3, %ok4
    %change = binary and i1 %ok5, %ok6
    %both = binary and i1 %plain, %overlap
    %other = binary and i1 %ok0, %change
    %ok = binary and i1 %both, %other
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
