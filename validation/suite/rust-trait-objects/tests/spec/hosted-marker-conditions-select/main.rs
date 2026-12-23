// `Counted<I>` is an iterator only for an `I` that is `Send`. The library
// chooses between implementations for the concrete iterator (`skip` has one
// for every iterator and one for sized iterators), so the condition is
// decided again for each instance: by the parts of a closure, by a type's
// own `unsafe impl`, and once for a type that contains itself.
use std::cell::Cell;
use std::fmt::Debug;
use std::sync::Arc;

struct Counted<I: Send> {
    left: usize,
    inner: I,
}

impl<I: Iterator + Send> Iterator for Counted<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        self.left = self.left.checked_sub(1)?;
        self.inner.next()
    }
}

type Numbers<'a> = Box<dyn Iterator<Item = u32> + Send + 'a>;

fn numbers<'a>(rows: &'a [Vec<u32>], extra: Arc<u32>) -> Numbers<'a> {
    let inner = rows
        .iter()
        .flat_map(move |row| row.iter().map(|n| n + 1).chain([*extra]));
    Box::new(Counted { left: 5, inner })
}

// The raw pointer alone would make it not `Send`.
struct Handle(*const u32);
unsafe impl Send for Handle {}

struct Tree {
    size: u32,
    children: Vec<Tree>,
    parent: Option<Box<Tree>>,
}

fn leaf(size: u32) -> Tree {
    Tree {
        size,
        children: Vec::new(),
        parent: None,
    }
}

fn show<T: Debug>(numbers: impl Iterator<Item = T>) {
    println!("{:?}", numbers.skip(1).collect::<Vec<T>>());
}

fn main() {
    let rows = [vec![1, 2], vec![3], vec![4, 5]];
    show(numbers(&rows, Arc::new(100)));

    let base = 7;
    let handles = [Handle(&base), Handle(&base), Handle(&base)];
    let inner = handles.into_iter().map(|h| h.0 == &raw const base);
    show(Counted { left: 3, inner });

    let mut root = leaf(1);
    root.children = vec![leaf(2), leaf(3), leaf(4)];
    root.parent = Some(Box::new(leaf(9)));
    let above = root.parent.map(|tree| tree.size);
    let inner = root.children.into_iter().map(|tree| tree.size);
    show(Counted { left: 3, inner }.chain(above));

    let cells = vec![Cell::new(1), Cell::new(2)];
    show(Counted { left: 2, inner: cells.into_iter() });
}
