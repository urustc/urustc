//! A default names a structure declared later, with its lifetimes.
struct Parser<'a, I = Input<'a>, const N: usize = 2> {
    input: &'a I,
}

struct Input<'a, T: 'a = u8> {
    items: &'a [T],
}

impl<'a> Parser<'a> {
    fn first(&self) -> (&'a [u8], usize) {
        (self.input.items, 0)
    }
}

impl<'a, T, const N: usize> Parser<'a, Input<'a, T>, N> {
    fn rest(&self) -> &'a [T] {
        &self.input.items[N..]
    }
}

fn main() {
    let input = Input { items: &[1u8, 2, 3] };
    let parser: Parser<'_> = Parser { input: &input };
    println!("{:?} {:?}", parser.first(), parser.rest());
    let words = Input { items: &["a", "b"] };
    println!("{:?}", Parser::<'_, _, 1> { input: &words }.rest());
}
