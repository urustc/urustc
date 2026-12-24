//! Opaque types as the elements of arrays, in the results of functions and
//! of trait methods.

use std::fmt::Debug;

fn pair(first: u8) -> [impl Debug + Copy; 2] {
    [Some(first), None]
}

/// Every element has the one hidden type.
fn filled<T: Copy + Debug, const N: usize>(value: T) -> Option<[impl Debug; N]> {
    (N > 0).then_some([(value, N); N])
}

fn borrowed<'a>(text: &'a str) -> [impl AsRef<str> + 'a; 1] {
    [text]
}

trait Shape {
    fn corners<const N: usize>(&self) -> [impl Debug; N];

    fn size(&self) -> [impl Debug; 2] {
        [1, 1]
    }

    fn name(&self) -> &[impl Debug];
}

struct Square(u32);

impl Shape for Square {
    fn corners<const N: usize>(&self) -> [impl Debug; N] {
        [(0, self.0); N]
    }

    // An implementation may name the type.
    fn size(&self) -> [u32; 2] {
        [self.0; 2]
    }

    fn name(&self) -> &[impl Debug] {
        &["square"]
    }
}

struct Dot;

impl Shape for Dot {
    fn corners<const N: usize>(&self) -> [impl Debug; N] {
        [(); N]
    }

    fn name(&self) -> &[impl Debug] {
        &['.']
    }
}

fn describe(shape: &impl Shape) {
    println!(
        "{:?} {:?} {:?}",
        shape.name(),
        shape.corners::<2>(),
        shape.size()
    );
}

fn main() {
    let [first, second] = pair(7);
    println!("{first:?} {second:?} {:?}", [first; 2]);
    println!("{:?} {:?}", filled::<_, 2>('a'), filled::<_, 0>('b'));
    println!("{}", borrowed("text")[0].as_ref());
    describe(&Square(4));
    describe(&Dot);
}
