//! An implementation's header may name an associated type that a bound's
//! supertrait declares, although both traits follow it in the source.
use std::fmt::Debug;

struct Both<B, C>(B, C);

impl<B, C> Callback<B::Item> for Both<B, C>
where
    B: Indexed,
    C: Callback<B::Item>,
{
    type Output = (usize, C::Output);
    fn call(self, item: B::Item) -> Self::Output {
        (self.0.len(), self.1.call(item))
    }
}

// Two supertraits up, through one with an argument.
impl<B: Named> Holds<B::Item> for Vec<B> {
    fn find(&self, wanted: &B::Item) -> Option<usize> {
        self.iter().position(|b| b.get() == *wanted)
    }
}

trait Holds<T> {
    fn find(&self, wanted: &T) -> Option<usize>;
}

trait Named: Tagged<u8> {}

trait Tagged<T>: Indexed {
    fn tag(&self) -> T;
}

trait Indexed: Source {
    fn len(&self) -> usize;
}

trait Source {
    type Item: PartialEq;
    fn get(&self) -> Self::Item;
}

trait Callback<T> {
    type Output;
    fn call(self, item: T) -> Self::Output;
}

struct Print;

impl<T: Debug> Callback<T> for Print {
    type Output = String;
    fn call(self, item: T) -> String {
        format!("{item:?}")
    }
}

struct Word(&'static str);

impl Source for Word {
    type Item = char;
    fn get(&self) -> char {
        self.0.chars().next().unwrap()
    }
}

impl Indexed for Word {
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl Tagged<u8> for Word {
    fn tag(&self) -> u8 {
        1
    }
}

impl Named for Word {}

/// The same inside a body, whose implementation precedes its own trait.
fn count<S: Indexed>(source: S) -> usize {
    return Wrapped(source).twice();

    struct Wrapped<S>(S);

    impl<S: Indexed> Twice<S::Item> for Wrapped<S> {
        fn twice(&self) -> usize {
            2 * self.0.len()
        }
    }

    trait Twice<T> {
        fn twice(&self) -> usize;
    }
}

fn main() {
    println!("{:?}", Both(Word("abc"), Print).call('z'));
    let words = vec![Word("north"), Word("south")];
    println!("{:?} {:?} {}", words.find(&'s'), words.find(&'x'), words[0].tag());
    println!("{}", count(Word("four")));
}
