# A tag and a value in one slot. The path of the empty option writes only the
# tag, so the value may be anything there, also the number that the other path
# writes.

function @use(%tag : i32, %value : i32) -> i32 [no_inline=yes, binding=internal] {
  block ^entry:
    branch %tag, ^some, ^none

  block ^some:
    return i32 %value

  block ^none:
    return i32 -1
}

function @one_value(%some : i1, %a : i32, %b : i32) -> i32 [no_inline=yes] {
  slot $option : obj<8x4>

  block ^entry:
    %sum = binary add i32 %a, %b
    branch %some, ^full, ^empty

  block ^full:
    store i32 1, $option
    %to = index u8 $option, 4
    store i32 %sum, %to
    jump ^join

  block ^empty:
    store i32 0, $option
    jump ^join

  block ^join:
    %tag = load i32 $option
    %from = index u8 $option, 4
    %value = load i32 %from
    %result = call i32 @use(%tag, %value)
    return i32 %result
}

# Two paths write the same number, and a third writes none.
function @twice_the_same(%which : i32, %a : i32) -> i32 [no_inline=yes] {
  slot $option : obj<8x4>

  block ^entry:
    %half = index u8 $option, 4
    switch %which, ^empty, 1:^first, 2:^second

  block ^first:
    store i32 1, $option
    store i32 %a, %half
    jump ^join

  block ^second:
    store i32 2, $option
    store i32 %a, %half
    jump ^join

  block ^empty:
    store i32 0, $option
    jump ^join

  block ^join:
    %tag = load i32 $option
    %value = load i32 %half
    %result = call i32 @use(%tag, %value)
    return i32 %result
}

# Here the paths write different numbers.
function @two_values(%which : i32, %a : i32, %b : i32) -> i32 [no_inline=yes] {
  slot $option : obj<8x4>

  block ^entry:
    %half = index u8 $option, 4
    switch %which, ^empty, 1:^first, 2:^second

  block ^first:
    store i32 1, $option
    store i32 %a, %half
    jump ^join

  block ^second:
    store i32 2, $option
    store i32 %b, %half
    jump ^join

  block ^empty:
    store i32 0, $option
    jump ^join

  block ^join:
    %tag = load i32 $option
    %value = load i32 %half
    %result = call i32 @use(%tag, %value)
    return i32 %result
}

global @calls : i32 [binding=internal] = zero

function @next() -> i32 [no_inline=yes, binding=internal] {
  block ^entry:
    %old = load i32 @calls
    %new = binary add i32 %old, 1
    store i32 %new, @calls
    return i32 %new
}

# The number is made on the path that writes it. It does not exist on the
# other path, and the call must not run there.
function @made_on_the_path(%some : i1) -> i32 [no_inline=yes] {
  slot $option : obj<8x4>

  block ^entry:
    %half = index u8 $option, 4
    branch %some, ^full, ^empty

  block ^full:
    store i32 1, $option
    %made = call i32 @next()
    store i32 %made, %half
    jump ^join

  block ^empty:
    store i32 0, $option
    jump ^join

  block ^join:
    %tag = load i32 $option
    %value = load i32 %half
    %result = call i32 @use(%tag, %value)
    return i32 %result
}

# Both paths write.
function @written_on_both(%some : i1, %a : i32) -> i32 [no_inline=yes] {
  slot $option : obj<8x4>

  block ^entry:
    %half = index u8 $option, 4
    branch %some, ^full, ^empty

  block ^full:
    store i32 1, $option
    store i32 %a, %half
    jump ^join

  block ^empty:
    store i32 2, $option
    store i32 0, %half
    jump ^join

  block ^join:
    %tag = load i32 $option
    %value = load i32 %half
    %result = call i32 @use(%tag, %value)
    return i32 %result
}

function @main() -> i32 [role=entry] {
  block ^entry:
    %r1 = call i32 @one_value(1, 40, 2)
    %c1 = cmp eq i32 %r1, 42
    branch %c1, ^b2, ^x1
  block ^b2:
    %r2 = call i32 @one_value(0, 40, 2)
    %c2 = cmp eq i32 %r2, -1
    branch %c2, ^b3, ^x2
  block ^b3:
    %r3 = call i32 @twice_the_same(2, 7)
    %r4 = call i32 @twice_the_same(1, 5)
    %r5 = call i32 @twice_the_same(3, 5)
    %s3 = binary add i32 %r3, %r4
    %s4 = binary add i32 %s3, %r5
    %c3 = cmp eq i32 %s4, 11
    branch %c3, ^b4, ^x3
  block ^b4:
    %r6 = call i32 @two_values(1, 100, 10)
    %r7 = call i32 @two_values(2, 100, 10)
    %r8 = call i32 @two_values(0, 100, 10)
    %s6 = binary sub i32 %r6, %r7
    %s7 = binary add i32 %s6, %r8
    %c4 = cmp eq i32 %s7, 89
    branch %c4, ^b5, ^x4
  block ^b5:
    %r9 = call i32 @made_on_the_path(0)
    %r10 = call i32 @made_on_the_path(1)
    %s9 = binary add i32 %r9, %r10
    %c5 = cmp eq i32 %s9, 0
    branch %c5, ^b6, ^x5
  block ^b6:
    %r11 = call i32 @written_on_both(1, 9)
    %r12 = call i32 @written_on_both(0, 9)
    %s11 = binary add i32 %r11, %r12
    %c6 = cmp eq i32 %s11, 9
    branch %c6, ^good, ^x6
  block ^good:
    return i32 0
  block ^x1:
    return i32 1
  block ^x2:
    return i32 2
  block ^x3:
    return i32 3
  block ^x4:
    return i32 4
  block ^x5:
    return i32 5
  block ^x6:
    return i32 6
}
