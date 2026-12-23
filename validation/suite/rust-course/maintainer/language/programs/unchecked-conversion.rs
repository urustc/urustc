// to_int_unchecked's bare conversion.
//# bin main
fn main() { let x = std::hint::black_box(2.5f64); println!("{} {}", unsafe { x.to_int_unchecked::<u8>() }, unsafe { (-x as f32).to_int_unchecked::<i64>() }); }
//# output
2 -2
