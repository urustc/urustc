// A tuple pattern's length is checked against its projected input.
//# bin main
fn count<T>(items: impl IntoIterator<Item = T>, mut keep: impl FnMut(T) -> bool) -> usize {
    let mut n = 0;
    for item in items {
        n += keep(item) as usize;
    }
    n
}
fn main() {
    println!("{}", count([(1u8, 2u8)], |(a, b, c)| a + b == c));
}
//# error tuple pattern length disagrees with its type
