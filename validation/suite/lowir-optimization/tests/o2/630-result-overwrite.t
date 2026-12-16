# Writing to the result between the call and the copy must not change the payload.
function @write(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=8], %x : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    store i64 %x, %out
    return void
}

function @replace(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=8], %x : i64) -> void [no_inline=yes] {
  slot $tmp : obj<8x8>
  block ^entry:
    %p = addr $tmp
    call void @write(%p, %x)
    store i64 9, %out
    copyobj 8x8 %p, %out
    return void
}

function @main() -> i32 [role=entry] {
  slot $record : obj<8x8>
  block ^entry:
    %p = addr $record
    call void @replace(%p, 53)
    %head = load i64 %p
    %ok = cmp eq i64 %head, 53
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
