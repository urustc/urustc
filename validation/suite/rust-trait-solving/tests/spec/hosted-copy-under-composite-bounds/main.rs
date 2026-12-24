// A `Copy` impl may require something of a type built from its parameters.
// Whether a value is copied or moved depends on that requirement, not on the
// parameters themselves.
use std::marker::PhantomData;

struct Handle<T> {
    index: usize,
    of: PhantomData<T>,
}

// A shared reference is `Copy` whatever it points to, so every
// `Handle<T>` is.
impl<T: 'static> Clone for Handle<T>
where
    &'static T: Copy,
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: 'static> Copy for Handle<T> where &'static T: Copy {}

struct Window<T>(PhantomData<T>, u8);

// `[T; 2]` is `Copy` where `T` is.
impl<T> Clone for Window<T>
where
    [T; 2]: Copy,
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Window<T> where [T; 2]: Copy {}

fn twice<T: Copy>(window: Window<T>) -> u8 {
    let first = window;
    let second = window;
    first.1 + second.1
}

// Not every `Window<T>` is copied here: it moves once.
fn last<T>(window: Window<T>) -> u8 {
    let only = window;
    only.1
}

fn main() {
    let names: Handle<String> = Handle { index: 3, of: PhantomData };
    let again = names;
    println!("{} {}", names.index, again.index);

    println!("{}", twice(Window::<char>(PhantomData, 4)));
    println!("{}", last(Window::<String>(PhantomData, 5)));
}
