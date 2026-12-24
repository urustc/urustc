// `Pair<T, U>` holds a `U`, so some instance needs a destructor and the
// `const fn` may not drop it.
use std::marker::PhantomData;

struct Pair<T, U>(PhantomData<T>, Option<U>);

const fn tag_only<T>(_pair: Pair<T, u8>) {}

const fn holds<U>(_pair: Pair<u8, U>) {}

fn main() {
    tag_only::<String>(Pair(PhantomData, None));
    holds::<String>(Pair(PhantomData, None));
}
