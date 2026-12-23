//# bin main
fn main() {
    let mut s = String::from("abc");
    s.replace_first("a", "bc");
}
//# error use of unstable library API requires feature `string_replace_in_place`
