function @append(%dst : ptr, %at : i64, %word : u32) -> i64 [no_inline=yes] {
  slot $state : obj<24x8>

  block ^entry:
    %cursor = addr $state
    %bytes = index u8 %cursor, 8
    store u32 %word, %bytes
    jump ^copy

  block ^copy:
    %i = phi i64 [^entry: 0, ^copy: %again]
    %pos = phi i64 [^entry: %at, ^copy: %end]
    %next = binary add i64 %i, 1
    store i64 %next, %cursor
    %from = index u8 %bytes, %i
    %byte = load u8 %from
    %to = index u8 %dst, %pos
    store u8 %byte, %to
    %end = binary add i64 %pos, 1
    %again = load i64 %cursor
    %more = binary sub i64 4, %again
    branch %more, ^copy, ^done

  block ^done:
    return i64 %end
}

function @indirect(%handle : ptr, %at : i64, %word : i64) -> i64 [no_inline=yes] {
  slot $state : obj<24x8>

  block ^entry:
    %cursor = addr $state
    %bytes = index u8 %cursor, 8
    store i64 %word, %bytes
    %dst = load ptr %handle
    jump ^copy

  block ^copy:
    %i = phi i64 [^entry: 0, ^copy: %again]
    %pos = phi i64 [^entry: %at, ^copy: %end]
    %next = binary add i64 %i, 1
    store i64 %next, %cursor
    %from = index u8 %bytes, %i
    %byte = load u8 %from
    %to = index u8 %dst, %pos
    store u8 %byte, %to
    %end = binary add i64 %pos, 1
    %again = load i64 %cursor
    %more = cmp ne i64 %again, 8
    branch %more, ^copy, ^done

  block ^done:
    return i64 %end
}

function @slide(%word : u32) -> u8 [no_inline=yes] {
  slot $state : obj<24x8>

  block ^entry:
    %cursor = addr $state
    %bytes = index u8 %cursor, 8
    store u32 %word, %bytes
    %dst = index u8 %bytes, 1
    jump ^copy

  block ^copy:
    %i = phi i64 [^entry: 0, ^copy: %again]
    %pos = phi i64 [^entry: 0, ^copy: %end]
    %next = binary add i64 %i, 1
    store i64 %next, %cursor
    %from = index u8 %bytes, %i
    %byte = load u8 %from
    %to = index u8 %dst, %pos
    store u8 %byte, %to
    %end = binary add i64 %pos, 1
    %again = load i64 %cursor
    %more = binary sub i64 4, %again
    branch %more, ^copy, ^done

  block ^done:
    %last = index u8 %bytes, 4
    %result = load u8 %last
    return u8 %result
}

function @emit(%dst : ptr, %at : i64, %word : u32) -> i64 [no_inline=yes] {
  slot $state : obj<24x8>

  block ^entry:
    %cursor = addr $state
    %bytes = index u8 %cursor, 8
    store u32 %word, %bytes
    jump ^copy

  block ^copy:
    %i = phi i64 [^entry: 0, ^copy: %again]
    %pos = phi i64 [^entry: %at, ^copy: %end]
    %next = binary add i64 %i, 1
    store i64 %next, %cursor
    %from = index u8 %bytes, %i
    %byte = load u8 %from
    %to = index u8 %dst, %pos
    store volatile u8 %byte, %to
    %end = binary add i64 %pos, 1
    %again = load i64 %cursor
    %more = binary sub i64 4, %again
    branch %more, ^copy, ^done

  block ^done:
    return i64 %end
}

function @main() -> i32 [role=entry] {
  slot $buffer : obj<16x8>
  slot $handle : ptr
  block ^entry:
    %p = addr $buffer
    %h = addr $handle
    store ptr %p, %h
    store i64 0, %p
    %end = call i64 @append(%p, 1, 16909060)
    %padded = load i64 %p
    %a = cmp eq i64 %end, 5
    %b = cmp eq i64 %padded, 4328719360
    %c = call i64 @indirect(%h, %end, 1234567890123)
    %at = index u8 %p, 5
    %v = load i64 %at
    %d = cmp eq i64 %v, 1234567890123
    %e = cmp eq i64 %c, 13
    %last = call u8 @slide(16909060)
    %f = cmp eq u8 %last, 4
    %n = call i64 @emit(%p, 0, 11223344)
    %value = load u32 %p
    %g = cmp eq u32 %value, 11223344
    %h1 = cmp eq i64 %n, 4
    %ab = binary and i1 %a, %b
    %de = binary and i1 %d, %e
    %fg = binary and i1 %f, %g
    %pair = binary and i1 %ab, %de
    %ctrl = binary and i1 %fg, %h1
    %ok = binary and i1 %pair, %ctrl
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
