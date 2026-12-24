//! `dyn Solid` meets what its supertrait `Shape` requires in turn: `Debug`, `Send` and `Sync`. This crate reaches `Solid`
//! first, so the metadata names `dyn Solid` in `Shape`'s method while both traits are still being read.
use shapes::Solid;

#[derive(Debug)]
struct Parcel {
    content: Box<dyn Solid>,
}

fn main() {
    let parcel = Parcel { content: shapes::cube(3) };
    println!("{parcel:?} {:?}", parcel.content.as_solid());
    // The object crosses to another thread.
    let volume = std::thread::spawn(move || parcel.content.volume()).join().unwrap();
    println!("{volume}");
}
