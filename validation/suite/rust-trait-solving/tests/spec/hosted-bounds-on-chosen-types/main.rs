//! A bound's argument can be an associated type that an implementation
//! decides, although its self type names another associated type. Here `View`
//! has a parameter that defaults to one, so each `View<T>` names it unseen.

trait Storage {
    type Elem;
}

impl<A> Storage for Vec<A> {
    type Elem = A;
}

struct View<S, A = <S as Storage>::Elem>
where
    S: Storage<Elem = A>,
{
    items: S,
    spare: Vec<A>,
}

trait Walk {
    type Item;
}

impl<S: Storage> Walk for View<S> {
    type Item = (usize, S::Elem);
}

trait Consumer<Item> {
    type Result;

    fn consume(self, item: Item) -> Self::Result;
}

struct Text;

impl<T: std::fmt::Debug> Consumer<T> for Text {
    type Result = String;

    fn consume(self, item: T) -> String {
        format!("{item:?}")
    }
}

/// `<View<S> as Walk>::Item` is `(usize, S::Elem)`: the impl applies for every
/// `S`, whatever `S::Elem` is. `C::Result` selects that bound.
fn first<S: Storage, C: Consumer<<View<S> as Walk>::Item>>(elem: S::Elem, to: C) -> C::Result {
    to.consume((0, elem))
}

fn each<S, F>(view: View<S>, mut visit: F) -> usize
where
    S: Storage + IntoIterator<Item = <S as Storage>::Elem>,
    F: FnMut(S::Elem, <View<S> as Walk>::Item),
{
    let extra = view.spare.len();
    for (at, (item, other)) in view.items.into_iter().zip(view.spare).enumerate() {
        visit(other, (at, item));
    }
    extra
}

trait Drive: Sized {
    type Item;

    fn drive<C: Consumer<Self::Item>>(self, to: C) -> C::Result;
}

impl<A: Clone> Drive for View<Vec<A>> {
    type Item = <View<Vec<A>> as Walk>::Item;

    fn drive<C: Consumer<Self::Item>>(self, to: C) -> C::Result {
        #[cfg(not(item_without_position))]
        return to.consume((self.items.len(), self.items[0].clone()));
        // The bound takes the pair.
        #[cfg(item_without_position)]
        return to.consume(self.items[0].clone());
    }
}

/// `Vec<S>` has an `Elem`; nothing says that `S` has a `Walk` item.
#[cfg(member_of_parameter)]
fn unknown<S: Storage, C: Consumer<<S as Walk>::Item>>(elem: S::Elem, to: C) -> C::Result {
    to.consume((0, elem))
}

/// The head of a record: another record, or the tag of its family.
trait Head {
    type Family;
}

struct Tag<F>(F);

impl<F> Head for Tag<F> {
    type Family = F;
}

trait Record {
    type Up: Head;
}

impl<T: Record> Head for T {
    type Family = <T::Up as Head>::Family;
}

trait Named<F> {
    const NAME: &'static str;
}

/// `type Up: Head` is what decides `<R::Up as Head>`, not the impl for every
/// record: the bound on `N` keeps the type that it writes, and the family of
/// `R` is the same.
fn name_of<R: Record, N: Named<<R::Up as Head>::Family>>() -> &'static str {
    #[cfg(not(record_for_family))]
    return <N as Named<<R as Head>::Family>>::NAME;
    // `R` is no family.
    #[cfg(record_for_family)]
    return <N as Named<R>>::NAME;
}

struct Shape;
struct Node;
struct Square;

impl Record for Node {
    type Up = Tag<Shape>;
}

impl Record for Square {
    type Up = Node;
}

impl Named<Shape> for Text {
    const NAME: &'static str = "shape";
}

fn main() {
    println!("{} {}", name_of::<Node, Text>(), name_of::<Square, Text>());
    println!("{}", first::<Vec<char>, _>('a', Text));
    let count = each(View { items: vec![5, 6], spare: vec![7, 8] }, |a, (at, b)| {
        println!("{at} {a} {b}");
    });
    println!("{count} {}", View { items: vec!["x", "y"], spare: vec![] }.drive(Text));
}
