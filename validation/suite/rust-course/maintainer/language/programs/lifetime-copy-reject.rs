// A value whose Copy fails at its lifetimes fails at its first read.
//# bin main
struct Pair<'a, 'b>(&'a u8, &'b u8);
impl<'a: 'b, 'b: 'a> Copy for Pair<'a, 'b> {}
impl<'a: 'b, 'b: 'a> Clone for Pair<'a, 'b> {
    fn clone(&self) -> Self {
        *self
    }
}
fn pair(v: Pair) -> u8 {
    *v.0 + *v.1
}
fn twice<'x, 'y: 'x>(v: Pair<'x, 'y>) -> u8 {
    pair(v) + pair(v)
}
fn main() {
    println!("{}", twice(Pair(&1, &2)));
}
//# error required lifetime does not outlive its target
