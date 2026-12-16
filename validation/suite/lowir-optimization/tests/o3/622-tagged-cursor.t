# A successful read advances the cursor, even when the byte is invalid.
global @bytes : obj<2x1> = {
  u8 9
  u8 255
}

function @read(%p : ptr, %n : i32, %fallback : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %more = cmp ugt i32 %n, 0
    branch %more, ^some, ^empty
  block ^some:
    %next = binary sub i32 %n, 1
    %byte = load u8 %p
    jump ^join
  block ^empty:
    %reason = load i32 %fallback
    jump ^join
  block ^join:
    %error = phi i32 [^some: 0, ^empty: %reason]
    %left = phi i32 [^some: %next, ^empty: %n]
    %value = phi u8 [^some: %byte, ^empty: 0]
    %tag = phi i32 [^some: 0, ^empty: 1]
    %ok = cmp eq i32 %tag, 0
    branch %ok, ^check, ^failed
  block ^check:
    %bad = cmp eq u8 %value, 255
    branch %bad, ^invalid, ^good
  block ^good:
    %wide = convert zext i32 u8 %value
    %sum = binary add i32 %left, %wide
    return i32 %sum
  block ^invalid:
    jump ^failed
  block ^failed:
    %code = phi i32 [^join: %error, ^invalid: 80]
    %result = binary add i32 %left, %code
    return i32 %result
}

# On the fallback path, a zero tag can still mean success. The same word
# holds either a byte or an error code. Preserve all bits on failure.
function @packed(%p : ptr, %use_input : i1, %tag : ptr, %fallback : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    branch %use_input, ^some, ^other
  block ^some:
    %byte = load u8 %p
    %wide = convert zext i32 u8 %byte
    jump ^join
  block ^other:
    %alt = load i32 %fallback
    jump ^join
  block ^join:
    %kind = phi ptr [^some: 0, ^other: %tag]
    %word = phi i32 [^some: %wide, ^other: %alt]
    %cost = phi i32 [^some: 1, ^other: 0]
    %ok = cmp eq ptr %kind, 0
    branch %ok, ^check, ^failed
  block ^check:
    %value = convert trunc u8 i32 %word
    %bad = cmp eq u8 %value, 255
    branch %bad, ^failed, ^good
  block ^good:
    %result = convert zext i32 u8 %value
    %x = binary add i32 %result, %cost
    return i32 %x
  block ^failed:
    %code = phi i32 [^join: %word, ^check: 80]
    %y = binary add i32 %code, %cost
    return i32 %y
}

function @main() -> i32 [role=entry] {
  slot $err : i32
  block ^entry:
    %p = addr @bytes
    %reason = addr $err
    store i32 40, %reason
    %q = index u8 %p, 1
    %a = call i32 @read(%p, 2, 0)
    %b = call i32 @read(%q, 1, 0)
    %c = call i32 @read(0, 0, %reason)
    store i32 513, %reason
    %d = call i32 @packed(%p, 1, %q, 0)
    %e = call i32 @packed(0, 0, 0, %reason)
    %f = call i32 @packed(0, 0, %p, %reason)
    %x = cmp eq i32 %a, 10
    %y = cmp eq i32 %b, 80
    %z = cmp eq i32 %c, 40
    %xy = binary and i1 %x, %y
    %aok = binary and i1 %xy, %z
    %u = cmp eq i32 %d, 10
    %v = cmp eq i32 %e, 1
    %w = cmp eq i32 %f, 513
    %uv = binary and i1 %u, %v
    %bok = binary and i1 %uv, %w
    %ok = binary and i1 %aok, %bok
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
