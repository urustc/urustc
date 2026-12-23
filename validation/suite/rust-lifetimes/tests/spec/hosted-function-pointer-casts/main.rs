// A function pointer can be cast to its own type. The cast is a coercion: it
// may rename or choose the pointer's lifetimes, fill in types that are left
// out, and make a safe pointer `unsafe`.

type Pick = for<'a> fn(&'a [u8]) -> &'a u8;

fn first(values: &[u8]) -> &u8 {
    &values[0]
}

fn last(values: &[u8]) -> &u8 {
    &values[values.len() - 1]
}

fn double(n: u32) -> u32 {
    n * 2
}

fn chosen(from_end: bool) -> Pick {
    let pick: Pick = if from_end { last } else { first };
    pick as for<'b> fn(&'b [u8]) -> &'b u8
}

fn for_one<'a>(pick: Pick, values: &'a [u8]) -> &'a u8 {
    let pick = pick as fn(&'a [u8]) -> &'a u8;
    pick(values)
}

fn longest(keep: fn(&'static [u8]) -> &'static u8) -> &'static u8 {
    let keep = keep as fn(&'static [u8]) -> &'static u8;
    keep(&[7, 8, 9])
}

fn main() {
    let values = [1, 2, 3];
    println!("{} {}", chosen(false)(&values), chosen(true)(&values));
    println!("{} {}", for_one(first, &values), for_one(chosen(true), &values));
    println!("{}", longest(chosen(true) as fn(&'static [u8]) -> &'static u8));

    let double: fn(u32) -> u32 = double;
    let inferred = double as fn(_) -> _;
    let checked = double as unsafe fn(u32) -> u32;
    // SAFETY: `double` is a safe function.
    println!("{} {}", inferred(4u32), unsafe { checked(5) });
    println!("{}", (double as fn(u32) -> u32) as usize == inferred as usize);
}
