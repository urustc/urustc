// Function items of static inputs called through generic callables.
//# bin main
trait Read<I, O> {
    fn read(&mut self, input: I) -> O;
}
impl<I, O, F: FnMut(I) -> O> Read<I, O> for F {
    fn read(&mut self, input: I) -> O { self(input) }
}
fn length(s: &'static str) -> usize { s.len() }
fn same(s: &'static str) -> &'static str { s }
fn first<'a>(s: &'a str, _: &'static str) -> &'a str { &s[..1] }
fn call<A, B, F: FnOnce(A) -> B>(a: A, f: F) -> B { f(a) }
fn local() -> usize {
    let own = String::from("word");
    let n = call((own.as_str(), "x"), |(a, b)| first(a, b).len());
    n + [own.as_str()].iter().zip(["y"]).map(|(a, b)| first(a, b).len()).sum::<usize>()
}
fn kept() -> &'static str { call("kept", same) }
fn main() {
    let kinds: Vec<&'static str> = ["one", "three"].into_iter().map(same).collect();
    println!("{} {} {:?}", length.read("two"), call("four", length), kinds);
    println!("{} {} {:?}", local(), kept(), Some("x").map(length));
}
//# output
3 4 ["one", "three"]
2 kept Some(1)
