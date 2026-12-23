// A method's callable condition a function, a pointer and a closure meet for any lifetime.
//# bin main
trait Read<I, O>: Sized {
    fn read(&mut self, input: &mut I) -> O;
}
impl<I, O, F: FnMut(&mut I) -> O> Read<I, O> for F {
    fn read(&mut self, input: &mut I) -> O {
        self(input)
    }
}
fn free<'a>(i: &mut &'a [u8]) -> &'a u8 {
    let (first, rest) = i.split_first().unwrap();
    *i = rest;
    first
}
fn main() {
    let mut bytes: &[u8] = &[3, 4, 5];
    let mut next: fn(&mut &'static [u8]) -> &'static u8 = free;
    println!("{} {}", free.read(&mut bytes), next.read(&mut bytes));
    println!("{}", (|i: &mut &[u8]| i.len()).read(&mut bytes));
}
//# output
3 4
1
