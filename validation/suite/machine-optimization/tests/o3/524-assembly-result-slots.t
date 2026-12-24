# A block's results go to local variables, and the registers of the block may
# also be those that an address would be in. The address needs none: the
# store names the frame slot, and a slot that is only read again goes away.
assembly @multiply intel none 1 0 0 4 {
  operand i64 0 1 3 0 0 { alternative 1 1 -1 { group (rax:0) } }
  operand i64 2 3 3 0 0 { alternative 1 1 -1 { group (rdx:0) } }
  text "mul rdx"
}
assembly @exchange intel none 1 0 0 4 {
  operand i64 0 1 3 0 0 { alternative 1 1 -1 { group (rcx:0) } }
  operand i64 2 3 3 0 0 { alternative 1 1 -1 { group (rsi:0) } }
  text "xchg rcx, rsi"
}
function @fold(%values : ptr, %count : i64) -> i64 [no_inline=yes] {
  slot $low : i64
  slot $high : i64
  block ^entry:
    jump ^step
  block ^step:
    %index = phi i64 [^entry: 0, ^step: %after]
    %state = phi i64 [^entry: 1, ^step: %next]
    %place = index i64 %values, %index
    %value = load i64 %place
    %key = binary xor i64 %value, %state
    %low = addr $low
    %high = addr $high
    asm @multiply(%key, %low, 6364136223846793005, %high)
    %a = load i64 $low
    %b = load i64 $high
    %next = binary xor i64 %a, %b
    %after = binary add i64 %index, 1
    %more = cmp ult i64 %after, %count
    branch %more, ^step, ^done
  block ^done:
    return i64 %next
}
function @turned(%first : i64, %second : i64) -> i64 [no_inline=yes] {
  slot $one : i64
  slot $two : i64
  block ^entry:
    %one = addr $one
    %two = addr $two
    asm @exchange(%first, %one, %second, %two)
    %a = load i64 $one
    %b = load i64 $two
    %twice = binary shl i64 %b, 1
    %result = binary sub i64 %a, %twice
    return i64 %result
}
function @main() -> i64 {
  slot $values : obj<24x8>
  block ^entry:
    %first = addr $values
    store i64 7, %first
    %second = index i64 %first, 1
    store i64 -9, %second
    %third = index i64 %first, 2
    store i64 1234567890123, %third
    %count = load i64 $values
    %three = binary sub i64 %count, 4
    %folded = call i64 @fold(%first, %three)
    %turned = call i64 @turned(%count, 50)
    %difference = binary sub i64 %folded, -7185680957260599973
    %distance = binary sub i64 %turned, 36
    %result = binary or i64 %difference, %distance
    return i64 %result
}
