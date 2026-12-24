//! A reference to a generic associated type of one lifetime, borrowed again
//! where the lifetime is left out.

trait Store {
    type Entry<'a>;
    fn entry<'a>(key: &'a str) -> Self::Entry<'a>;
    fn show(entry: &Self::Entry<'_>) -> String;
    fn grow(entry: &mut Self::Entry<'_>);
}

struct Counted;

impl Store for Counted {
    type Entry<'a> = (&'a str, u32);
    fn entry<'a>(key: &'a str) -> (&'a str, u32) {
        (key, 1)
    }
    fn show(entry: &(&str, u32)) -> String {
        format!("{} {}", entry.0, entry.1)
    }
    fn grow(entry: &mut (&str, u32)) {
        entry.1 *= 3;
    }
}

fn read<'a, S: Store>(entry: &'a mut S::Entry<'a>) -> &'a S::Entry<'a> {
    S::grow(entry);
    let shared: &S::Entry<'_> = entry;
    shared
}

fn pick<S: Store>(key: &str, first: bool) -> String {
    let (mut a, mut b) = (S::entry(key), S::entry(&key[1..]));
    let entry: &mut S::Entry<'_> = if first { &mut a } else { &mut b };
    S::grow(entry);
    let shared: *const S::Entry<'_> = entry;
    let seen: &S::Entry<'_> = entry;
    assert!(std::ptr::eq(shared, seen));
    S::show(seen)
}

fn main() {
    let key = String::from("key");
    let mut entry = Counted::entry(&key);
    println!("{}", Counted::show(read::<Counted>(&mut entry)));
    println!("{} {}", pick::<Counted>(&key, true), pick::<Counted>(&key, false));
}
