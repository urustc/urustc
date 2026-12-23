use units::Unit as Measure;

fn describe<T: Measure>() -> (&'static str, usize) {
    (T::NAME, <T as units::Unit>::WIDTH)
}

fn main() {
    let byte: u8 = units::Unit::ZERO;
    let pair: (u16, bool) = Measure::ZERO;
    println!("{byte} {pair:?} {:?} {:?}", describe::<u8>(), describe::<(u16, bool)>());
}
