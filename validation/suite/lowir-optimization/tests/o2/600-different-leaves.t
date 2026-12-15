# Control. A difference in a leaf matters through both layers of callers.
function @c1(%n : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %v = binary add i32 %n, 3
    return i32 %v
}
function @c2(%n : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %v = binary add i32 %n, 5
    return i32 %v
}
function @b1(%n : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %v = call i32 @c1(%n)
    return i32 %v
}
function @b2(%n : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %v = call i32 @c2(%n)
    return i32 %v
}
function @a1(%n : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %v = call i32 @b1(%n)
    return i32 %v
}
function @a2(%n : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %v = call i32 @b2(%n)
    return i32 %v
}
function @root(%n : i32) -> i32 {
  block ^entry:
    %x = call i32 @a1(%n)
    %y = call i32 @a2(%n)
    %delta = binary sub i32 %y, %x
    return i32 %delta
}
