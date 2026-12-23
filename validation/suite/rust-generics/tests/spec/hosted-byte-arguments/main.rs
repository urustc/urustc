// Byte literals as const arguments.

struct Tag<const LETTER: u8>;

impl<const LETTER: u8> Tag<LETTER> {
    fn letter(&self) -> u8 {
        LETTER
    }
}
impl Tag<b'x'> {
    fn special(&self) -> &'static str {
        "x is special"
    }
}

trait Named<const LETTER: u8> {
    fn name(&self) -> char {
        LETTER as char
    }
}
impl Named<b'\n'> for u8 {}
impl Named<{ b'c' }> for u16 {}

fn next<const LETTER: u8>() -> u8 {
    LETTER + 1
}

fn main() {
    let tag: Tag<b'a'> = Tag::<97>;
    println!("{} {}", tag.letter(), Tag::<120>.special());
    println!("{:?} {:?}", 1u8.name(), 1u16.name());
    println!("{} {}", next::<b'y'>(), next::<b'\xfe'>());
}
