// Code after what never returns, in value and statement positions.
//# bin main
#![allow(unreachable_code, unused_variables, clippy::all)]
fn never(stop: bool) -> u32 {
    let x: u32 = if stop { return 1 } else { 2 };
    let y = loop {
        if x == 2 {
            break x + 1;
        }
        continue;
    };
    y
}
fn after() -> (u8, String) {
    let text = String::from("kept");
    let pair = (4, text);
    return pair;
    let late = String::from("never made");
    (5, late)
}
fn arms(x: Option<u32>) -> u32 {
    match x {
        Some(n) if n > 5 => panic!("large"),
        Some(n) => n,
        None => {
            let v = vec![1u32, 2];
            return v.iter().sum();
        }
    }
}
fn main() {
    println!("{} {} {:?}", never(true), never(false), after());
    println!("{} {}", arms(Some(4)), arms(None));
}
//# output
1 3 (4, "kept")
4 3
