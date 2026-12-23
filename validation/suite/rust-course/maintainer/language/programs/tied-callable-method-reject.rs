// A method's callable condition asks for any lifetime, and the function ties it to its input's.
//# bin main
trait Read<I, O>: Sized {
    fn read(&mut self, input: &mut I) -> O;
}
impl<I, O, F: FnMut(&mut I) -> O> Read<I, O> for F {
    fn read(&mut self, input: &mut I) -> O {
        self(input)
    }
}
fn tied<'a>(i: &'a mut &'a u8) -> u8 {
    **i
}
fn main() {
    let mut n = &3;
    println!("{}", tied.read(&mut n));
}
//# error no applicable method for this receiver
