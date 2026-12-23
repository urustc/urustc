// Implementations conditioned on their own trait over a type the goal
// leaves open: `&_: Neg` repeats at every level, once per implementation,
// so a search that does not see it repeat takes 6^48 steps.
//# bin main
use std::ops::Neg;
struct S0<A>(A);
impl<'a, A> Neg for &'a S0<A>
where
    &'a A: Neg<Output = A>,
{
    type Output = A;
    fn neg(self) -> A {
        (&self.0).neg()
    }
}
struct S1<A>(A);
impl<'a, A> Neg for &'a S1<A>
where
    &'a A: Neg<Output = A>,
{
    type Output = A;
    fn neg(self) -> A {
        (&self.0).neg()
    }
}
struct S2<A>(A);
impl<'a, A> Neg for &'a S2<A>
where
    &'a A: Neg<Output = A>,
{
    type Output = A;
    fn neg(self) -> A {
        (&self.0).neg()
    }
}
struct S3<A>(A);
impl<'a, A> Neg for &'a S3<A>
where
    &'a A: Neg<Output = A>,
{
    type Output = A;
    fn neg(self) -> A {
        (&self.0).neg()
    }
}
struct S4<A>(A);
impl<'a, A> Neg for &'a S4<A>
where
    &'a A: Neg<Output = A>,
{
    type Output = A;
    fn neg(self) -> A {
        (&self.0).neg()
    }
}
struct S5<A>(A);
impl<'a, A> Neg for &'a S5<A>
where
    &'a A: Neg<Output = A>,
{
    type Output = A;
    fn neg(self) -> A {
        (&self.0).neg()
    }
}
fn main() {
    println!("{} {}", (&S0(7i32)).neg(), (&S5(2.5f64)).neg());
}
//# output
-7 -2.5
