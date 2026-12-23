// A written aggregate fails on its declared equality first.
//# bin main
struct Job<F: FnOnce(bool) -> R, R> { work: F, result: Option<R> }
fn address<F: FnOnce(bool) -> R, R>(at: *const ()) -> *const () {
    let job = at as *const Job<F, u8>;
    job as *const ()
}
fn main() {}
//# error incompatible types
