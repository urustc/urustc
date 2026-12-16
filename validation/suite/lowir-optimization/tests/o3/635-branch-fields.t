# A single word serves as a whole value on one branch and holds
# two fields on the other. The flag is only a byte wide.
function @fill(%out : ptr, %value : i64) -> void [no_inline=yes] {
  block ^entry:
    store i64 %value, %out
    return void
}

function @pick(%bits : i64, %mode : u32) -> i64 [no_inline=yes] {
  slot $record : obj<8x8>
  block ^entry:
    %p = addr $record
    call void @fill(%p, %bits)
    %word = load i64 %p
    branch %mode, ^check, ^whole
  block ^whole:
    return i64 %word
  block ^check:
    %valid = cmp eq u32 %mode, 1
    branch %valid, ^fields, ^empty
  block ^empty:
    return i64 0
  block ^fields:
    %flag = convert trunc u8 i64 %word
    %hi = binary ushr i64 %word, 32
    %field = convert trunc u32 i64 %hi
    %zero = cmp eq u8 %flag, 0
    %selected = select u32 %zero, %field, 13
    %result = convert zext i64 u32 %selected
    return i64 %result
}

# The middle block replaces the word before the last branch.
# Use the original high half, even on that branch.
function @saved(%bits : i64, %mode : u32) -> i64 [no_inline=yes] {
  slot $record : obj<8x8>
  block ^entry:
    %p = addr $record
    call void @fill(%p, %bits)
    %word = load i64 %p
    branch %mode, ^change, ^whole
  block ^whole:
    return i64 %word
  block ^change:
    store volatile i64 0, %p
    %valid = cmp eq u32 %mode, 1
    branch %valid, ^field, ^empty
  block ^empty:
    return i64 0
  block ^field:
    %hi = binary ushr i64 %word, 32
    %field32 = convert trunc u32 i64 %hi
    store volatile i64 2, %p
    %changed = binary xor u32 %field32, 1
    %out = convert zext i64 u32 %changed
    return i64 %out
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call i64 @pick(-1, 0)
    %b = call i64 @pick(-256, 1)
    %c = call i64 @pick(-1, 1)
    %d = call i64 @pick(-1, 2)
    %e = call i64 @saved(-256, 1)
    %aa = cmp eq i64 %a, -1
    %bb = cmp eq i64 %b, 4294967295
    %cc = cmp eq i64 %c, 13
    %dd = cmp eq i64 %d, 0
    %ee = cmp eq i64 %e, 4294967294
    %r1 = binary and i64 %aa, %bb
    %r2 = binary and i64 %r1, %cc
    %r3 = binary and i64 %r2, %dd
    %ok = binary and i64 %r3, %ee
    branch %ok, ^yes, ^no
  block ^yes:
    return i32 0
  block ^no:
    return i32 1
}
