// Implementations for objects that differ only in what a binder holds, and
// casts whose target the use decides.
//# bin main
trait Reads<'a> {
    fn read(&self, from: &'a u8) -> &'a u8;
}
struct Same;
impl<'a> Reads<'a> for Same {
    fn read(&self, from: &'a u8) -> &'a u8 {
        from
    }
}
trait Kind {
    fn kind(&self) -> &'static str;
}
impl Kind for dyn for<'a> Reads<'a> {
    fn kind(&self) -> &'static str {
        "any"
    }
}
impl Kind for dyn Reads<'static> {
    fn kind(&self) -> &'static str {
        "static"
    }
}
struct Wrap<T>(T);
fn take(wrap: Wrap<*const u8>) -> u8 {
    unsafe { *wrap.0 }
}

fn main() {
    static SEVEN: u8 = 7;
    let any: &dyn for<'a> Reads<'a> = &Same;
    let fixed: &dyn Reads<'static> = &Same;
    println!("{} {}", any.kind(), fixed.kind());
    println!("{} {}", any.read(&1), fixed.read(&SEVEN));
    let value = 8u8;
    println!("{}", take(Wrap(&value as *const _)));
}
//# output
any static
1 7
8
