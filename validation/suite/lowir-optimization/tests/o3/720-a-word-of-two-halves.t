# Two 32-bit numbers travel in one word between functions. A loop that uses
# them one by one should not take the word apart and join it in every round.

# Gives the next number of a range as an option, in one word.
function @range_next(%range : ptr [object_bytes=8]) -> i64 [binding=internal, inline_hint=yes] {
  slot $self : ptr
  slot $full : obj<8x4>
  slot $option : obj<8x4>

  block ^entry:
    store ptr %range, $self
    %a = load ptr $self
    %at = load i32 %a
    %b = load ptr $self
    %place = index u8 %b, 4
    %end = load i32 %place
    %more = cmp lt i32 %at, %end
    branch %more, ^full, ^empty

  block ^full:
    %next = binary add i32 %at, 1
    %c = load ptr $self
    store i32 %next, %c
    store i32 1, $full
    %to = index u8 $full, 4
    store i32 %at, %to
    copyobj 8x4 $full, $option
    jump ^join

  block ^empty:
    store i32 0, $option
    jump ^join

  block ^join:
    %word = load i64 $option
    return i64 %word
}

# Adds up the numbers of a range. If a call throws, the sum is cleared.
function @fold(%given : i64) -> void [no_inline=yes] {
  slot $range : obj<8x4>
  slot $option : obj<8x4>

  block ^entry:
    store i64 %given, $range
    jump ^test

  block ^test:
    %self = addr $range
    eh_cleanup ^clean
    %word = call i64 @range_next(%self)
    store i64 %word, $option
    eh_end
    %tag = load i32 $option
    branch %tag, ^body, ^done

  block ^body:
    %from = index u8 $option, 4
    %at = load i32 %from
    eh_cleanup ^clean
    call void @add(@count, %at)
    eh_end
    jump ^test

  block ^done:
    return void

  block ^clean:
    store i32 0, @count
    eh_end
    resume
}

declare function @abort() -> void [return=noreturn]

function @add(%sum : ptr, %number : i32) -> void [no_inline=yes, binding=internal] {
  block ^entry:
    %old = load i32 %sum
    %twice = binary mul i32 %old, 2
    %new = binary add i32 %twice, %number
    store i32 %new, %sum
    %wrong = cmp eq i32 %number, -100
    branch %wrong, ^stop, ^good

  block ^stop:
    call void @abort()
    unreachable

  block ^good:
    return void
}

global @count : i32 [binding=internal] = zero

# Every round asks for the next number of the range. The answer is an option,
# empty where the number would be too large, and it comes as one word.
function @checked_steps(%rounds : i32) -> i32 [no_inline=yes] {
  slot $at : i32
  slot $option : obj<8x4>
  slot $answer : obj<8x4>

  block ^entry:
    store i32 0, $at
    jump ^test

  block ^test:
    %at = load i32 $at
    %more = cmp lt i32 %at, %rounds
    branch %more, ^body, ^done

  block ^body:
    %next = binary add i32 %at, 1
    %over = cmp lt i32 %next, %at
    branch %over, ^empty, ^full

  block ^full:
    store i32 1, $option
    %to = index u8 $option, 4
    store i32 %next, %to
    jump ^join

  block ^empty:
    store i32 0, $option
    jump ^join

  block ^join:
    %word = load i64 $option
    store i64 %word, $answer
    %from = index u8 $answer, 4
    %number = load i32 %from
    store i32 %number, $at
    %seen = convert sext i64 i32 %number
    %bit = binary and i64 %seen, 1
    %odd = convert trunc i32 i64 %bit
    call void @add(@count, %odd)
    jump ^test

  block ^done:
    %last = load i32 $at
    return i32 %last
}

# An option returned in one word. The number is the sum in either case: where
# the option is empty, nobody may look at it.
function @option(%a : i32, %b : i32) -> i64 [no_inline=yes] {
  slot $option : obj<8x4>

  block ^entry:
    %sum = binary add i32 %a, %b
    %none = cmp lt i32 %sum, 0
    branch %none, ^empty, ^full

  block ^full:
    store i32 1, $option
    %to = index u8 $option, 4
    store i32 %sum, %to
    jump ^join

  block ^empty:
    store i32 0, $option
    jump ^join

  block ^join:
    %word = load i64 $option
    return i64 %word
}

function @seen(%word : i64) -> i64 [no_inline=yes, binding=internal] {
  block ^entry:
    %high = binary ushr i64 %word, 32
    %sum = binary add i64 %high, %word
    %low = binary and i64 %sum, 65535
    return i64 %low
}

# Every round hands the whole word to a function, so it stays one word.
function @moved_whole(%start : i64, %rounds : i32) -> i64 [no_inline=yes] {
  slot $word : obj<8x4>

  block ^entry:
    store i64 %start, $word
    jump ^test

  block ^test:
    %left = phi i32 [^entry: %rounds, ^body: %less]
    %sum = phi i64 [^entry: 0, ^body: %new]
    branch %left, ^body, ^done

  block ^body:
    %low = load i32 $word
    %next = binary add i32 %low, 1
    store i32 %next, $word
    %word = load i64 $word
    %part = call i64 @seen(%word)
    %new = binary add i64 %sum, %part
    %less = binary sub i32 %left, 1
    jump ^test

  block ^done:
    return i64 %sum
}

# The end of this word is two numbers of 16 bits. Two halves would not hold
# them, and every byte has to stay what it was.
function @smaller_piece(%start : i64, %rounds : i32) -> i64 [no_inline=yes] {
  slot $word : obj<8x4>

  block ^entry:
    store i64 %start, $word
    jump ^test

  block ^test:
    %left = phi i32 [^entry: %rounds, ^body: %less]
    branch %left, ^body, ^done

  block ^body:
    %low = load i32 $word
    %next = binary add i32 %low, 1
    store i32 %next, $word
    %place = index u8 $word, 6
    %piece = load u16 %place
    %more = binary add u16 %piece, 1
    store u16 %more, %place
    %less = binary sub i32 %left, 1
    jump ^test

  block ^done:
    %word = load i64 $word
    return i64 %word
}

function @main() -> i32 [role=entry] {
  block ^entry:
    call void @fold(21474836480)
    %r1 = load i32 @count
    %c1 = cmp eq i32 %r1, 26
    branch %c1, ^b2, ^x1
  block ^b2:
    %r2 = call i32 @checked_steps(-5)
    %c2 = cmp eq i32 %r2, 0
    branch %c2, ^b3, ^x2
  block ^b3:
    %r3 = call i32 @checked_steps(100)
    %c3 = cmp eq i32 %r3, 100
    branch %c3, ^b4, ^x3
  block ^b4:
    %r4 = call i64 @option(40, 2)
    %c4 = cmp eq i64 %r4, 180388626433
    branch %c4, ^b5, ^x4
  block ^b5:
    %r5 = call i64 @option(-40, 2)
    %tag = convert trunc i32 i64 %r5
    branch %tag, ^x5, ^b6
  block ^b6:
    %r6 = call i64 @moved_whole(12884901889, 3)
    %c6 = cmp eq i64 %r6, 18
    branch %c6, ^b7, ^x6
  block ^b7:
    %r7 = call i64 @smaller_piece(281474976710657, 2)
    %c7 = cmp eq i64 %r7, 844424930131971
    branch %c7, ^good, ^x7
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
  block ^x7:
    return i32 7
}
