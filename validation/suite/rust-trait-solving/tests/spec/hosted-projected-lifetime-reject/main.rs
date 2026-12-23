// The stream's items borrow from a local array, so they are not `'static`.

trait Stream {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

struct Each<'v>(&'v [u32]);
impl<'v> Stream for Each<'v> {
    type Item = &'v u32;
    fn next(&mut self) -> Option<&'v u32> {
        match self.0.split_first() {
            Some((first, rest)) => {
                self.0 = rest;
                Some(first)
            }
            None => None,
        }
    }
}

struct Keep<S>(S);
trait First {
    fn first(self) -> bool;
}
impl<S: Stream> First for Keep<S>
where
    S::Item: 'static,
{
    fn first(mut self) -> bool {
        self.0.next().is_some()
    }
}

fn main() {
    let values = [3, 5, 8];
    println!("{}", Keep(Each(&values)).first());
}
