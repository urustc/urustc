// Traits whose method cannot apply leave the call to the one that does
//# bin main
enum Either<T, E> {
    Good(T),
    Bad(E),
}
struct Wrap<T>(T);
// `code` gives no `Either<_, u8>`: this trait's method does not apply.
trait Checked<O> {
    fn name(&self) -> &'static str {
        "checked"
    }
}
impl<F: Fn(u8) -> Either<O, u8>, O> Checked<O> for Wrap<F> {}
trait Plain {
    fn name(&self) -> &'static str {
        "plain"
    }
}
impl<T> Plain for Wrap<T> {}
fn code(x: u8) -> Either<u8, u16> {
    if x > 1 { Either::Good(x) } else { Either::Bad(300) }
}
fn byte(x: u8) -> Either<u8, u8> {
    if x > 1 { Either::Good(x) } else { Either::Bad(3) }
}

trait Read<I, O>: Sized {
    fn taken(self) -> Taken<Self, I, O> {
        Taken(self, None)
    }
    fn kind(&self) -> &'static str {
        "read"
    }
}
impl<I, O, F: FnMut(&mut I) -> O> Read<I, O> for F {}
trait Stream {
    type Part;
}
impl Stream for u16 {
    type Part = u16;
}
struct Taken<F, I, O>(F, Option<(I, O)>);
// `u8` is no `Stream`: a taken reader of bytes reads nothing.
impl<F: Read<I, O>, I: Stream, O> Read<I, (O, I::Part)> for Taken<F, I, O> {}
trait Kind {
    fn kind(&self) -> &'static str {
        "taken"
    }
}
impl<F, I, O> Kind for Taken<F, I, O> {}
fn first(input: &mut u8) -> u8 {
    *input
}
fn slice(input: &mut &[u8]) -> u8 {
    input[0]
}
fn main() {
    println!("{}", Wrap(code).name());
    println!("{}", first.taken().kind());
    let _ = Wrap(byte);
    let reader = slice.taken();
    println!("{}", reader.0(&mut &[7u8][..]));
}
//# output
plain
taken
7
