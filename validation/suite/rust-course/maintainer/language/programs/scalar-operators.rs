//# bin main
// Operands only the operator relates end as numbers: the builtin operator,
// in a const fn as anywhere.
trait Unit<O> {
    const V: O;
}
#[derive(Clone, Copy)]
struct Minute;
impl Unit<i16> for Minute {
    const V: i16 = 60;
}
impl Unit<u8> for Minute {
    const V: u8 = 60;
}
const fn per<O>(u: impl Unit<O> + Copy) -> O {
    const fn read<U: Unit<O> + Copy, O>(_: U) -> O {
        U::V
    }
    read(u)
}
const fn under(v: i16) -> bool {
    let max = per(Minute);
    v < max
}
const fn same(v: u8) -> bool {
    let max = per(Minute);
    v == max
}
fn main() {
    const U: (bool, bool) = (under(59), under(60));
    let eq = |a, b| a == b;
    println!("{:?} {} {} {}", U, same(60), same(1), eq(3u8, 3));
}
//# output
(true, false) true false true
