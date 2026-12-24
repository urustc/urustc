//! A type has one identity in every crate, and two types never share one.

use handlers::{Codec, Entry, Handler, Host, entry, identity, run};
use std::any::{Any, TypeId};

struct Program;

impl Host for Program {
    fn name(&self) -> String {
        "main".to_owned()
    }
}

fn count(_: &dyn Host, words: &[&str]) -> String {
    format!("{} words", words.len())
}

const COUNT: Entry = entry(&(count as Handler));
static TOTAL: u32 = 3;

/// The library's object types, each list written in another order.
fn objects() -> [TypeId; 6] {
    [
        TypeId::of::<dyn Host>(),
        TypeId::of::<Box<dyn Host + Send>>(),
        TypeId::of::<dyn Send + Unpin + Host + Sync>(),
        TypeId::of::<dyn Codec<u8, Out = u32, In = u16>>(),
        TypeId::of::<dyn Fn(&dyn Host) -> Box<dyn Any + Send>>(),
        TypeId::of::<dyn Iterator<Item = u8> + Send>(),
    ]
}

/// Which of the library's values have the type of `mine`.
fn like<T: 'static>(_: &T) -> Vec<bool> {
    let values = handlers::unnamed();
    values.iter().map(|value| value.is::<T>()).collect()
}

fn main() {
    let words = ["left", "right"];
    for entry in [handlers::GREET, COUNT, Entry(&TOTAL)] {
        println!("{:?}", run(entry, &Program, &words));
    }
    println!("{}", COUNT.0.is::<fn(&dyn Host, &[&str]) -> String>());

    println!("{}", objects() == handlers::objects());
    let object = TypeId::of::<dyn Host + Send>();
    println!("{}", objects().contains(&object));

    let number = 9;
    println!("{:?}", like(&|| 1));
    println!("{:?}", like(&move || number));
    println!("{:?}", like(&async { 2 }));
    println!("{:?}", like(&handlers::counter()));
    println!("{}", identity(&handlers::counter()) == identity(&handlers::counter()));
}
