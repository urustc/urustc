//! `Axis<'a, R>` requires `R::Value: 'a`. Where an equality, a trait or an
//! implementation says what `R::Value` is, that type outlives `'a`.

trait Range {
    type Value;
}

struct Axis<'a, R: Range> {
    low: &'a R::Value,
}

/// Asks for `T: 'a` where it is named.
struct Limit<'a, T: 'a>(Option<&'a T>);

fn limit<'a, T: 'a>(value: &'a T) -> Limit<'a, T> {
    Limit(Some(value))
}

struct Style<'a, R: Range> {
    axis: Axis<'a, R>,
    limit: Option<&'a R::Value>,
}

/// `V: 'a` is known, as `V` is `R::Value`.
impl<'a, R: Range<Value = V>, V> Style<'a, R> {
    fn limited(mut self) -> Self {
        let limit: Limit<'a, V> = limit(self.axis.low);
        self.limit = limit.0;
        self
    }

    fn missing(&self) -> Limit<'a, V> {
        let limit = Limit::<'a, V>(None);
        limit
    }
}

struct Many<T>(T);

impl<T> Range for Many<T> {
    type Value = Vec<T>;
}

/// `Vec<T>: 'a` implies `T: 'a`.
fn first<'a, T>(axis: &Axis<'a, Many<T>>) -> Option<&'a T> {
    let none = Limit::<'a, T>(None);
    axis.low.first().or(none.0)
}

trait Plot {
    type Range: Range<Value = Self::Point>;
    type Point;
}

impl Plot for u8 {
    type Range = Many<u8>;
    type Point = Vec<u8>;
}

fn points<'a, P: Plot>(_: &Axis<'a, P::Range>) -> bool {
    Limit::<'a, P::Point>(None).0.is_none()
}

#[cfg(other_type)]
fn other<'a, R: Range<Value = V>, V, W>(_: &Axis<'a, R>, _: W) -> bool {
    Limit::<'a, W>(None).0.is_none()
}

#[cfg(no_axis)]
fn unrelated<'a, R: Range<Value = V>, V>(_: &'a u8, _: R) -> bool {
    Limit::<'a, V>(None).0.is_none()
}

fn main() {
    let values = vec![3, 4];
    let style = Style::<Many<u8>> { axis: Axis { low: &values }, limit: None }.limited();
    println!("{:?} {}", style.limit, style.missing().0.is_none());
    println!("{:?} {}", first(&style.axis), points::<u8>(&style.axis));
}
