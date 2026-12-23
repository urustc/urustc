// The metadata of every kind of wide pointer, split and joined.
//# bin main
#![feature(ptr_metadata)]
use std::{ptr, rc::{Rc, Weak}, sync::Arc, ffi::OsStr, path::Path, fmt::Debug, ptr::{Pointee, DynMetadata, NonNull}};
struct Tail<T: ?Sized> { a: u8, t: T }
trait Speak { fn say(&self) -> String; } impl Speak for u32 { fn say(&self) -> String { format!("u{self}") } } impl Speak for String { fn say(&self) -> String { self.clone() } }
fn round<T: ?Sized>(x: &T) -> &T { let p: *const T = x; let (d, m) = p.to_raw_parts(); unsafe { &*ptr::from_raw_parts(d, m) } }
const LEN: usize = ptr::metadata(&[1u8, 2, 3] as *const [u8]);
const OBJ: DynMetadata<dyn Debug> = ptr::metadata(&5u16 as &dyn Debug as *const dyn Debug);
fn main() {
  let v: Box<dyn Speak> = Box::new(String::from("hey")); println!("{}", round(&*v).say());
  let t: &Tail<dyn Speak> = &Tail { a: 1, t: 77u32 }; let r = round(t); println!("{} {}", r.a, r.t.say());
  let m = ptr::metadata(t as *const Tail<dyn Speak>); println!("{} {}", m.size_of(), m.align_of());
  println!("{} {:?} {}", round("text"), round(&[1, 2][..]), round(OsStr::new("os")).len());
  let a: Arc<OsStr> = OsStr::new("shared").into(); let b: Rc<Path> = Path::new("/x/y").into(); println!("{:?} {:?}", a, b);
  let bx: Box<dyn Speak> = Box::new(9u32); let arc: Arc<dyn Speak> = Arc::from(bx); let raw = Arc::into_raw(arc); println!("{}", unsafe { Arc::from_raw(raw) }.say());
  let weak: Weak<dyn Speak> = Rc::downgrade(&(Rc::new(String::from("w")) as Rc<dyn Speak>)); println!("{}", weak.upgrade().is_none());
  println!("{} {} {}", LEN, OBJ.size_of(), size_of::<<Tail<[u8]> as Pointee>::Metadata>());
  let nn: NonNull<dyn Speak> = NonNull::from(&5u32 as &dyn Speak); let (d, m) = nn.to_raw_parts(); println!("{}", unsafe { NonNull::<dyn Speak>::from_raw_parts(d, m).as_ref() }.say());
}
//# output
hey
1 u77
4 4
text [1, 2] 2
"shared" "/x/y"
u9
true
3 2 8
u5
