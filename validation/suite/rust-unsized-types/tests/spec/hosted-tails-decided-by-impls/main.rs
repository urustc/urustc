//! The last field of a struct can be a projection. The type that an impl
//! gives it decides whether the struct is sized and what a pointer to the
//! struct carries, as if the field were written with that type.

use std::fmt::Debug;
use std::mem::{ManuallyDrop, MaybeUninit};

/// The same storage without a requirement on its contents.
trait Storage {
    type Raw: ?Sized;
}

impl<T> Storage for [T] {
    type Raw = [MaybeUninit<T>];
}

impl Storage for u32 {
    type Raw = MaybeUninit<u32>;
}

/// The type of the last field of `Self`.
trait Tail {
    type Type: ?Sized;
}

struct Packet<const HEAD: usize>;

impl<const HEAD: usize> Tail for Packet<HEAD> {
    type Type = [u16];
}

#[repr(C)]
struct Row(u8, <[u16] as Storage>::Raw);

/// `Row` decides that this struct is unsized.
#[repr(C)]
struct Titled(u32, <Row as Tail>::Type);

impl Tail for Row {
    type Type = Row;
}

#[repr(C)]
struct Single(u8, <u32 as Storage>::Raw);

#[repr(C)]
struct RawPacket<const HEAD: usize>([u8; HEAD], ManuallyDrop<Raw<HEAD>>);

type Raw<const HEAD: usize> = <<Packet<HEAD> as Tail>::Type as Storage>::Raw;

/// Both pointers carry the number of elements, whatever `HEAD` is.
fn raw_packet<const HEAD: usize>(words: *mut [u16]) -> *mut RawPacket<HEAD> {
    let raw = words as *mut Raw<HEAD>;
    raw as *mut RawPacket<HEAD>
}

/// Sized or not, as `T` says.
#[repr(C)]
struct Keyed<T: Tail>(u8, T::Type);

/// It ends with an instance that is unsized.
#[repr(C)]
struct Sheet(u32, Keyed<Packet<0>>);

struct Shown;

impl Tail for Shown {
    type Type = dyn Debug;
}

#[repr(C)]
struct Named<T: ?Sized>(u8, T);

#[repr(C)]
struct NamedShown(Named<<Shown as Tail>::Type>);

/// A slice's pointer has no vtable.
#[cfg(other_metadata)]
fn shown(words: *mut [u16]) -> *mut NamedShown {
    words as *mut NamedShown
}

#[cfg(unsized_value)]
fn option(_: Option<Row>) {}

#[repr(align(8))]
struct Space([u16; 16]);

fn main() {
    let mut space = Space(std::array::from_fn(|at| at as u16));
    let words: *mut [u16] = &mut space.0[..4];

    let row = words as *mut Row;
    let titled = row as *mut Titled;
    println!("{} {}", size_of::<&Row>(), size_of::<Option<&Titled>>());
    println!("{} {}", unsafe { size_of_val(&*row) }, align_of::<Single>());
    println!("{}", unsafe { size_of_val(&(*titled).1) });
    println!("{}", (titled as *mut [u16]).len());
    println!("{} {}", size_of::<Single>(), size_of::<&Single>());

    let first = unsafe { &(*row).1[0] };
    println!("{}", unsafe { first.assume_init() });

    let packet = raw_packet::<3>(words);
    println!("{}", unsafe { size_of_val(&*packet) });
    println!("{}", unsafe { (&(*packet).1).len() });

    let sheet = words as *mut Sheet;
    println!("{} {}", unsafe { size_of_val(&(*sheet).1) }, size_of_val(&sheet));

    let named: Box<Named<dyn Debug>> = Box::new(Named(1, [7_u64, 8]));
    let named = Box::into_raw(named) as *mut NamedShown;
    unsafe {
        println!("{} {:?}", size_of_val(&*named), &(*named).0.1);
        drop(Box::from_raw(named));
    }

    // A tuple can end with such a field too.
    let pair = words as *mut (u32, Row);
    println!("{} {}", unsafe { size_of_val(&(*pair).1) }, size_of_val(&pair));
    let pair = words as *mut (u8, <[u16] as Storage>::Raw);
    println!("{} {}", unsafe { size_of_val(&*pair) }, unsafe { align_of_val(&*pair) });
}
