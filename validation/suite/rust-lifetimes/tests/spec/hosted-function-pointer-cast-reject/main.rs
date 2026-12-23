// The cast cannot make up a longer lifetime for the result.

fn kept<'a>(pick: fn(&'a [u8]) -> &'a u8) -> fn(&'a [u8]) -> &'static u8 {
    pick as fn(&'a [u8]) -> &'static u8
}

fn main() {
    println!("{}", kept(|values| &values[0])(&[1]));
}
