//# bin main
// A stable method in scope keeps a name an unstable library method has.
trait Count: Iterator {
    fn intersperse(self, n: usize) -> usize
    where
        Self: Sized,
    {
        n + self.count()
    }
}
impl<I: Iterator> Count for I {}
trait First {
    fn replace_first(&mut self, a: &str, b: &str) -> usize;
}
impl First for String {
    fn replace_first(&mut self, a: &str, b: &str) -> usize {
        a.len() + b.len() + self.len()
    }
}
fn bound<I: Iterator>(i: I) -> usize {
    I::intersperse(i, 5)
}
fn main() {
    let mut s = String::from("abc");
    println!("{}", s.replace_first("a", "bc"));
    println!("{}", String::replace_first(&mut s, "a", "b"));
    println!("{}", [1u8, 2].iter().intersperse(3));
    println!("{}", bound([1u8, 2].iter()));
}
//# output
6
5
5
7
