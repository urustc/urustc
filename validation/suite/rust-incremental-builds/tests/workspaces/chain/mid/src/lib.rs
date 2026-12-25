//! Uses `leaf`, and passes some of it on.

mod part;

pub use leaf::{LIMIT, Meter};
pub use part::refuse;

witness::compiled!();

#[deprecated]
fn plus(a: u32, b: u32) -> u32 {
    a + b
}

/// The compiler warns of a call here each time.
#[inline(never)]
pub fn sum(n: u32) -> u32 {
    plus(leaf::total(n), leaf::scale(n))
}

#[inline(never)]
pub fn top() -> u32 {
    leaf::largest(&[3u32, 9, 4])
}

#[inline(never)]
pub fn check(all: &[u16]) {
    leaf::check_all(all);
}

/// Holds a meter, and lets it go.
#[inline(never)]
pub fn measure(at: u32) -> u32 {
    let meter = Meter::new(at);
    meter.at()
}

#[inline(never)]
pub fn note() -> &'static str {
    include_str!("note.txt")
}

#[inline(never)]
pub fn flavor() -> &'static str {
    option_env!("FLAVOR").unwrap_or("plain")
}

#[inline(never)]
pub fn word() -> &'static str {
    words::word!()
}

#[inline(never)]
pub fn names() -> &'static str {
    words::names!()
}

#[inline(never)]
pub fn season() -> &'static str {
    words::season!()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_largest_is_found() {
        assert_eq!(super::top(), 9);
    }
}
