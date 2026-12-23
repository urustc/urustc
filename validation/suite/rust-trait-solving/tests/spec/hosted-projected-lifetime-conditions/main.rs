// An implementation's `S::Item: 'a` is about the item the stream really has.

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

struct Copied<'v>(Each<'v>);
impl Stream for Copied<'_> {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        match self.0.next() {
            Some(&item) => Some(item),
            None => None,
        }
    }
}

struct Keep<S>(S);
trait Last {
    type Out;
    fn last(self) -> Option<Self::Out>;
}
impl<S: Stream> Last for Keep<S>
where
    S::Item: 'static,
{
    type Out = S::Item;
    fn last(mut self) -> Option<S::Item> {
        let mut last = None;
        while let Some(item) = self.0.next() {
            last = Some(item);
        }
        last
    }
}

struct Within<'a, S>(S, &'a str);
trait Count {
    fn count(&mut self) -> String;
}
impl<'a, S: Stream> Count for Within<'a, S>
where
    S::Item: 'a,
{
    fn count(&mut self) -> String {
        let mut count = 0;
        while self.0.next().is_some() {
            count += 1;
        }
        format!("{} {}", count, self.1)
    }
}

struct Counted<T: Count>(T);

fn forward<'a, S: Stream>(stream: S, name: &'a str) -> String
where
    S::Item: 'a,
{
    let mut counted: Counted<Within<'a, S>> = Counted(Within(stream, name));
    counted.0.count()
}

fn last_of<S: Stream>(stream: S) -> Option<S::Item>
where
    S::Item: 'static,
{
    Keep(stream).last()
}

fn main() {
    let values = [3, 5, 8];
    // The stream borrows a local array, its items do not.
    println!("{:?}", Keep(Copied(Each(&values))).last());
    println!("{:?}", last_of(Copied(Each(&values))));
    // These items borrow from the array, for as long as the name is used.
    let name = String::from("items");
    println!("{}", Within(Each(&values), &name).count());
    println!("{}", forward(Each(&values[1..]), &name));
}
