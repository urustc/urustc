//! Array lengths that C string constants decide.
use std::ffi::CStr;

const NAME: &CStr = c"urn";
const LIST: [&CStr; 2] = [c"a", c"b\xffcd"];

struct Named<const N: usize>([u8; N]);

impl Named<{ NAME.count_bytes() }> {
    fn size(&self) -> usize {
        self.0.len()
    }
}

fn lengths() -> ([u8; LIST.len()], [u8; LIST[1].count_bytes() + 1]) {
    ([1; 2], [2; 5])
}

fn main() {
    println!("{:?} {}", lengths(), Named([0; 3]).size());
}
