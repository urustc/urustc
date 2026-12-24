//! A bound can name a projection that no other bound mentions, such as
//! `F: Fn(<T as Wrap>::Full) -> bool` without `T: Wrap`. An impl for every `T`
//! gives the projection's type, and the bound is a bound on that type.

trait Wrap {
    type Full;
}

impl<T> Wrap for T {
    type Full = Option<T>;
}

fn check<T, F: Fn(<T as Wrap>::Full) -> bool>(value: T, test: F) -> bool {
    test(Some(value))
}

fn check_option<T>(value: T, test: &impl Fn(Option<T>) -> bool) -> bool {
    test(Some(value))
}

/// The two bounds are equal.
fn forward<T, F>(value: T, test: F) -> bool
where
    F: Fn(<T as Wrap>::Full) -> bool,
{
    check_option(value, &test)
}

fn change<T, F: FnMut(&mut Vec<<T as Wrap>::Full>)>(value: T, mut change: F) -> usize {
    let mut list = vec![Some(value)];
    change(&mut list);
    list.len()
}

trait Feed<Input> {
    type Output;
    fn feed(&self, input: Input) -> Self::Output;
}

struct Count;

impl<T> Feed<Option<T>> for Count {
    type Output = usize;
    fn feed(&self, input: Option<T>) -> usize {
        input.into_iter().count()
    }
}

struct Pipe<T, F>(T, F);

impl<T: Copy, F> Pipe<T, F>
where
    F: Feed<<T as Wrap>::Full, Output = usize>,
{
    fn run(&self) -> usize {
        self.1.feed(Some(self.0)) + self.1.feed(None)
    }
}

/// Under `T: Wrap`, the projection could be any type.
#[cfg(with_parent)]
fn opaque_member<T: Wrap, F: Fn(<T as Wrap>::Full) -> bool>(value: T, test: F) -> bool {
    test(Some(value))
}

fn is_empty(value: Option<u8>) -> bool {
    value.is_none()
}

fn main() {
    println!("{}", check(4_u8, |value| value == Some(4)));
    println!("{}", check(4_u8, is_empty));
    println!("{}", forward("text", |value| value.is_some()));
    println!("{}", change('a', |list| list.push(None)));
    println!("{}", Pipe(1.5_f32, Count).run());
}
