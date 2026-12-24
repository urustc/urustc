// A `const fn` may drop a value only when no instance of its type can need a
// destructor. That is decided from the fields, however deeply they nest.
use std::marker::PhantomData;

/// Names a type without holding a value of it. An empty array holds none
/// either.
struct Tag<T> {
    name: PhantomData<T>,
    none: [T; 0],
}

impl<T> Tag<T> {
    const NEW: Self = Tag { name: PhantomData, none: [] };
}

/// Defines each struct as a wrapper of the one before it.
macro_rules! nest {
    ($inner:ident) => {
        type Outermost<T> = $inner<T>;
    };
    ($inner:ident $outer:ident $($rest:ident)*) => {
        struct $outer<T>($inner<T>);
        impl<T> $outer<T> {
            const NEW: Self = $outer($inner::NEW);
        }
        nest!($outer $($rest)*);
    };
}

nest!(Tag
    Layer1 Layer2 Layer3 Layer4 Layer5 Layer6 Layer7 Layer8
    Layer9 Layer10 Layer11 Layer12 Layer13 Layer14 Layer15 Layer16
    Layer17 Layer18 Layer19 Layer20 Layer21 Layer22 Layer23 Layer24
    Layer25 Layer26 Layer27 Layer28 Layer29 Layer30 Layer31 Layer32
    Layer33 Layer34 Layer35 Layer36 Layer37 Layer38 Layer39 Layer40
);

/// Drops its first parameter here, at compile time.
const fn second<T, V: Copy>(_first: T1<T>, second: V) -> V {
    second
}
type T1<T> = (Outermost<T>, Option<Tag<T>>);

struct Loud;
impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped");
    }
}

const FROM_STRING: u8 = second::<String, u8>((Outermost::NEW, None), 7);
const FROM_LOUD: u8 = second::<Loud, u8>((Outermost::NEW, Some(Tag::NEW)), 8);

fn main() {
    println!("{FROM_STRING} {FROM_LOUD}");
    let tag = Tag::<Loud>::NEW;
    println!("{} {}", tag.none.len(), size_of_val(&tag.name));
}
