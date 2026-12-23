//! Only `extern "C" fn(u8)` implements the trait, which does not satisfy a bound on `fn(u8)`.

trait Callback {
    const NAME: &'static str;
}

impl Callback for extern "C" fn(u8) {
    const NAME: &'static str = "C";
}

fn name() -> &'static str
where
    fn(u8): Callback,
{
    <fn(u8) as Callback>::NAME
}

fn main() {
    println!("{}", <extern "C" fn(u8) as Callback>::NAME);
}
