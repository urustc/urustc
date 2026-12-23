//! `Self::Item: Clone` on one method is a bound of `T` in `impl<T> Store
//! for Boxed<T>`, where `Self::Item` is `T`. It holds in that method alone:
//! the implementation and its other methods accept any `T`.

trait Store {
    type Item;
    fn first(&self) -> Option<&Self::Item>;
    fn count(&self) -> usize;
    fn pick<I: Iterator<Item = usize>>(&self, at: I) -> Vec<Self::Item>
    where
        Self::Item: Clone;
    fn total<I: Iterator<Item = usize>>(&self, extra: I) -> usize
    where
        Self::Item: Copy + Into<usize>;
}

struct Boxed<T>(Vec<T>);

impl<T> Store for Boxed<T> {
    type Item = T;
    fn first(&self) -> Option<&T> {
        self.0.first()
    }
    fn count(&self) -> usize {
        self.0.len()
    }
    fn pick<I: Iterator<Item = usize>>(&self, at: I) -> Vec<T>
    where
        Self::Item: Clone,
    {
        at.map(|at| self.0[at].clone()).collect()
    }
    fn total<I: Iterator<Item = usize>>(&self, extra: I) -> usize
    where
        Self::Item: Copy + Into<usize>,
    {
        let mut sum: usize = extra.sum();
        for &item in &self.0 {
            sum += item.into();
        }
        sum
    }
}

/// Not `Clone`.
struct Unique(&'static str);

fn count_all<S: Store>(store: &S) -> usize {
    store.count() + usize::from(store.first().is_some())
}

// Any `T` is stored, also one that is not `Clone`.
fn count_boxed<T>(items: Vec<T>) -> usize {
    count_all(&Boxed(items))
}

fn main() {
    println!("{}", count_boxed(vec![Unique("a"), Unique("b")]));
    println!("{}", Boxed(vec![Unique("c")]).first().map_or("", |u| u.0));
    let words = Boxed(vec!["x".to_string(), "y".to_string()]);
    println!("{:?}", words.pick([1, 0, 1].into_iter()));
    println!("{}", Boxed(vec![4u8, 5]).total([10usize, 20].into_iter()));
}
