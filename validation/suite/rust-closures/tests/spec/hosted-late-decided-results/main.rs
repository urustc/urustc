//! A closure's result can be an associated type that is known only when the
//! type of the data is. `run` creates the writer's lifetime, and the inner
//! closures give back what they made of the writer, before a later line says
//! that the numbers are `u8`.

use std::marker::PhantomData;

/// Writes into a buffer borrowed for `'a`. Neither type can change `'a`.
struct Writer<'a, T>(&'a mut Vec<T>);

struct Written<'a, T> {
    count: usize,
    buffer: PhantomData<&'a mut &'a mut Vec<T>>,
}

trait Output: Sized {
    type Item;
    type Report;

    fn put(&mut self, item: Self::Item);
    fn finish(self) -> Self::Report;
}

impl<'a, T> Output for Writer<'a, T> {
    type Item = T;
    type Report = Written<'a, T>;

    fn put(&mut self, item: T) {
        self.0.push(item);
    }

    fn finish(self) -> Written<'a, T> {
        Written { count: self.0.len(), buffer: PhantomData }
    }
}

fn run<T, F>(buffer: &mut Vec<T>, write: F) -> usize
where
    F: FnOnce(Writer<'_, T>) -> Written<'_, T>,
{
    write(Writer(buffer)).count
}

fn pair<T, F>(left: &mut Vec<T>, right: &mut Vec<T>, write: F) -> usize
where
    F: for<'l, 'r> FnOnce(Writer<'l, T>, Writer<'r, T>) -> (Written<'l, T>, Written<'r, T>),
{
    let (left, right) = write(Writer(left), Writer(right));
    left.count * 10 + right.count
}

fn call<A, F: FnOnce() -> A>(f: F) -> A {
    f()
}

fn main() {
    let (mut left, mut right) = (Vec::new(), Vec::new());

    let count = run(&mut left, |mut writer| {
        writer.put(1);
        let finish = || writer.finish();
        finish()
    });
    println!("{count}");

    let count = run(&mut left, |writer| {
        call(|| {
            let mut writer = writer;
            writer.put(2);
            call(|| writer.finish())
        })
    });
    println!("{count}");

    #[cfg(not(swapped_results))]
    let count = pair(&mut left, &mut right, |a, b| {
        let second = call(|| b.finish());
        (call(|| a.finish()), second)
    });

    // Each result has the lifetime of the writer it came from.
    #[cfg(swapped_results)]
    let count = pair(&mut left, &mut right, |a, b| {
        let second = call(|| b.finish());
        (second, call(|| a.finish()))
    });
    println!("{count}");

    #[cfg(escaping_result)]
    let mut kept = None;
    #[cfg(escaping_result)]
    run(&mut left, |writer| {
        kept = Some(call(|| writer.finish()));
        panic!()
    });

    right.push(3u8);
    println!("{left:?} {right:?}");
}
