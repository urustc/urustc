// A failed goal with a pending projection fails as the projection.
//# bin main
trait Pair { type Item; fn make(a: Self::Item, b: Self::Item) -> Self; }
impl<T> Pair for (T, T) { type Item = T; fn make(a: T, b: T) -> Self { (a, b) } }
fn two<P: Pair>(a: P::Item, b: P::Item) -> P { P::make(a, b) }
fn main() {
    let (a, b, c) = two(1u8, 2u8);
}
//# error associated projection inputs remain unresolved
