# The dead sum uses the same value twice. The survivors use it both
# directly and as an incoming phi value. The other incoming value
# must keep its upper bits until the whole-word use has been evaluated.
function @combine(%flag : i32, %x : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %dead = binary add i32 %x, %x
    branch %flag, ^join, ^other
  block ^other:
    %y = binary xor i32 %x, 256
    jump ^join
  block ^join:
    %word = phi i32 [^entry: %x, ^other: %y]
    %lo = convert trunc u8 i32 %word
    %low = convert zext i32 u8 %lo
    %twice = binary add i32 %low, %low
    %sum = binary add i32 %word, %twice
    return i32 %sum
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %a = call i32 @combine(1, 259)
    %b = call i32 @combine(0, 259)
    %first = cmp ne i32 %a, 265
    %second = cmp ne i32 %b, 9
    %bad = binary or i32 %first, %second
    return i32 %bad
}
