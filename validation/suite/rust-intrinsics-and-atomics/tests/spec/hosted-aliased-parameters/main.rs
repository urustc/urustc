#![feature(unsafe_pinned)]
// Which `&mut` arguments nothing else reaches. The pinned types are another
// crate's, and this one never names `Unpin`.
use nodes::{Node, Row, Slot, Stubborn};
use std::marker::PhantomPinned;
use std::pin::UnsafePinned;

/// Reads through `other` on both sides of a write through `at`, then writes
/// through `other` between a write and a read through `at`.
macro_rules! crossed {
    ($name:ident, $of:ty, $at:ident => $value:expr) => {
        #[unsafe(no_mangle)]
        #[inline(never)]
        fn $name($at: &mut $of, other: *mut u64) -> [u64; 3] {
            unsafe {
                let before = *other;
                $value = before + 1;
                let between = *other;
                *other = between * 10;
                [before, between, $value]
            }
        }
    };
}

crossed!(node, Node, at => at.value);
crossed!(stubborn, Stubborn, at => at.node.value);
crossed!(slot, Slot, at => *at.shared.get_mut_unchecked());
crossed!(in_tuple, (u8, Node), at => at.1.value);
crossed!(in_array, [Node; 2], at => at[1].value);
crossed!(in_row, Row<Node>, at => at.part.value);
crossed!(beside, Row<Option<PhantomPinned>>, at => at.value);
crossed!(cell, UnsafePinned<u64>, at => *at.get_mut_unchecked());

/// These take what no one else reaches.
#[unsafe(no_mangle)]
#[inline(never)]
fn row(at: &mut Row<Option<Box<u64>>>, other: &mut u64) -> u64 {
    let before = *other;
    at.value += 1;
    before + *other
}
#[unsafe(no_mangle)]
#[inline(never)]
fn list(at: &mut Vec<Node>, other: &mut u64) -> u64 {
    *other += at.len() as u64;
    at.clear();
    *other
}

fn node_of(value: u64) -> Node {
    Node { value, pin: PhantomPinned }
}

fn captured() -> [u64; 3] {
    #[inline(never)]
    fn run<F: FnMut(*mut u64) -> [u64; 3]>(f: &mut F, other: *mut u64) -> [u64; 3] {
        f(other)
    }
    let mut own = node_of(5);
    let mut f = move |other: *mut u64| {
        // The first call tells the caller where the capture is.
        if other.is_null() {
            return [&raw mut own.value as u64, 0, 0];
        }
        node(&mut own, other)
    };
    let at = run(&mut f, std::ptr::null_mut())[0];
    run(&mut f, at as *mut u64)
}

fn main() {
    let mut a = node_of(1);
    let other = &raw mut a.value;
    println!("{:?}", node(&mut a, other));
    let mut b = Stubborn { node: node_of(2) };
    let other = &raw mut b.node.value;
    println!("{:?}", stubborn(&mut b, other));
    let mut c = Slot { key: 9, shared: UnsafePinned::new(3) };
    let other = c.shared.get();
    println!("{:?} {}", slot(&mut c, other), c.key);
    let mut d = (1, node_of(4));
    let other = &raw mut d.1.value;
    println!("{:?} {}", in_tuple(&mut d, other), d.0);
    let mut e = [node_of(0), node_of(5)];
    let other = &raw mut e[1].value;
    println!("{:?}", in_array(&mut e, other));
    let mut f = Row { value: 7, part: node_of(6) };
    let other = &raw mut f.part.value;
    println!("{:?} {}", in_row(&mut f, other), f.value);
    let mut g = Row { value: 7, part: None };
    let other = &raw mut g.value;
    println!("{:?} {}", beside(&mut g, other), g.part.is_none());
    let mut h = UnsafePinned::new(8);
    let other = h.get();
    println!("{:?}", cell(&mut h, other));
    println!("{:?}", captured());
    let mut plain = Row { value: 1, part: Some(Box::new(2)) };
    println!("{} {}", row(&mut plain, &mut 20), plain.value);
    println!("{}", list(&mut vec![a, node_of(1)], &mut 30));
}
