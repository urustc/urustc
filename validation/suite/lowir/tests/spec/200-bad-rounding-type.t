target wasm32 1

function @down(%x : i32) -> i32 {
  block ^entry:
    %y = unary floor i32 %x
    return i32 %y
}
