//! A comparison borrows its operands. A temporary operand is destroyed at
//! the end of the statement, also when it is made by a method that borrows
//! a constant.

#[derive(PartialEq, PartialOrd)]
struct Tag(i32);

impl Drop for Tag {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

trait Name {
    fn tag(&self) -> Tag;
}

impl Name for i32 {
    fn tag(&self) -> Tag {
        Tag(*self)
    }
}

#[derive(Clone, Copy)]
struct Pair(i32, i32);

impl Pair {
    fn sum(&self) -> Tag {
        Tag(self.0 + self.1)
    }

    fn second(&'static self) -> &'static i32 {
        &self.1
    }
}

const PAIR: Pair = Pair(3, 4);

fn main() {
    let seven = Tag(7);
    println!("{}", seven == 7.tag());
    println!("{}", 8.tag() == seven);
    println!("{}", seven != PAIR.sum());
    println!("{}", 1.tag() < 2.tag());
    println!("{}", seven > (Pair(5, 1).sum()));
    println!("{}", Some(PAIR.second()) == Some(4).as_ref());
    println!("{}", &4 == PAIR.second());
    println!("end");
}
