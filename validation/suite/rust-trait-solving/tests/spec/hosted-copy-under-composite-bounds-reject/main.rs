// `Window<String>` is not `Copy`, because `[String; 2]` is not.
use std::marker::PhantomData;

struct Window<T>(PhantomData<T>, u8);

impl<T> Clone for Window<T>
where
    [T; 2]: Copy,
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Window<T> where [T; 2]: Copy {}

fn main() {
    let window = Window::<String>(PhantomData, 4);
    let first = window;
    let second = window;
    println!("{}", first.1 + second.1);
}
