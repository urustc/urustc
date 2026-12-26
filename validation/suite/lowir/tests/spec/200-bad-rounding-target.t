# x86-64 has rounding instructions only since SSE4.1.
function @down(%x : f64) -> f64 {
  block ^entry:
    %y = unary floor f64 %x
    return f64 %y
}
