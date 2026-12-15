# Two local helpers add one each. Share their body and keep both increments.
function @first(%a : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^start:
    %v = binary add i32 %a, 1
    return i32 %v
}
function @second(%b : i32) -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    %w = binary add i32 %b, 1
    return i32 %w
}
function @root(%n : i32) -> i32 {
  block ^entry:
    %x = call i32 @first(%n)
    %y = call i32 @second(%x)
    return i32 %y
}
