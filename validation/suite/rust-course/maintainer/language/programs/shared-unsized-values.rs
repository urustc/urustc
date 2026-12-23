// `Arc` and `Rc` of values whose size their pointer's metadata gives.
//# bin main
use std::ffi::{OsStr, OsString};
use std::fmt::Display;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

struct Loud(&'static str);
impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}
trait Named {
    fn name(&self) -> String;
}
impl Named for Loud {
    fn name(&self) -> String {
        self.0.to_uppercase()
    }
}

fn main() {
    let a: Arc<dyn Named> = Arc::new(Loud("a"));
    let b = Arc::clone(&a);
    drop(a);
    println!("{} {}", b.name(), Arc::strong_count(&b));
    drop(b);
    let r: Rc<dyn Display> = Rc::new(1u128 << 100);
    println!("{r} {}", size_of_val(&*r));
    let s: Rc<OsStr> = Rc::from(OsString::from("os"));
    let p: Arc<Path> = Arc::from(Path::new("/x/y"));
    println!("{:?} {} {:?}", s, size_of_val(&*s), p.file_name());
    let list: Arc<[Loud]> = Arc::new([Loud("0"), Loud("1")]);
    let weak = Arc::downgrade(&list);
    println!("{} {}", list.len(), weak.upgrade().is_some());
    drop(list);
    println!("{}", weak.upgrade().is_none());
}
//# output
A 1
drop a
1267650600228229401496703205376 16
"os" 2 Some("y")
2 true
drop 0
drop 1
true
