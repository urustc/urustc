# A wider write leaves the upper bits set. Both a folded branch and a
# materialized boolean must observe only the low bit.
function @branch_bit(%p : ptr) -> i32 {
  block ^entry:
    %bit = load i1 %p
    branch %bit, ^yes, ^no
  block ^yes:
    return i32 1
  block ^no:
    return i32 0
}
function @read_bit(%p : ptr) -> i32 {
  block ^entry:
    %bit = load volatile i1 %p
    %value = convert zext i32 i1 %bit
    return i32 %value
}
function @test_bit(%p : ptr) -> i32 {
  block ^entry:
    %bit = load i1 %p
    %one = cmp eq i1 %bit, 1
    %value = select i32 %one, 1, 0
    return i32 %value
}
function @main() -> i32 [role=entry] {
  slot $raw : u8
  block ^entry:
    %p = addr $raw
    store u8 254, %p
    %even = call i32 @branch_bit(%p)
    %v = call i32 @read_bit(%p)
    store u8 255, %p
    %odd = call i32 @test_bit(%p)
    %o = call i32 @read_bit(%p)
    %x = binary xor i32 %o, 1
    %y = binary xor i32 %odd, 1
    %zeros = binary or i32 %v, %even
    %ones = binary or i32 %x, %y
    %status = binary or i32 %zeros, %ones
    return i32 %status
}
