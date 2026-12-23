//! A clause may bound a type parameter without writing its name: through
//! `Self::Item` of an implementation that says `type Item = T`, or through
//! an alias. A trait's clause may bound an associated type of its
//! supertrait. The bodies below such a clause rely on it like on `T: Clone`.

type Same<T> = T;

trait Store {
    type Item;
    fn items(&self) -> &[Self::Item];
    fn copies(&self) -> Vec<Self::Item>
    where
        Self::Item: Clone;
    fn first(&self) -> Self::Item
    where
        Self::Item: Copy;
}

struct Boxed<T>(Vec<T>);

impl<T> Store for Boxed<T> {
    type Item = T;
    fn items(&self) -> &[T] {
        &self.0
    }
    fn copies(&self) -> Vec<T>
    where
        Self::Item: Clone,
    {
        let mut all = self.0.clone();
        all.push(self.0[0].clone());
        all
    }
    fn first(&self) -> T
    where
        Self::Item: Copy,
    {
        self.0[0]
    }
}

// Every member relies on the trait's own clause.
trait Table: Store
where
    Self::Item: Clone,
{
    fn row(&self, width: usize) -> Vec<Self::Item> {
        let mut row: Vec<Self::Item> = self.items().to_vec();
        while row.len() < width {
            row.push(row[0].clone());
        }
        row
    }
}

impl<T: Clone> Table for Boxed<T> {}

trait Fill<T>
where
    Same<T>: Clone,
{
    fn fill(&self, value: &T) -> [T; 2] {
        [value.clone(), value.clone()]
    }
}

impl Fill<String> for u8 {}

struct Pair<T>(T, T);

impl<T> Pair<T>
where
    Same<T>: Copy,
{
    fn swapped(&self) -> Pair<T> {
        Pair(self.1, self.0)
    }
}

fn double<T>(value: &T) -> (T, T)
where
    Same<T>: Clone,
{
    (value.clone(), value.clone())
}

fn main() {
    let words = Boxed(vec!["a".to_string(), "b".to_string()]);
    println!("{:?} {:?}", words.copies(), words.row(4));
    println!("{}", Boxed(vec![7, 8]).first());
    println!("{:?}", 1u8.fill(&"c".to_string()));
    let Pair(left, right) = Pair('l', 'r').swapped();
    println!("{left}{right} {:?}", double(&Some(3)));
}
