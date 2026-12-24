//! An argument coerces to the type its parameter has once the call's bounds
//! are asked. Where the only implementation, or the function passed beside it,
//! makes a parameter `&mut T`, the call reborrows the argument and the caller
//! goes on using it.
trait Source<B> {
    fn fill(&mut self, into: B) -> usize;
}

struct Bytes(Vec<u8>);

impl<'b> Source<&'b mut Vec<u8>> for Bytes {
    fn fill(&mut self, into: &'b mut Vec<u8>) -> usize {
        into.extend(self.0.pop());
        into.len()
    }
}

struct Reader<R> {
    inner: R,
}

impl<R> Reader<R> {
    fn event<B>(&mut self, into: B) -> usize
    where
        R: Source<B>,
    {
        self.inner.fill(into)
    }
}

impl Reader<Bytes> {
    fn events(&mut self, into: &mut Vec<u8>) -> usize {
        let mut count = 0;
        loop {
            into.clear();
            if self.event(into) == 0 {
                return count;
            }
            count += 1;
        }
    }
}

fn call<F: FnMut(A) -> usize, A>(mut f: F, argument: A) -> usize {
    f(argument)
}

fn grow(all: &mut Vec<u8>) -> usize {
    all.push(7);
    all.len()
}

fn total(all: &[u8]) -> usize {
    all.iter().map(|&one| usize::from(one)).sum()
}

fn calls(all: &mut Vec<u8>) -> usize {
    let twice = |all: &mut Vec<u8>| grow(all) + grow(all);
    call(grow, all);
    call(twice, all);
    let pointer: fn(&mut Vec<u8>) -> usize = grow;
    call(pointer, all) + call(total, all)
}

fn main() {
    let mut reader = Reader { inner: Bytes(vec![1, 2, 3]) };
    println!("{}", reader.events(&mut Vec::new()));
    println!("{}", calls(&mut vec![1]));
}
