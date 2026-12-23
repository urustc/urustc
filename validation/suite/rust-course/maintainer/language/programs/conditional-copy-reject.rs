// A value whose Copy condition is not met moves.
//# bin main
trait Marker {}
struct Pool<R>(R);
impl<R: Marker + Copy> Copy for Pool<R> {}
impl<R: Marker + Copy> Clone for Pool<R> { fn clone(&self) -> Self { *self } }
fn eat<R>(_: Pool<R>) {}
fn twice<R: Copy>(p: Pool<R>) { eat(p); eat(p) }
fn main() { twice(Pool(1)); }
//# error local may be uninitialized or moved at this read
