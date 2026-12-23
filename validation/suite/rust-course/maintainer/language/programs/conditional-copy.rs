// Copy implementations with conditions of other traits.
//# bin main
trait Marker { fn tag(&self) -> u8; }
impl Marker for u8 { fn tag(&self) -> u8 { *self } }
struct Pair<A>(A, u8);
impl<A: Marker + Copy> Copy for Pair<A> {}
impl<A: Marker + Copy> Clone for Pair<A> { fn clone(&self) -> Self { *self } }
impl<A: Copy> Pair<A> {
    fn moved(self) -> u8 { let own = self; own.1 }
    fn twice(self) -> u8 where A: Marker { let a = self; let b = self; a.0.tag() + b.1 }
}
fn each(p: Pair<u8>) -> u8 { [1u8, 2].iter().map(|n| n * p.twice()).sum() }
fn main() { println!("{} {} {}", Pair(5u16, 6).moved(), Pair(3u8, 4).twice(), each(Pair(1, 2))); }
//# output
6 7 9
