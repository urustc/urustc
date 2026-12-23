// An alias whose target names an associated type, as the prefix of a trait
// member's path.

use std::marker::PhantomData;

trait Width: Copy {
    const BYTES: usize;
}
#[derive(Clone, Copy)]
struct W2;
#[derive(Clone, Copy)]
struct W4;
impl Width for W2 {
    const BYTES: usize = 2;
}
impl Width for W4 {
    const BYTES: usize = 4;
}

trait Twice {
    type Output;
}
impl Twice for W2 {
    type Output = W4;
}

struct Bytes<W: Width> {
    data: Vec<u8>,
    width: PhantomData<W>,
}

impl<W: Width> Default for Bytes<W> {
    fn default() -> Self {
        Bytes { data: vec![0; W::BYTES], width: PhantomData }
    }
}

trait Filled {
    const LAST: usize;
    fn filled(value: u8) -> Self;
}
impl<W: Width> Filled for Bytes<W> {
    const LAST: usize = W::BYTES - 1;
    fn filled(value: u8) -> Self {
        Bytes { data: vec![value; W::BYTES], width: PhantomData }
    }
}

type Saved<T> = Bytes<<T as Save>::Size>;

trait Save: Sized {
    type Size: Width;
    fn save(&self) -> Saved<Self>;
}

impl Save for u16 {
    type Size = W2;
    fn save(&self) -> Saved<Self> {
        let mut saved = Saved::<Self>::default();
        saved.data.copy_from_slice(&self.to_le_bytes());
        saved
    }
}

impl Save for (u16, u16) {
    type Size = <<u16 as Save>::Size as Twice>::Output;
    fn save(&self) -> Saved<Self> {
        let mut saved = Saved::<Self>::filled(self.0 as u8);
        saved.data[Saved::<Self>::LAST] = self.1 as u8;
        saved
    }
}

fn main() {
    println!("{:?} {:?}", 0x0102u16.save().data, (7u16, 9u16).save().data);
    let make: fn() -> Saved<u16> = Saved::<u16>::default;
    println!("{:?} {:?}", make().data, Bytes::<<u16 as Save>::Size>::filled(1).data);
}
