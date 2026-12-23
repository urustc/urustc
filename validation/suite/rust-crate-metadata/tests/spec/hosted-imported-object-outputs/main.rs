// An object of another crate's trait knows the associated types that the
// trait's supertraits fix, so its type does not write them again.
use streams::{Ends, Numbers, Offset, Read, Rule, Store, Views};

// A supertrait of this crate's own trait may be the other crate's.
trait Limit: Rule {}
impl<F: Rule> Limit for F {}

fn first_plus_one(numbers: &mut dyn Numbers) -> u32 {
    numbers.next().map_or(0, |number| number + 1)
}

fn longest<'a>(views: &mut dyn Views<'a, String>) -> &'a str {
    views.max_by_key(|text| text.len()).map_or("", |text| text)
}

fn main() {
    let mut numbers = [4, 5, 6].into_iter();
    println!("{} {}", first_plus_one(&mut numbers), numbers.len());

    let mut ends: Box<dyn Ends> = Box::new(vec![1, 2, 3].into_iter());
    println!("{:?} {:?}", ends.next_back(), ends.next());
    let plain: Box<dyn DoubleEndedIterator<Item = u32>> = ends;
    println!("{:?}", plain.rev().collect::<Vec<_>>());

    let store: Box<dyn Store> = Box::new(Offset(7));
    let small: u16 = store.read(1u8);
    let large: u32 = store.read(2u16);
    println!("{small} {large} {}", store.sum());

    let texts = vec![String::from("ab"), String::from("abcd")];
    println!("{}", longest(&mut texts.iter()));

    let rule: Box<dyn Rule> = Box::new(|value| *value > 3);
    let limit: &dyn Limit = &|value: &u32| *value > 5;
    println!("{} {}", rule(&4), limit(&4));
}
