function @read_word(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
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
    %value = load i64 $word
    return i64 %value
}

function @observe(%p : ptr, %n : i64) -> i64 [no_inline=yes] {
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
    %byte = load volatile u8 %src
    store u8 %byte, %dst
    %next = binary add i64 %i, 1
    %more = cmp ult i64 %next, 8
    branch %more, ^loop, ^done
  block ^done:
    %value = load i64 $word
    return i64 %value
}

function @main() -> i32 [role=entry] {
  slot $x : obj<16x8>
  block ^entry:
    %p = addr $x
    store i64 256, %p
    %q = index u8 %p, 8
    store i64 2, %q
    %a = call i64 @read_word(%p, 1)
    %b = call i64 @observe(%p, 1)
    %sum = binary add i64 %a, %b
    %ok = cmp eq i64 %sum, 288230376151711746
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
