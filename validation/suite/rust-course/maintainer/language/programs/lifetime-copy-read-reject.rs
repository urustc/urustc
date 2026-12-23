// A read whose Copy fails at its lifetimes fails though nothing follows it.
//# bin main
struct Fixed<'a>(&'a u8);
impl Copy for Fixed<'static> {}
impl Clone for Fixed<'static> {
    fn clone(&self) -> Self {
        *self
    }
}
fn once<'x>(v: Option<Fixed<'x>>) -> Option<Fixed<'x>> {
    v
}
fn main() {
    println!("{}", once(Some(Fixed(&1))).is_some());
}
//# error required lifetime does not outlive its target
