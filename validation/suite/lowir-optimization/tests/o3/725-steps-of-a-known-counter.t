# The counter of each loop starts at a constant, and its next value is
# constant arithmetic on the last one. So the number of rounds is known,
# though no step is an addition.

# %x to the power of 10, by the bits of the exponent: 1010.
function @tenth_power(%x : f64) -> f64 [no_inline=yes] {
  block ^entry:
    jump ^test

  block ^test:
    %square = phi f64 [^entry: %x, ^next: %square_next]
    %product = phi f64 [^entry: 1.0, ^next: %product_next]
    %bits = phi u32 [^entry: 10, ^next: %bits_next]
    %one = binary and u32 %bits, 1
    branch %one, ^times, ^after

  block ^times:
    %larger = binary mul f64 %product, %square
    jump ^after

  block ^after:
    %product_next = phi f64 [^test: %product, ^times: %larger]
    %bits_next = binary ushr u32 %bits, 1
    branch %bits_next, ^next, ^done

  block ^next:
    %square_next = binary mul f64 %square, %square
    jump ^test

  block ^done:
    return f64 %product_next
}

# The digits of 4096, the last one first.
function @digits(%to : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^round

  block ^round:
    %number = phi i64 [^entry: 4096, ^round: %rest]
    %at = phi i64 [^entry: 0, ^round: %at_next]
    %digit = binary umod i64 %number, 10
    %place = index i64 %to, %at
    store i64 %digit, %place
    %rest = binary udiv i64 %number, 10
    %at_next = binary add i64 %at, 1
    %more = cmp ne i64 %rest, 0
    branch %more, ^round, ^done

  block ^done:
    return i64 %at_next
}

# The counter doubles in 8 bits: 3, 6, 12, 24, 48, 96, 192, 128 and 0.
function @doubled(%values : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^test

  block ^test:
    %step = phi u8 [^entry: 3, ^round: %step_next]
    %at = phi i64 [^entry: 0, ^round: %at_next]
    %sum = phi i64 [^entry: 0, ^round: %sum_next]
    %more = cmp ne u8 %step, 0
    branch %more, ^round, ^done

  block ^round:
    %place = index i64 %values, %at
    %value = load i64 %place
    %wide = convert zext i64 u8 %step
    %part = binary mul i64 %value, %wide
    %sum_next = binary add i64 %sum, %part
    %step_next = binary mul u8 %step, 2
    %at_next = binary add i64 %at, 1
    jump ^test

  block ^done:
    return i64 %sum
}

# The loop also ends at a zero, and then gives the counter of that round.
function @until_zero(%values : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^test

  block ^test:
    %width = phi i64 [^entry: 5, ^next: %width_next]
    %place = index i64 %values, %width
    %value = load i64 %place
    %some = cmp ne i64 %value, 0
    branch %some, ^after, ^found

  block ^after:
    %last = cmp le i64 %width, 1
    branch %last, ^none, ^next

  block ^next:
    %width_next = binary shr i64 %width, 1
    jump ^test

  block ^found:
    return i64 %width

  block ^none:
    return i64 -1
}

# The counter goes 1, 2, 4, 1, 2, 4 and never gives the loop its end.
function @around(%values : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^test

  block ^test:
    %turn = phi i64 [^entry: 1, ^round: %turn_next]
    %at = phi i64 [^entry: 0, ^round: %at_next]
    %sum = phi i64 [^entry: 0, ^round: %sum_next]
    %ends = cmp eq i64 %turn, 0
    branch %ends, ^done, ^look

  block ^look:
    %place = index i64 %values, %at
    %value = load i64 %place
    %zero = cmp eq i64 %value, 0
    branch %zero, ^done, ^round

  block ^round:
    %part = binary mul i64 %value, %turn
    %sum_next = binary add i64 %sum, %part
    %twice = binary mul i64 %turn, 2
    %turn_next = binary umod i64 %twice, 7
    %at_next = binary add i64 %at, 1
    jump ^test

  block ^done:
    return i64 %sum
}

# %start decides how often the number can be halved.
function @halvings(%start : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^test

  block ^test:
    %rest = phi i64 [^entry: %start, ^round: %half]
    %count = phi i64 [^entry: 0, ^round: %count_next]
    %more = cmp ugt i64 %rest, 1
    branch %more, ^round, ^done

  block ^round:
    %half = binary ushr i64 %rest, 1
    %count_next = binary add i64 %count, 1
    jump ^test

  block ^done:
    return i64 %count
}

global @room : obj<32x8> [binding=internal] = {
  zero 32
}

global @values : obj<64x8> [binding=internal] = {
  i64 1
  i64 2
  i64 0
  i64 4
  i64 5
  i64 6
  i64 7
  i64 8
}

global @ones : obj<64x8> [binding=internal] = {
  i64 1
  i64 1
  i64 1
  i64 1
  i64 1
  i64 1
  i64 1
  i64 1
}

global @five : obj<48x8> [binding=internal] = {
  i64 1
  i64 1
  i64 1
  i64 1
  i64 1
  i64 0
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %room = addr @room
    %values = addr @values
    %ones = addr @ones
    %five = addr @five
    %power = call f64 @tenth_power(-2.0)
    %count = call i64 @digits(%room)
    %first = load i64 %room
    %last_at = index i64 %room, 3
    %last = load i64 %last_at
    %sum = call i64 @doubled(%ones)
    %weighted = call i64 @doubled(%values)
    %found = call i64 @until_zero(%values)
    %none = call i64 @until_zero(%ones)
    %around = call i64 @around(%five)
    %halved = call i64 @halvings(1000)
    %a0 = cmp eq f64 %power, 1024.0
    %a1 = cmp eq i64 %count, 4
    %a2 = cmp eq i64 %first, 6
    %a3 = cmp eq i64 %last, 4
    %a4 = cmp eq i64 %sum, 509
    %a5 = cmp eq i64 %weighted, 3295
    %a6 = cmp eq i64 %found, 2
    %a7 = cmp eq i64 %none, -1
    %a8 = cmp eq i64 %around, 10
    %a9 = cmp eq i64 %halved, 9
    %b0 = binary and i1 %a0, %a1
    %b1 = binary and i1 %a2, %a3
    %b2 = binary and i1 %a4, %a5
    %b3 = binary and i1 %a6, %a7
    %b4 = binary and i1 %a8, %a9
    %c0 = binary and i1 %b0, %b1
    %c1 = binary and i1 %b2, %b3
    %d0 = binary and i1 %c0, %c1
    %good = binary and i1 %d0, %b4
    branch %good, ^good, ^bad

  block ^good:
    return i32 0

  block ^bad:
    return i32 1
}
