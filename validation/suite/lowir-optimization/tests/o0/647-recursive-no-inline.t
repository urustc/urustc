# The cold path still needs a prediction. Expanding recursive calls into
# this function would violate no_inline even in the last inlining pass.
function @report(%n : u32) -> u32 [no_inline=yes, cold=yes] {
  block ^entry:
    %value = binary sub u32 0, %n
    return u32 %value
}

function @fib(%n : u32) -> u32 [no_inline=yes] {
  block ^entry:
    %bad = cmp ugt u32 %n, 30
    branch %bad, ^reject, ^valid
  block ^reject:
    %error = call u32 @report(%n)
    return u32 %error
  block ^valid:
    %small = cmp ult u32 %n, 2
    branch %small, ^base, ^sum
  block ^base:
    return u32 %n
  block ^sum:
    %one = binary sub u32 %n, 1
    %two = binary sub u32 %n, 2
    %a = call u32 @fib(%one)
    %b = call u32 @fib(%two)
    %r = binary add u32 %a, %b
    return u32 %r
}

function @main() -> i32 {
  block ^entry:
    %result = call u32 @fib(10)
    %error = call u32 @fib(31)
    %bad = binary add u32 %error, 31
    %x = binary xor u32 %result, 55
    %status = binary or u32 %x, %bad
    %exit = copy i32 %status
    return i32 %exit
}
