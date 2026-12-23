// The value of a union's field is not promoted: the array is a temporary that
// ends with the call.

#[derive(Clone, Copy)]
union Word {
    byte: u8,
    signed: i8,
}

const WORD: Word = Word { byte: 1 };

const fn keep(bytes: &'static [u8]) -> &'static [u8] {
    bytes
}

static KEPT: &[u8] = keep(&[unsafe { WORD.byte }]);

fn main() {
    println!("{}", KEPT[0]);
}
