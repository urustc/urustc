// An implementation's methods may ask no less than sizedness another
// crate's declarations give: by predicate, by `Self: Sized`, or not at all.
//# lib l
pub trait Sink {
    fn put<T: ?Sized + AsRef<str>>(&mut self, value: &T) -> usize;
    fn both<T: ?Sized>(&self, value: T) -> T where T: Clone;
    fn wrap(self) -> Option<Self> where Self: Sized;
}
//# bin u
struct S(usize);
impl l::Sink for S {
    fn put<T: ?Sized + AsRef<str>>(&mut self, value: &T) -> usize { self.0 += value.as_ref().len(); self.0 }
    fn both<T: Clone>(&self, value: T) -> T { value.clone() }
    fn wrap(self) -> Option<Self> { Some(self) }
}
fn main() {
    use l::Sink;
    let mut s = S(1);
    println!("{} {} {}", s.put("abc"), s.both(5), s.wrap().map_or(0, |s| s.0));
}
//# output
4 5 4
