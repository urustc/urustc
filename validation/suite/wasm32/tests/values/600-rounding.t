target wasm32 1

# Each operation is one instruction. @wide and @single combine the four results
# so that a wrong direction changes the sum. Halves go to the even neighbor.
function @wide(%x : f64) -> f64 [no_inline=yes] {
  block ^entry:
    %down = unary floor f64 %x
    %up = unary ceil f64 %x
    %inward = unary ftrunc f64 %x
    %even = unary nearest f64 %x
    %a = binary mul f64 %up, 10.0
    %b = binary mul f64 %inward, 100.0
    %c = binary mul f64 %even, 1000.0
    %ab = binary add f64 %a, %b
    %abc = binary add f64 %ab, %c
    %sum = binary add f64 %abc, %down
    return f64 %sum
}

function @single(%x : f32) -> f32 [no_inline=yes] {
  block ^entry:
    %down = unary floor f32 %x
    %up = unary ceil f32 %x
    %inward = unary ftrunc f32 %x
    %even = unary nearest f32 %x
    %a = binary mul f32 %up, 10.0f
    %b = binary mul f32 %inward, 100.0f
    %c = binary mul f32 %even, 1000.0f
    %ab = binary add f32 %a, %b
    %abc = binary add f32 %ab, %c
    %sum = binary add f32 %abc, %down
    return f32 %sum
}

# The optimizer knows these results: -0.5 rounds up to a zero with its sign.
function @constant() -> i64 {
  slot $zero : f64
  block ^entry:
    %zero = unary ceil f64 -0.5
    store f64 %zero, $zero
    %bits = load i64 $zero
    return i64 %bits
}
