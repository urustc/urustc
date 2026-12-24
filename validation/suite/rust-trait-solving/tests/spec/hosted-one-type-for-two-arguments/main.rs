// `u16: Joined<_, _>` has several answers, but only one of them takes the same
// type twice.
trait Joined<Left, Right> {
    fn joined(left: Left, right: Right) -> Self;
}

impl Joined<u8, char> for u16 {
    fn joined(left: u8, _: char) -> u16 {
        left.into()
    }
}

impl Joined<char, u8> for u16 {
    fn joined(_: char, right: u8) -> u16 {
        right.into()
    }
}

impl Joined<bool, bool> for u16 {
    fn joined(left: bool, right: bool) -> u16 {
        u16::from(left) * 2 + u16::from(right)
    }
}

fn twice<T>(parse: fn(&str) -> T, text: &str) -> u16
where
    u16: Joined<T, T>,
{
    Joined::joined(parse(text), parse("true"))
}

fn parsed<T: std::str::FromStr>(text: &str) -> T {
    text.parse().ok().unwrap()
}

fn main() {
    // `parsed`'s type is `bool`.
    println!("{} {}", twice(parsed, "true"), twice(parsed, "false"));
}
