# Batch 104: a 64-bit value sign-extended to 128 bits keeps its two halves
# (the low word and its sign) at -O3, so a returned or shifted wide value
# is a register pair instead of a wide conversion built in memory.

function @widen(%value : i64, %count : i64) -> i128 [no_inline=yes] {
  block ^entry:
    %moved = binary shr i64 %value, %count
    %wide = convert sext i128 i64 %moved
    return i128 %wide
}

function @scaled(%value : i64) -> i128 [no_inline=yes] {
  block ^entry:
    %wide = convert sext i128 i64 %value
    %twice = binary shl i128 %wide, 1
    return i128 %twice
}

function @unsigned(%value : i64) -> i128 [no_inline=yes] {
  block ^entry:
    %wide = convert zext i128 i64 %value
    return i128 %wide
}
