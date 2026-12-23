// Const parameters whose type is an alias of another crate.

type Raw = std::ffi::c_uint;
type Code = Raw;

struct Op<const CODE: Code>;

impl<const CODE: Code> Op<CODE> {
    fn code(&self) -> Code {
        CODE
    }
}

enum Level<const LOW: std::ffi::c_int> {
    Low,
    Value(i32),
}

impl<const LOW: std::ffi::c_int> Level<LOW> {
    fn get(&self) -> i32 {
        match self {
            Level::Low => LOW,
            Level::Value(value) => *value,
        }
    }
}

trait Tagged<const TAG: std::ffi::c_uchar> {
    fn tag(&self) -> u8 {
        TAG
    }
}
impl Tagged<b'x'> for Op<7> {}

fn twice<const N: std::ffi::c_ulong>() -> u64 {
    N * 2
}

fn main() {
    println!("{} {}", Op::<7>.code(), Op::<7>.tag() as char);
    println!("{} {}", Level::<-3>::Low.get(), Level::<-3>::Value(4).get());
    println!("{}", twice::<9>());
}
