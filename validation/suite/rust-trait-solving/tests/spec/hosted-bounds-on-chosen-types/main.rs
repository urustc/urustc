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

fn main() {
    println!("{}", first::<Vec<char>, _>('a', Text));
    let count = each(View { items: vec![5, 6], spare: vec![7, 8] }, |a, (at, b)| {
        println!("{at} {a} {b}");
    });
    println!("{count} {}", View { items: vec!["x", "y"], spare: vec![] }.drive(Text));
}
