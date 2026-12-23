// An adapter over a closure called once is no iterator: its next method does not apply.
//# bin main
fn main() {
    let name = String::from("a");
    let names = [1u8, 2].into_iter().map(move |_| name);
    println!("{}", names.count());
}
//# error no applicable method for this receiver
