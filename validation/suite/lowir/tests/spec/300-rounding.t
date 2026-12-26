target aarch64 1

function @singles(%x : f32) -> f32 {
  block ^entry:
    %down = unary floor f32 %x
    %up = unary ceil f32 %down
    return f32 %up
}

function @doubles(%x : f64) -> f64 {
  block ^entry:
    %inward = unary ftrunc f64 %x
    %even = unary nearest f64 %inward
    return f64 %even
}
