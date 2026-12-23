# `first_byte` reads a record { owner, text, length } whose text must have no
# owner and a length of one. The two tests of the length merge into one, but
# the block of the second one also makes the pointer the load after it uses.
# That pointer is the record's text, not the owner that was found null.

global @text : obj<2x1> [storage=readonly, binding=internal] = {
  u8 41
  u8 42
}

function @first_byte(%record : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %owner = load i64 %record
    %text_at = index u8 %record, 8
    %text = load i64 %text_at
    %length_at = index u8 %record, 16
    %length = load u32 %length_at
    %owner_pointer = copy ptr %owner
    %owned = cmp ne ptr %owner_pointer, nullptr
    branch %owned, ^other, ^borrowed

  block ^borrowed:
    %empty = cmp eq u32 %length, 0
    branch %empty, ^other, ^filled

  block ^filled:
    %text_pointer = copy ptr %text
    %longer = cmp ne u32 %length, 1
    branch %longer, ^other, ^single

  block ^single:
    %at = index u8 %text_pointer, 1
    %byte = load u8 %at
    %wide = convert zext i64 u8 %byte
    return i64 %wide

  block ^other:
    return i64 0
}

function @main() -> i32 [role=entry] {
  slot $record : obj<24x8>
  block ^entry:
    %record = addr $record
    store ptr nullptr, $record
    %text = addr @text
    %text_at = index u8 %record, 8
    store ptr %text, %text_at
    %length_at = index u8 %record, 16
    store u32 1, %length_at
    %single = call i64 @first_byte(%record)
    store u32 2, %length_at
    %double = call i64 @first_byte(%record)
    store u32 0, %length_at
    %none = call i64 @first_byte(%record)
    store u32 1, %length_at
    store ptr %text, $record
    %owned = call i64 @first_byte(%record)
    %single_bad = cmp ne i64 %single, 42
    %rest = binary or i64 %double, %none
    %others = binary or i64 %rest, %owned
    %others_bad = cmp ne i64 %others, 0
    %any = binary or i64 %single_bad, %others_bad
    %status = convert trunc i32 i64 %any
    return i32 %status
}
