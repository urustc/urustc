// A const parameter of an impl that only an associated type's value fixes:
// the array length `N` in `S: Source<Cells = [T; N]>`.

trait Source {
    type Cells;
    fn cells(self) -> Self::Cells;
}

struct Repeat(u8);
struct Pair<'a>(&'a str, &'a str);
struct Grid;

impl Source for Repeat {
    type Cells = [u8; 3];
    fn cells(self) -> [u8; 3] {
        [self.0; 3]
    }
}

impl<'a> Source for Pair<'a> {
    type Cells = [&'a str; 2];
    fn cells(self) -> [&'a str; 2] {
        [self.0, self.1]
    }
}

impl Source for Grid {
    type Cells = [[u16; 4]; 5];
    fn cells(self) -> Self::Cells {
        [[7; 4]; 5]
    }
}

struct Reader<S>(S);

trait Last {
    type Item;
    fn last(self) -> (usize, Self::Item);
}

impl<S, T: Copy, const N: usize> Last for Reader<S>
where
    S: Source<Cells = [T; N]>,
{
    type Item = T;
    fn last(self) -> (usize, T) {
        let cells = self.0.cells();
        (N, cells[N - 1])
    }
}

trait Extent {
    fn extent(&self) -> (usize, usize);
}

impl<S, T, const N: usize, const M: usize> Extent for Reader<S>
where
    S: Source<Cells = [[T; N]; M]>,
{
    fn extent(&self) -> (usize, usize) {
        (M, N)
    }
}

// Each trait's impl for an array is selected through the other's value.
trait Size {
    type Store<T>;
}
struct Two;
impl Size for Two {
    type Store<T> = [T; 2];
}
trait Sized2 {
    type Len: Size;
}
impl<T> Sized2 for [T; 2] {
    type Len = Two;
}
trait First<T>: Sized2 {
    fn first_cell(&self) -> &T;
}
trait FirstMut<T>: First<T> {
    fn first_mut(&mut self) -> &mut T;
}
impl<T, U, const N: usize> First<T> for [T; N]
where
    Self: Sized2<Len = U>,
    U: Size<Store<T> = Self>,
{
    fn first_cell(&self) -> &T {
        &self[0]
    }
}
impl<T, U, const N: usize> FirstMut<T> for [T; N]
where
    Self: Sized2<Len = U>,
    U: Size<Store<T> = Self>,
{
    fn first_mut(&mut self) -> &mut T {
        &mut self[0]
    }
}

fn last_of<'a>(a: &'a str, b: &'a str) -> &'a str {
    Reader(Pair(a, b)).last().1
}

fn main() {
    println!("{:?} {:?}", Reader(Repeat(9)).last(), last_of("a", "b"));
    println!("{:?}", Reader(Grid).extent());
    let mut pair = [1, 2];
    *pair.first_mut() += 4;
    println!("{} {:?}", pair.first_cell(), pair);
}
