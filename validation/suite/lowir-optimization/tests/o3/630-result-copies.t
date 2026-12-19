# A complete word producer. Its result can be part of a larger record.
function @make(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=20], %x : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    %y = binary add i64 %x, 1
    store i64 %x, %out
    %p = index u8 %out, 8
    store i64 %y, %p
    %q = index u8 %out, 16
    store u32 42, %q
    return void
}

# A bulk transfer followed by its separately loaded last word.
function @wrap(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=20], %x : i64) -> void [no_inline=yes] {
  slot $tmp : obj<20x4>
  block ^entry:
    %p = addr $tmp
    call void @make(%p, %x)
    %q = index u8 %p, 16
    %word = load u32 %q
    copyobj 16x4 %p, %out
    %tail = index u8 %out, 16
    store u32 %word, %tail
    return void
}

# This payload begins just after the tag.
function @tagged(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=28], %x : i64) -> void [no_inline=yes] {
  slot $tmp : obj<20x4>
  block ^entry:
    %p = addr $tmp
    call void @make(%p, %x)
    %a = load i64 %p
    %q = index u8 %p, 8
    %b = load i64 %q
    %r = index u8 %p, 16
    %c = load u32 %r
    store i64 7, %out
    %field = index u8 %out, 8
    store i64 %a, %field
    %second = index u8 %out, 16
    store i64 %b, %second
    %last = index u8 %out, 24
    store u32 %c, %last
    return void
}

# The prefix write overlaps the destination. The payload must win.
function @overlap(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=24], %x : i64) -> void [no_inline=yes] {
  slot $tmp : obj<20x4>
  block ^entry:
    %p = addr $tmp
    call void @make(%p, %x)
    store i64 9, %out
    %field = index u8 %out, 4
    copyobj 20x4 %p, %field
    return void
}

# The copy at offset zero completely replaces the earlier store.
function @replace(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=20], %x : i64) -> void [no_inline=yes] {
  slot $tmp : obj<20x4>
  block ^entry:
    %p = addr $tmp
    call void @make(%p, %x)
    store i64 9, %out
    copyobj 20x4 %p, %out
    return void
}

# Even a complete writer may save its pointer. Keep its storage distinct.
function @save(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=16], %address : ptr, %x : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    store i64 %x, %out
    %q = index u8 %out, 8
    store i64 2, %q
    store ptr %out, %address
    return void
}

function @escaped(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=16], %x : i64) -> void [no_inline=yes] {
  slot $tmp : obj<16x8>
  slot $address : ptr
  block ^entry:
    %a = addr $address
    %p = addr $tmp
    call void @save(%p, %a, %x)
    copyobj 16x8 %p, %out
    %saved = load ptr %a
    store i64 99, %saved
    return void
}

# Only the first arm initializes both words.
function @maybe(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=16], %x : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    branch %x, ^both, ^last
  block ^both:
    store i64 %x, %out
    jump ^last
  block ^last:
    %q = index u8 %out, 8
    store i64 21, %q
    return void
}

function @partial(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=16], %x : i64) -> void [no_inline=yes] {
  slot $tmp : obj<16x8>
  block ^entry:
    %a = addr $tmp
    store i64 11, %a
    %p = addr $tmp
    call void @maybe(%p, %x)
    copyobj 16x8 %p, %out
    return void
}

# Two results occupy consecutive fields of a local record.
function @local(%x : i64) -> i64 [no_inline=yes] {
  slot $pair : obj<40x4>
  slot $a : obj<20x4>
  slot $b : obj<20x4>
  block ^entry:
    %p = addr $a
    call void @make(%p, %x)
    %first = addr $pair
    copyobj 20x4 %p, %first
    %q = addr $b
    call void @make(%q, 61)
    %second = index u8 %first, 20
    copyobj 20x4 %q, %second
    %field = index u8 %second, 8
    %a = load volatile i64 %first
    %b = load volatile i64 %field
    %sum = binary add i64 %a, %b
    return i64 %sum
}

# The read must observe the destination before the copy takes place.
function @observed(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=20], %x : i64) -> void [no_inline=yes] {
  slot $tmp : obj<20x4>
  block ^entry:
    store i64 37, %out
    %p = addr $tmp
    call void @make(%p, %x)
    %old = load volatile i64 %out
    copyobj 20x4 %p, %out
    %tail = index u8 %out, 8
    store i64 %old, %tail
    return void
}

function @main() -> i32 [role=entry] {
  slot $record : obj<32x8>
  block ^entry:
    %p = addr $record
    %p4 = index u8 %p, 4
    %p8 = index u8 %p, 8
    %p16 = index u8 %p, 16
    %p24 = index u8 %p, 24
    call void @wrap(%p, 17)
    %x = load i64 %p
    %y = load i64 %p8
    %z = load u32 %p16
    %a = cmp eq i64 %x, 17
    %b = cmp eq i64 %y, 18
    %c = cmp eq u32 %z, 42
    call void @tagged(%p, 51)
    %tag = load i64 %p
    %field = load i64 %p8
    %second = load i64 %p16
    %last = load u32 %p24
    %d = cmp eq i64 %tag, 7
    %e = cmp eq i64 %field, 51
    %f = cmp eq i64 %second, 52
    %g = cmp eq u32 %last, 42
    call void @overlap(%p, 33)
    %data = load i64 %p4
    %h = cmp eq i64 %data, 33
    call void @escaped(%p, 77)
    %old = load i64 %p
    %i = cmp eq i64 %old, 77
    call void @partial(%p, 0)
    %first = load i64 %p
    %j = cmp eq i64 %first, 11
    %sum = call i64 @local(5)
    %k = cmp eq i64 %sum, 67
    call void @observed(%p, 73)
    %prev = load i64 %p8
    %l = cmp eq i64 %prev, 37
    call void @replace(%p, 53)
    %head = load i64 %p
    %m = cmp eq i64 %head, 53
    %ab = binary and i1 %a, %b
    %cd = binary and i1 %c, %d
    %ef = binary and i1 %e, %f
    %gh = binary and i1 %g, %h
    %ij = binary and i1 %i, %j
    %ad = binary and i1 %ab, %cd
    %eh = binary and i1 %ef, %gh
    %ah = binary and i1 %ad, %eh
    %kl = binary and i1 %k, %l
    %il = binary and i1 %ij, %kl
    %am = binary and i1 %ah, %il
    %ok = binary and i1 %am, %m
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
