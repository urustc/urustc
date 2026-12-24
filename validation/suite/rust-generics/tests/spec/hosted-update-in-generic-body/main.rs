//! A struct update in a generic body takes the type of each inherited field
//! from the arguments of its base. The parameters of the struct and of the
//! function with the same position are different types here.

struct Batch<Item, Step, Extra> {
    items: Vec<Item>,
    step: Step,
    extra: Extra,
}

/// Prints its name when it is dropped.
struct Named(u32);

impl Drop for Named {
    fn drop(&mut self) {
        println!("drop {:#x}", self.0);
    }
}

/// The step is `Copy` in the function's order of parameters, not the struct's.
fn split<Step: Copy, Extra: Default, Item>(
    mut batch: Batch<Item, Step, Extra>,
    at: usize,
) -> (Batch<Item, Step, Extra>, Batch<Item, Step, Extra>) {
    let tail = batch.items.split_off(at);
    let head = Batch { extra: Extra::default(), ..batch };
    let tail = Batch { items: tail, extra: Extra::default(), ..head_step(&head) };
    (head, tail)
}

fn head_step<Extra: Default, Item, Step: Copy>(
    head: &Batch<Item, Step, Extra>,
) -> Batch<Item, Step, Extra> {
    Batch { items: Vec::new(), extra: Extra::default(), ..*head }
}

/// The base keeps the field that is written, and drops it.
fn with_step<Extra, Step, Item>(
    batch: Batch<Item, Step, Extra>,
    step: Step,
) -> Batch<Item, Step, Extra> {
    Batch { step, ..batch }
}

/// Both updates read the step, so it must be `Copy`.
#[cfg(moved_step)]
fn twice<Extra: Default, Step, Item>(
    batch: Batch<Item, Step, Extra>,
) -> [Batch<Item, Step, Extra>; 2] {
    let first = Batch { items: Vec::new(), extra: Extra::default(), ..batch };
    let second = Batch { items: Vec::new(), extra: Extra::default(), ..batch };
    [first, second]
}

fn main() {
    let batch = Batch { items: vec!["a", "b", "c"], step: 0x1_0000_0002_u64, extra: 'x' };
    let (head, tail) = split(batch, 1);
    println!("{:?} {:#x} {:?}", head.items, head.step, head.extra);
    println!("{:?} {:#x} {:?}", tail.items, tail.step, tail.extra);

    let batch = Batch { items: vec![1_u8], step: Named(0x1111), extra: Named(0x2222) };
    let batch = with_step(batch, Named(0x3333));
    println!("{:?} {:#x} {:#x}", batch.items, batch.step.0, batch.extra.0);
}
