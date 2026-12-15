# Two copies of the same mutually recursive pair can share one pair.
# The two base cases within a pair still have different values.
function @f1(%n : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %done = cmp eq i32 %n, 0
    branch %done, ^stop, ^go
  block ^stop:
    return i32 7
  block ^go:
    %next = binary sub i32 %n, 1
    %v = call i32 @g1(%next)
    return i32 %v
}
function @g1(%n : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %done = cmp eq i32 %n, 0
    branch %done, ^stop, ^go
  block ^stop:
    return i32 9
  block ^go:
    %next = binary sub i32 %n, 1
    %v = call i32 @f1(%next)
    return i32 %v
}
function @f2(%n : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %done = cmp eq i32 %n, 0
    branch %done, ^stop, ^go
  block ^stop:
    return i32 7
  block ^go:
    %next = binary sub i32 %n, 1
    %v = call i32 @g2(%next)
    return i32 %v
}
function @g2(%n : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %done = cmp eq i32 %n, 0
    branch %done, ^stop, ^go
  block ^stop:
    return i32 9
  block ^go:
    %next = binary sub i32 %n, 1
    %v = call i32 @f2(%next)
    return i32 %v
}
function @root(%n : i32) -> i32 {
  block ^entry:
    %x = call i32 @f1(%n)
    %next = binary add i32 %n, 1
    %y = call i32 @f2(%next)
    %twice = binary mul i32 %x, 2
    %result = binary add i32 %twice, %y
    return i32 %result
}
