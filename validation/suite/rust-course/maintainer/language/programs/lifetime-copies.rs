// A value copies where its Copy impl's lifetimes hold; a place that is not read needs none.
//# bin main
struct Fixed<'a>(&'a u8);
impl Copy for Fixed<'static> {}
impl Clone for Fixed<'static> {
    fn clone(&self) -> Self {
        *self
    }
}
struct Pair<'a, 'b>(&'a u8, &'b u8);
impl<'a: 'b, 'b: 'a> Copy for Pair<'a, 'b> {}
impl<'a: 'b, 'b: 'a> Clone for Pair<'a, 'b> {
    fn clone(&self) -> Self {
        *self
    }
}
struct Held<T>(T);
impl<T: Copy + 'static> Copy for Held<T> {}
impl<T: Copy + 'static> Clone for Held<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl Fixed<'_> {
    fn get(&self) -> u8 {
        *self.0
    }
}
fn fixed(v: Fixed) -> u8 {
    v.get()
}
fn pair(v: Pair) -> u8 {
    *v.0 + *v.1
}
fn held<T: Into<u8>>(v: Held<T>) -> u8 {
    v.0.into()
}
fn equal<'x>(v: Pair<'x, 'x>) -> u8 {
    pair(v) + pair(v)
}
fn stated<'x: 'y, 'y: 'x>(v: Pair<'x, 'y>) -> u8 {
    let twice = move || pair(v) + pair(v);
    twice() + pair(v)
}
fn places<'x>(v: Fixed<'x>) -> u8 {
    let read = match v {
        Fixed(n) => *n,
    };
    let _ = v;
    let Fixed(n) = v;
    v.get() + (&v).get() + *v.0 + read + *n
}
static SEVEN: u8 = 7;
fn main() {
    let n = 3;
    let v = Fixed(&SEVEN);
    println!("{} {}", fixed(v), fixed(v));
    println!("{} {}", equal(Pair(&n, &n)), stated(Pair(&n, &4)));
    let h = Held(5u8);
    println!("{} {} {}", held(h), held(h), places(Fixed(&n)));
}
//# output
7 7
12 21
5 5 15
