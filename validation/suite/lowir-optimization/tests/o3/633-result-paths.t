# The short arm stores a tag, a value and two zeros. On the other
# arm every field matters. The phi operands use both edge orders.
function @make(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=32], %x : i64) -> void [no_inline=yes] {
  block ^entry:
    %odd = binary and i64 %x, 1
    %value = binary add i64 %x, 7
    branch %odd, ^long, ^finish
  block ^long:
    %y = binary add i64 %x, 1
    %z = binary add i64 %x, 2
    jump ^finish
  block ^finish:
    %tag = phi i64 [^long: 1, ^entry: 0]
    %a = phi i64 [^entry: %value, ^long: %x]
    %b = phi i64 [^long: %y, ^entry: 0]
    %c = phi i64 [^entry: 0, ^long: %z]
    store i64 %tag, %out
    %p = index u8 %out, 8
    store i64 %a, %p
    %q = index u8 %out, 16
    store i64 %b, %q
    %r = index u8 %out, 24
    store i64 %c, %r
    return void
}

# Only the long arm needs the last two fields. A delayed read of
# either field must still precede the overwrite in that arm.
function @read(%x : i64) -> i64 [no_inline=yes] {
  slot $tmp : obj<32x8>
  block ^entry:
    %p = addr $tmp
    call void @make(%p, %x)
    %tag = load i64 %p
    %a = index u8 %p, 8
    %u = load i64 %a
    %b = index u8 %p, 16
    %v = load i64 %b
    %c = index u8 %p, 24
    %w = load i64 %c
    branch %tag, ^long, ^short
  block ^short:
    return i64 %u
  block ^long:
    store volatile i64 99, %b
    %sum = binary add i64 %u, %v
    %all = binary add i64 %sum, %w
    return i64 %all
}

# Another call overwrites the storage before the branch. On the
# taken arm the old value must survive, even if it was zero.
function @again(%x : i64) -> i64 [no_inline=yes] {
  slot $tmp : obj<32x8>
  block ^entry:
    %p = addr $tmp
    call void @make(%p, %x)
    %b = index u8 %p, 16
    %v = load i64 %b
    %c = index u8 %p, 24
    %w = load i64 %c
    call void @make(%p, 31)
    %tag = load i64 %p
    branch %tag, ^yes, ^no
  block ^yes:
    store volatile i64 77, %b
    %sum = binary add i64 %v, %w
    return i64 %sum
  block ^no:
    return i64 -1
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call i64 @read(4)
    %b = call i64 @read(5)
    %c = call i64 @again(4)
    %d = call i64 @again(5)
    %r = cmp eq i64 %a, 11
    %s = cmp eq i64 %b, 18
    %t = cmp eq i64 %c, 0
    %u = cmp eq i64 %d, 13
    %v = binary and i64 %r, %s
    %w = binary and i64 %t, %u
    %ok = binary and i64 %v, %w
    branch %ok, ^pass, ^fail
  block ^pass:
    return i32 0
  block ^fail:
    return i32 1
}
