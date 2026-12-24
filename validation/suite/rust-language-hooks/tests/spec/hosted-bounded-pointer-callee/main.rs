// A call looks for a callable type through `Deref` at every kind of type:
// a type parameter, an opaque type and an object can only do so by a bound.
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

fn seven() -> u32 {
    7
}

fn parameter<P: Deref<Target = fn() -> u32>>(pointer: P) -> u32 {
    pointer()
}

fn opaque() -> impl Deref<Target = impl Fn(u32) -> u32> {
    let offset = 10;
    Rc::new(move |x| x + offset)
}

fn object(pointer: &dyn Deref<Target = fn() -> u32>) -> u32 {
    pointer()
}

// The target changes its captured state, so each call takes `deref_mut`.
fn exclusive<P, F>(mut pointer: P) -> u32
where
    P: DerefMut<Target = F>,
    F: FnMut(u32) -> u32,
{
    pointer(1) + pointer(2)
}

struct Counted<F> {
    inner: F,
    uses: u32,
}

impl<F> Deref for Counted<F> {
    type Target = F;
    fn deref(&self) -> &F {
        &self.inner
    }
}

impl<F> DerefMut for Counted<F> {
    fn deref_mut(&mut self) -> &mut F {
        self.uses += 1;
        &mut self.inner
    }
}

fn main() {
    println!("{} {}", parameter(Box::new(seven as fn() -> u32)), opaque()(1));
    println!("{}", object(&Rc::new(seven as fn() -> u32)));
    let mut total = 100;
    let mut counted = Counted { inner: |x| { total += x; total }, uses: 0 };
    println!("{}", exclusive(&mut counted.inner));
    println!("{}", exclusive(Box::new(|x| x * 2)));
    println!("{}", exclusive(Counted { inner: |x| x + 5, uses: 0 }));
    counted(4);
    println!("{} uses, total {total}", counted.uses);
}
