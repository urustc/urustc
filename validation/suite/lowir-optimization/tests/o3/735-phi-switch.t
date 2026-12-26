# The join in choose only returns a value. The same shape in dispatch
# tests the merged tag, so the incoming constant can bypass the switch.
function @choose(%x : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %empty = cmp eq i32 %x, 0
    branch %empty, ^join, ^more
  block ^more:
    %other = binary xor i32 %x, 7
    jump ^join
  block ^join:
    %value = phi i32 [^entry: 19, ^more: %other]
    return i32 %value
}

function @dispatch(%x : i64, %tag : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %empty = cmp eq i64 %x, 0
    branch %empty, ^join, ^more
  block ^more:
    %other = binary xor i64 %tag, %x
    jump ^join
  block ^join:
    %value = phi i64 [^entry: 7, ^more: %other]
    switch %value, ^miss, 7:^hit, 12:^next
  block ^miss:
    return i32 11
  block ^hit:
    return i32 23
  block ^next:
    return i32 31
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %known = call i32 @dispatch(0, 1)
    %other = call i32 @dispatch(1, 13)
    %miss = call i32 @dispatch(1, 2)
    %left = call i32 @choose(0)
    %right = call i32 @choose(2)
    %e0 = binary xor i32 %known, 23
    %e1 = binary xor i32 %other, 31
    %e2 = binary xor i32 %miss, 11
    %e3 = binary xor i32 %left, 19
    %e4 = binary xor i32 %right, 5
    %both = binary or i32 %e3, %e4
    %arms = binary or i32 %e0, %e1
    %cases = binary or i32 %arms, %e2
    %bad = binary or i32 %cases, %both
    return i32 %bad
}
