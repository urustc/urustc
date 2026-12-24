//! A crate that uses `shapes` for itself and passes some of it on.

#[inline]
pub fn count_twice() -> u32 {
    shapes::count();
    shapes::count()
}

pub fn quadruple(x: u32) -> u32 {
    shapes::double(shapes::double(x))
}
