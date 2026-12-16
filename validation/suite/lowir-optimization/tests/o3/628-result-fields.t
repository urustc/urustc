# An exclusive result may initialize part of a local record.
function @produce(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=16], %x : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    store i64 %x, %out
    %end = index u8 %out, 8
    %y = binary add i64 %x, 5
    store i64 %y, %end
    return void
}

function @sum(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %x = load i64 %p
    %end = index u8 %p, 16
    %y = load i64 %end
    %n = binary add i64 %x, %y
    return i64 %n
}

function @record(%x : i64) -> i64 [no_inline=yes] {
  slot $record : obj<24x8>
  block ^entry:
    %p = addr $record
    %field = index u8 %p, 8
    call void @produce(%field, %x)
    store i64 7, %p
    %n = call i64 @sum(%p)
    return i64 %n
}

# Exclusivity allows the writer to publish the address.
function @publish(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=16], %save : ptr, %x : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    store i64 %x, %out
    store ptr %out, %save
    return void
}

function @read_saved(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %x = load i64 %p
    return i64 %x
}

function @escaped(%x : i64) -> i64 [no_inline=yes] {
  slot $data : obj<16x8>
  slot $save : ptr
  block ^entry:
    %p = addr $data
    %save = addr $save
    call void @publish(%p, %save, %x)
    %alias = load ptr %save
    %next = binary add i64 %x, 1
    store i64 %next, %alias
    %n = call i64 @read_saved(%p)
    return i64 %n
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %first = call i64 @record(30)
    %second = call i64 @escaped(99)
    %a = cmp eq i64 %first, 42
    %b = cmp eq i64 %second, 100
    %ok = binary and i1 %a, %b
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
