//! A trait can say what an associated type is, for its supertrait or for one of
//! its own members. A bound that names the associated type is then a bound on
//! that type.

trait Scale {
    type Value;

    fn at(&self, step: u8) -> Self::Value;
}

trait Show<T> {
    fn show(&self, value: T) -> String;
}

struct Mark(&'static str);

impl Show<u16> for Mark {
    fn show(&self, value: u16) -> String {
        self.0.to_string() + &value.to_string()
    }
}

/// `Source::Scale` has values of the type `Source::Value`.
trait Source {
    type Scale: Scale<Value = Self::Value>;
    type Value;

    fn scale(&self) -> Self::Scale;
    fn zero(&self) -> Self::Value;

    fn shown<R>(&self, show: impl Fn(<Self::Scale as Scale>::Value) -> R) -> [R; 2] {
        [show(self.scale().at(1)), show(self.zero())]
    }
}

fn marked<S, M>(source: &S, mark: &M) -> String
where
    S: Source,
    M: Show<<S::Scale as Scale>::Value>,
{
    mark.show(source.scale().at(2)) + &mark.show(source.zero())
}

struct Tens;

impl Scale for Tens {
    type Value = u16;

    fn at(&self, step: u8) -> u16 {
        u16::from(step) * 10
    }
}

impl Source for Tens {
    type Scale = Tens;
    type Value = u16;

    fn scale(&self) -> Tens {
        Tens
    }

    fn zero(&self) -> u16 {
        0
    }
}

/// An `Iterator` whose items are bytes.
trait Bytes: Iterator<Item = u8> {}

impl<I: Iterator<Item = u8>> Bytes for I {}

fn total<B: Bytes>(bytes: B, weight: impl Fn(B::Item) -> u32) -> u32 {
    let mut total = weight(1);
    for byte in bytes {
        total += weight(byte);
    }
    total
}

/// The bound is on the referent of any lifetime.
fn longest<B: Bytes>(bytes: B, limit: u8, less: impl Fn(&B::Item, &u8) -> bool) -> Option<u8> {
    let bytes: Vec<u8> = bytes.collect();
    #[cfg(other_value)]
    less(&1u16, &limit);
    bytes.iter().copied().rfind(|byte| less(byte, &limit))
}

fn main() {
    println!("{:?}", Tens.shown(|value| value + 1));
    println!("{}", marked(&Tens, &Mark("#")));
    println!("{}", total([2, 3].into_iter(), |byte| u32::from(byte) * 100));
    println!("{:?}", longest("abc".bytes(), b'c', |a, b| a < b));
}
