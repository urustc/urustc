//! Two implementations leave the parameter to the argument, whose reference
//! moves into it.
trait Source<B> {
    fn fill(&mut self, into: B) -> usize;
}

struct Bytes(u8);

impl<'b> Source<&'b mut Vec<u8>> for Bytes {
    fn fill(&mut self, into: &'b mut Vec<u8>) -> usize {
        into.push(self.0);
        into.len()
    }
}

impl Source<u8> for Bytes {
    fn fill(&mut self, into: u8) -> usize {
        usize::from(into)
    }
}

fn twice(bytes: &mut Bytes, into: &mut Vec<u8>) -> usize {
    bytes.fill(into);
    bytes.fill(into)
}

fn main() {
    println!("{}", twice(&mut Bytes(1), &mut Vec::new()));
}
