// A returned closure borrows a variable of the closure that returns it.
//# bin main
fn all<R>(f: impl Fn() -> R) -> R {
    f()
}
fn main() {
    let add = all(|| {
        let n = 1u8;
        || n + 1
    });
    println!("{}", add());
}
//# error closure signature has an unresolved lifetime
