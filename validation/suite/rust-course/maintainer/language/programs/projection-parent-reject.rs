// A settled projection fails by its implementation's conditions.
//# bin main
trait Pair { type Left; }
impl<A, B> Pair for (A, B) { type Left = A; }
trait First { type Out; fn first(self) -> Self::Out; }
impl<T: Pair> First for Vec<T> {
    type Out = Option<T::Left>;
    fn first(self) -> Self::Out { None }
}
fn first<F: First>(f: F) -> F::Out { f.first() }
fn main() {
    let _ = first(vec![(1, 2, 3)]);
}
//# error selected projection parent requirements are not satisfied
