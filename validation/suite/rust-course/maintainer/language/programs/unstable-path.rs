//# bin main
fn main() {
    let f = <std::vec::IntoIter<u8> as Iterator>::intersperse;
    f(vec![1u8].into_iter(), 2);
}
//# error use of unstable library API requires feature `iter_intersperse`
