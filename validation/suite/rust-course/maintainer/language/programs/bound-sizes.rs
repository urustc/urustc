//# bin main
// Fields, results and definitions whose associated type a bound decides.
trait Slot {
    type Out: ?Sized;
    fn tag(&self) -> u8;
}
struct A;
struct B;
impl Slot for A {
    type Out = u8;
    fn tag(&self) -> u8 {
        1
    }
}
impl Slot for B {
    type Out = u64;
    fn tag(&self) -> u8 {
        2
    }
}

struct Pair<T: Slot<Out = u8>>(T::Out, u32, T);
enum Choice<T: Slot<Out = u64>> {
    One(T::Out, u8),
    Two { x: T::Out, y: T },
}
#[repr(C)]
union Raw<T: Slot<Out = u64>> {
    whole: T::Out,
    bytes: [u8; 8],
}

struct Holder<T>(T);
impl<T: Slot<Out = u64>> Holder<T> {
    fn give(&self, by: T::Out) -> T::Out {
        by + self.0.tag() as u64
    }
    fn chain<V: Slot<Out = T::Out>>(&self, v: &V, x: V::Out) -> (V::Out, u8) {
        (x * 2, v.tag())
    }
}

trait Make {
    type Result: Copy;
    fn make(&self) -> Self::Result;
}
impl<T: Slot<Out = u8>> Make for Holder<T> {
    type Result = (T::Out, u16);
    fn make(&self) -> (T::Out, u16) {
        (self.0.tag(), 300)
    }
}

fn raw<T: Slot<Out = u64>>(_: &T, value: u64) -> (u64, u8) {
    let r: Raw<T> = Raw { whole: value };
    unsafe { (r.whole, r.bytes[1]) }
}

fn sum<T: Slot<Out = u64>>(c: Choice<T>) -> u64 {
    match c {
        Choice::One(a, b) => a + b as u64,
        Choice::Two { x, y } => x + y.tag() as u64,
    }
}

fn main() {
    let p = Pair(7, 9_000, A);
    println!("{} {} {}", p.0, p.1, p.2.tag());
    println!(
        "{} {}",
        std::mem::size_of::<Pair<A>>(),
        std::mem::size_of::<Raw<B>>()
    );
    println!("{}", sum(Choice::<B>::One(1 << 40, 5)));
    println!("{}", sum(Choice::Two { x: 1 << 41, y: B }));
    println!("{:?}", raw(&B, 0x1234_5678));
    let h = Holder(B);
    println!("{} {:?}", h.give(40), h.chain(&B, 21));
    let m = Holder(A);
    let made = m.make();
    println!("{:?} {:?}", made, made);
}
//# output
7 9000 1
8 8
1099511627781
2199023255554
(305419896, 86)
42 (42, 2)
(1, 300) (1, 300)
