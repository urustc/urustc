//! A union's field may be an associated type that the union's own bounds
//! make `Copy`: nothing of it is ever dropped.

trait Register {
    type Word;
}

struct Status;

impl Register for Status {
    type Word = u32;
}

union Raw<R>
where
    R: Register,
    R::Word: Copy,
{
    word: R::Word,
    bytes: [u8; 4],
}

union Pair<R: Register<Word: Copy>> {
    words: (R::Word, R::Word),
    first: [u8; 4],
}

fn main() {
    let raw = Raw::<Status> { word: 0x0403_0201 };
    println!("{:?}", unsafe { raw.bytes });
    let pair = Pair::<Status> { words: (7, 8) };
    println!("{:?} {:?}", unsafe { pair.first }, unsafe { pair.words.1 });
}
