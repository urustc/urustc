//! An associated type declared `?Sized` may be unsized. A declaration that
//! needs its size can state it, take it from a bound or a supertrait, or name
//! an implementation that gives a sized type.

use std::fmt::Debug;

trait Source {
    type Data: ?Sized;

    fn data(&self) -> &Self::Data;
}

struct Word(u32);

impl Source for Word {
    type Data = u32;

    fn data(&self) -> &u32 {
        &self.0
    }
}

struct Text(&'static str);

impl Source for Text {
    type Data = str;

    fn data(&self) -> &str {
        self.0
    }
}

/// Stated by a clause, for a field that is not the last and an argument.
struct Cached<S: Source>
where
    S::Data: Sized,
{
    now: S::Data,
    before: Option<S::Data>,
}

/// Stated in the bound itself.
enum Reply<S: Source<Data: Sized>> {
    Value(S::Data, u8),
    Nothing,
}

/// `Copy` and `Clone` types are sized.
struct History<S: Source>([S::Data; 2])
where
    S::Data: Copy;

/// The impl for `Wrapped` says what the member is: its parameter `T`.
struct Wrapped<T, U: ?Sized>(T, U);

struct First;

trait Field<Name> {
    type Type: ?Sized;
}

impl<T, U: ?Sized> Field<First> for Wrapped<T, U> {
    type Type = T;
}

struct Second;

impl<T, U: ?Sized> Field<Second> for Wrapped<T, U> {
    type Type = U;
}

struct Slot<T, U: ?Sized>(Option<<Wrapped<T, U> as Field<First>>::Type>, Box<Wrapped<T, U>>);

#[cfg(unsized_member)]
struct Last<T, U: ?Sized>(Option<<Wrapped<T, U> as Field<Second>>::Type>);

/// A supertrait's bound holds wherever the trait does.
trait Number: Source<Data: Sized + Copy> {
    fn twice(&self) -> [Self::Data; 2] {
        [*self.data(); 2]
    }
}

impl Number for Word {}

fn pair_of<N: Number>(number: &N) -> (N::Data, Option<N::Data>) {
    let [first, second] = number.twice();
    (first, Some(second))
}

fn remember<S: Source>(source: &S) -> Cached<S>
where
    S::Data: Clone,
{
    Cached { now: source.data().clone(), before: None }
}

/// A clause of this kind is owed by each use.
fn show<S: Source>(source: &S) -> usize
where
    S::Data: Sized,
{
    size_of_val(source.data())
}

fn reply<S: Source<Data: Copy>>(source: Option<&S>) -> Reply<S> {
    source.map_or(Reply::Nothing, |source| Reply::Value(*source.data(), 1))
}

fn debug<S: Source<Data: Debug>>(source: &S) -> String {
    #[cfg(unproved_size)]
    show(source);
    format!("{:?}", source.data())
}

/// A trait's own `Self` may be unsized as well. `Default` has the supertrait
/// `Sized`.
trait Merge {
    fn merge(&mut self, part: &str)
    where
        Self: Sized;

    fn merged(parts: &[&str]) -> Self
    where
        Self: Default,
    {
        let mut all = Self::default();
        for part in parts {
            all.merge(part);
        }
        Self::merge(&mut all, ".");
        all
    }

    #[cfg(unsized_self)]
    fn repeat(&mut self) {
        self.merge("again");
    }
}

impl Merge for String {
    fn merge(&mut self, part: &str) {
        self.push_str(part);
    }
}

fn main() {
    let word = Word(5);
    let mut cached = remember(&word);
    cached.before = Some(cached.now + 1);
    println!("{} {:?} {}", cached.now, cached.before, show(&word));
    #[cfg(unsized_use)]
    show(&Text("long"));

    if let Reply::Value(value, count) = reply(Some(&word)) {
        println!("{value} {count}");
    }
    println!("{}", matches!(reply::<Word>(None), Reply::Nothing));

    let history = History::<Word>([7, 8]);
    println!("{:?} {:?}", history.0, pair_of(&word));

    let slot = Slot::<u8, [u16]>(Some(3), Box::new(Wrapped(1, [2, 3])));
    println!("{:?} {} {:?}", slot.0, slot.1.0, &slot.1.1);
    println!("{} {}", debug(&word), debug(&Text("text")));
    println!("{}", String::merged(&["a", "b"]));
}
