/// The result may use both references, whatever the body returns.
pub fn both(first: &u32, second: &u32) -> impl Copy {
    (*first, *second)
}
