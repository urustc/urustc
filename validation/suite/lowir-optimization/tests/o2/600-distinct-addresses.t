# Control. Equal results do not make two observable addresses interchangeable.
global @left_address : ptr = addr @left
global @right_address : ptr = addr @right
function @left() -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    return i32 7
}
function @right() -> i32 [binding=internal, no_inline=yes] {
  block ^entry:
    return i32 7
}
