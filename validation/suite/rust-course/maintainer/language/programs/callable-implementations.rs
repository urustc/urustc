// A blanket implementation for callables does not apply to a struct with its own.
//# bin main
trait Parser<I> { type Out; fn parse(&mut self, i: I) -> Self::Out; }
impl<I, O, F: FnMut(I) -> O> Parser<I> for F { type Out = O; fn parse(&mut self, i: I) -> O { self(i) } }
struct Map<P, F>(P, F);
impl<I, P: Parser<I>, O, F: FnMut(P::Out) -> O> Parser<I> for Map<P, F> {
    type Out = O;
    fn parse(&mut self, i: I) -> O { (self.1)(self.0.parse(i)) }
}
fn map<I, P: Parser<I>, O>(p: P, f: impl FnMut(P::Out) -> O) -> impl Parser<I, Out = O> { Map(p, f) }
fn main() {
    let mut p = map(map(|s: &str| s.len(), |n| n + 1), |n| (n, n * 2));
    println!("{:?} {:?}", p.parse("abc"), Map(|x: u8| x, |y| y == 3).parse(3));
}
//# output
(4, 8) true
