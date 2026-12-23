// A reference index coerces to the input of the base's Index implementation.
//# bin main
use std::collections::{BTreeMap, HashMap};
use std::ops::{Index, IndexMut};
struct T(Vec<(String, u32)>);
impl Index<&str> for T { type Output = u32; fn index(&self, k: &str) -> &u32 { &self.0.iter().find(|(x, _)| x == k).unwrap().1 } }
impl IndexMut<&str> for T { fn index_mut(&mut self, k: &str) -> &mut u32 { &mut self.0.iter_mut().find(|(x, _)| x == k).unwrap().1 } }
struct U; impl Index<&u8> for U { type Output = str; fn index(&self, k: &u8) -> &str { if *k == 1 { "one" } else { "other" } } }
impl Index<&str> for U { type Output = u8; fn index(&self, k: &str) -> &u8 { if k == "a" { &1 } else { &2 } } }
fn main() {
    let mut t = T(vec![("a".to_string(), 1), ("b".to_string(), 2)]);
    let k = String::from("b"); let kr = &k;
    println!("{} {} {}", t[&k], t[kr], t["a"]);
    t[&k] += 5; t[&*k] += 1; println!("{}", t[&&*k]);
    let u = U; println!("{} {} {}", &u[&1], u["a"], u[k.as_str()]);
    let mut m = HashMap::new(); m.insert(k.clone(), 3); println!("{} {}", m[&k], m["b"]);
    let b: BTreeMap<u8, &str> = [(1, "x")].into(); println!("{}", b[&1]);
    let bx = Box::new(T(vec![("z".to_string(), 9)])); let z = String::from("z"); println!("{}", bx[&z]);
    let v = vec![vec![1, 2], vec![3]]; let i = &1usize; println!("{:?} {}", v[*i], &v[0][1..].len());
}
//# output
2 2 1
8
one 1 2
3 3
x
9
[3] 1
