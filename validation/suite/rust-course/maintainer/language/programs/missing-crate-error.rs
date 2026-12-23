// A crate no library answers for is an error where it is named.
//# bin main --extern=absent
fn main() {
    absent::call();
}
//# error can't find crate for `absent`
