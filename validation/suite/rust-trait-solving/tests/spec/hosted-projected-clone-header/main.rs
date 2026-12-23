//! An implementation's header may name an associated type of its own
//! parameter, often through a type's default argument: `Clone for Grid<S>`
//! is `Clone for Grid<S, S::Elem>`. The other arguments decide that type,
//! so it has no bound of its own: a shared grid clones whatever it holds.
use std::marker::PhantomData;
use std::rc::Rc;

trait Storage {
    type Elem;
    fn read(&self) -> &[Self::Elem];
}

struct Shared<T>(Rc<Vec<T>>);

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Shared(self.0.clone())
    }
}

impl<T> Storage for Shared<T> {
    type Elem = T;
    fn read(&self) -> &[T] {
        &self.0
    }
}

struct View<'a, T>(&'a [T]);

impl<T> Clone for View<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for View<'_, T> {}

impl<T> Storage for View<'_, T> {
    type Elem = T;
    fn read(&self) -> &[T] {
        self.0
    }
}

struct Grid<S, E = <S as Storage>::Elem>
where
    S: Storage<Elem = E>,
{
    data: S,
    width: usize,
    elem: PhantomData<E>,
}

impl<S: Storage> Grid<S> {
    fn new(data: S, width: usize) -> Self {
        Grid { data, width, elem: PhantomData }
    }
    fn row(&self, at: usize) -> &[S::Elem] {
        &self.data.read()[at * self.width..][..self.width]
    }
}

impl<S: Storage + Clone> Clone for Grid<S> {
    fn clone(&self) -> Self {
        Grid::new(self.data.clone(), self.width)
    }
}

impl<S: Storage + Copy> Copy for Grid<S> {}

/// Neither `Clone` nor `Copy`.
struct Name(&'static str);

fn twice<T: Clone>(value: &T) -> [T; 2] {
    [value.clone(), value.clone()]
}

fn names(row: &[Name]) -> String {
    row.iter().map(|name| name.0).collect::<Vec<_>>().join(",")
}

fn main() {
    let all = Rc::new(vec![Name("a"), Name("b"), Name("c"), Name("d")]);
    let grid = Grid::new(Shared(all.clone()), 2);
    let [one, two] = twice(&grid.clone());
    println!("{} {} {}", names(one.row(0)), names(two.row(1)), Rc::strong_count(&all));

    let view = Grid::new(View(&all), 1);
    let copy = view;
    println!("{} {}", names(view.row(3)), names(copy.row(2)));
    let views = vec![view; 3];
    println!("{}", views.clone().len());
}
