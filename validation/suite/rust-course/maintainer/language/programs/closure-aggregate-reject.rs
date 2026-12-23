// The lifetime of a struct a closure builds is its field's.
//# bin main
struct Held<'a> { data: &'a [u8] }
fn held(d: &[u8]) -> Held<'static> { Some(d).map(|data| Held { data }).unwrap() }
fn main() { println!("{}", held(&[1, 2]).data.len()); }
//# error required lifetime does not outlive its target
