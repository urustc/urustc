#[unsafe(no_mangle)]
pub fn count(bytes: &[u8]) -> usize {
    bytes.len()
}

struct Other;
impl Other {
    fn len(&self) -> usize {
        17
    }
}

fn main() {
    let values = [0; 6];
    let indirect: fn(&[u8]) -> usize = <[u8]>::len;
    let units: &[()] = &[(); 4];
    let mut calls = 0;
    let size = {
        calls += 1;
        &values[2..]
    }
    .len();
    println!(
        "{} {} {} {} {} {} {}",
        count(&values),
        count(&[]),
        indirect(&values[1..]),
        units.len(),
        Other.len(),
        size,
        calls
    );
}
