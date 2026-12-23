//! `#[used]` belongs to a static.
#[used]
fn helper() {}

fn main() {
    helper();
}
