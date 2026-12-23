// A branch that dereferences to a slice meets the other branch's lifetimes.
//# bin main
struct Part<'a> { key: &'a u16 }
fn kept<'a>(q: &u16, s: &[Part<'a>]) -> &'a u16 {
    let own = vec![Part { key: q }];
    let chosen = if s.len() > 1 { s } else { &own };
    chosen[0].key
}
fn main() {}
//# error required lifetime does not outlive its target
