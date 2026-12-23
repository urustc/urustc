// A closure called once, passed where one is called again.
//# bin main
fn main() {
    let name = String::from("a");
    let _names = [1u8, 2].into_iter().map(move |_| name);
}
//# error trait obligation requires an unambiguous matching assumption or implementation
