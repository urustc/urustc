target wasm32 1

# A structure with one f16 passes as that member does: its bits in an i32.
function @same(%value : obj<2x2> [shape=f16x1]) -> obj<2x2> [result_shape=f16x1] {
  block ^entry:
    return obj<2x2> %value
}

function @observe() -> i32 {
  slot $half : obj<2x2>
  slot $back : obj<2x2>
  block ^entry:
    store u16 50432, $half
    %value = load obj<2x2> $half
    %result = call obj<2x2> @same(%value)
    store obj<2x2> %result, $back
    %bits = load u16 $back
    %answer = convert zext i32 u16 %bits
    return i32 %answer
}
