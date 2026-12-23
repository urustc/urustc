//! `Copy` and `Clone` of an associated type, given by a declaration's own
//! clauses, by the bound on the associated type, by a supertrait, and by
//! the bound of another projection.

trait Source {
    type Item;
    fn read(&self) -> Self::Item;
}

impl Source for u8 {
    type Item = u16;
    fn read(&self) -> u16 {
        u16::from(*self) + 100
    }
}

#[derive(Debug, Clone)]
struct Window<T: Clone> {
    seen: Vec<T>,
}

// The field's type needs `S::Item: Clone`, which each struct says its way.
#[derive(Debug, Clone)]
struct Clause<S>
where
    S: Source,
    S::Item: Clone,
{
    window: Option<Window<S::Item>>,
}

struct ItemBound<S: Source<Item: Clone>> {
    window: Window<S::Item>,
}

struct Equal<S: Source<Item = T>, T: Clone> {
    window: Window<S::Item>,
}

/// A supertrait's bound holds in every member.
trait Twice: Source<Item: Copy> {
    fn twice(&self) -> [Self::Item; 2] {
        let value = self.read();
        [value, value]
    }

    fn window<'a>(&'a self, more: &'a Self::Item) -> Window<Self::Item> {
        let first = *more;
        Window { seen: vec![first, *more, self.read()] }
    }
}

impl Twice for u8 {}

/// The function has a lifetime of its own.
fn last<'a, S>(window: &'a Window<S::Item>, other: &'a S::Item) -> (&'a S::Item, S::Item)
where
    S: Source,
    S::Item: Copy,
{
    let value = window.seen.last().copied().unwrap_or(*other);
    (other, value)
}

/// `I::IntoIter` yields `I::Item`: that is what must be `Clone`.
fn repeated<I>(items: I) -> Vec<I::Item>
where
    I: IntoIterator,
    I::Item: Clone,
{
    fn each_twice<J: Iterator>(items: J) -> Vec<J::Item>
    where
        J::Item: Clone,
    {
        items.flat_map(|item| [item.clone(), item]).collect()
    }
    each_twice(items.into_iter())
}

fn main() {
    let clause = Clause::<u8> { window: Some(Window { seen: vec![1, 2] }) };
    println!("{:?}", clause.clone());
    let bound = ItemBound::<u8> { window: Window { seen: vec![3] } };
    let equal = Equal::<u8, u16> { window: bound.window.clone() };
    println!("{:?} {:?}", bound.window, equal.window);

    println!("{:?} {:?}", 5u8.twice(), 6u8.window(&7));
    println!("{:?}", last::<u8>(&6u8.window(&7), &9));
    println!("{:?}", repeated(["a".to_string(), "b".to_string()]));
}
