function @pair(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=16], %n : i64) -> void [binding=internal, inline_hint=yes] {
  block ^entry:
    %big = cmp ugt i64 %n, 9223372036854775807
    %len = binary mul i64 %n, 2
    %tag = select i64 %big, 1, 0
    %value = select i64 %big, 0, %len
    store i64 %tag, %out
    %p = index i8 %out, 8
    store i64 %value, %p
    return void
}

function @grow(%n : i64) -> i64 [cold=yes, no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    call void @pair(%p, %n)
    %tag = load i64 %p
    %q = index i8 %p, 8
    %len = load i64 %q
    %ok = cmp eq i64 %tag, 0
    %result = select i64 %ok, %len, 3
    return i64 %result
}

function @cold_pair(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=16], %n : i64) -> void [cold=yes, inline_hint=yes] {
  block ^entry:
    %big = cmp ugt i64 %n, 6148914691236517205
    %len = binary mul i64 %n, 3
    %tag = select i64 %big, 1, 0
    %value = select i64 %big, 0, %len
    store i64 %tag, %out
    %p = index i8 %out, 8
    store i64 %value, %p
    return void
}

function @slow(%n : i64) -> i64 [cold=yes, no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    call void @cold_pair(%p, %n)
    %tag = load i64 %p
    %q = index i8 %p, 8
    %len = load i64 %q
    %ok = cmp eq i64 %tag, 0
    %result = select i64 %ok, %len, 3
    return i64 %result
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call i64 @grow(21)
    %b = call i64 @grow(9223372036854775808)
    %sum = binary add i64 %a, %b
    %c = call i64 @slow(9)
    %d = call i64 @slow(6148914691236517206)
    %cold = binary add i64 %c, %d
    %good = cmp eq i64 %cold, 30
    %right = cmp eq i64 %sum, 45
    %ok = select i32 %good, %right, 0
    %rc = select i32 %ok, 0, 1
    return i32 %rc
}
