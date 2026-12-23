// A type without Deref takes no overloaded step for a missing field.
//# bin main
fn count<T>(items: impl IntoIterator<Item = T>, mut keep: impl FnMut(T) -> bool) -> usize {
    let mut n = 0;
    for item in items {
        n += keep(item) as usize;
    }
    n
}
struct Rule(u8);
fn main() {
    let rules = [Rule(1), Rule(2)];
    println!("{}", count(rules.iter(), |r| r.1 == 1));
}
//# error unknown aggregate field
