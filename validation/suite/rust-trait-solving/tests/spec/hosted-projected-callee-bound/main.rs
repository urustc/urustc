//! A callee's bound on an associated type is a bound on the type that the
//! caller's own equality gives it: with `S: Source<Item = T>`, a call that
//! needs `S::Item: Clone` needs `T: Clone`.

trait Source {
    type Item;
    fn items(&self) -> &[Self::Item];
    fn cloned(&self) -> Vec<Self::Item>
    where
        Self::Item: Clone,
    {
        self.items().to_vec()
    }
    fn last(&self) -> Option<Self::Item>
    where
        Self::Item: Copy,
    {
        self.items().last().copied()
    }
}

struct List<T>(Vec<T>);

impl<T> Source for List<T> {
    type Item = T;
    fn items(&self) -> &[T] {
        &self.0
    }
}

fn repeat<S: Source>(source: &S, times: usize) -> Vec<S::Item>
where
    S::Item: Clone,
{
    (0..times).flat_map(|_| source.cloned()).collect()
}

struct Table<S, T>
where
    S: Source<Item = T>,
{
    rows: S,
    fill: T,
}

impl<T, S> Table<S, T>
where
    S: Source<Item = T>,
{
    fn filled(&self, width: usize) -> Vec<T>
    where
        T: Clone,
    {
        let mut row = S::cloned(&self.rows);
        while row.len() < width {
            row.push(self.fill.clone());
        }
        row
    }
    fn doubled(&self) -> Vec<T>
    where
        T: Clone,
    {
        repeat(&self.rows, 2)
    }
    fn tail(&self) -> T
    where
        T: Copy,
    {
        self.rows.last().unwrap_or(self.fill)
    }
}

// The value may be any type that has the bound, not only a parameter.
fn pairs<S: Source<Item = (String, u8)>>(source: S) -> Vec<(String, u8)> {
    repeat(&source, 2)
}

fn options<T: Copy, S: Source<Item = Option<T>>>(source: S) -> Option<T> {
    source.last().flatten()
}

fn main() {
    let words = Table { rows: List(vec!["a".to_string()]), fill: "-".to_string() };
    println!("{:?} {:?}", words.filled(3), words.doubled());
    let bytes = Table { rows: List(vec![1u8, 2]), fill: 0 };
    println!("{:?} {}", bytes.filled(4), bytes.tail());
    println!("{:?}", pairs(List(vec![("p".to_string(), 1)])));
    println!("{:?}", options(List(vec![None, Some('x')])));
}
