//# bin main
const fn view(v: &Vec<u8>) -> &[u8] {
    v
}
fn main() {
    println!("{:?}", view(&vec![1]));
}
//# error use of unstable library API requires feature `const_convert`
