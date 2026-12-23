// A closure's inferred result has a call's lifetime that only its input limits.
//# bin main
fn first(b: &[u8]) -> &u8 {
    &b[0]
}
fn main() {
    let f = |b: &[u8]| {
        let r = first(b);
        Some(r)
    };
    println!("{:?}", f(&[1]));
}
//# error closure signature has an unresolved lifetime
