//! A supertrait's argument may be an associated type of the trait's parameter. Once the bound fixes that parameter, an
//! impl decides the argument: `T: Reader<Text>` assumes `T: Parse<String>`.
trait Format {
    type Input;
}

struct Text;
impl Format for Text {
    type Input = String;
}

impl<I> Format for Vec<I> {
    type Input = I;
}

trait Parse<I> {
    fn parse(&self, input: I) -> usize;
}

trait Reader<F: Format>: Parse<F::Input> + From<u8> {}

struct Scaled(usize);

impl From<u8> for Scaled {
    fn from(factor: u8) -> Scaled {
        Scaled(factor.into())
    }
}
impl Parse<String> for Scaled {
    fn parse(&self, input: String) -> usize {
        input.len() * self.0
    }
}
impl Parse<[u8; 2]> for Scaled {
    fn parse(&self, input: [u8; 2]) -> usize {
        usize::from(input[0] + input[1]) * self.0
    }
}
impl<F: Format> Reader<F> for Scaled where Scaled: Parse<F::Input> {}

fn parse_with<I, P: Parse<I>>(parser: &P, input: I) -> usize {
    parser.parse(input)
}

fn read_text<R: Reader<Text>>(factor: u8) -> usize {
    let reader = R::from(factor);
    // The parameter's type is known before the argument's conversion.
    reader.parse("four".into()) + parse_with(&reader, String::from("six"))
}

// The projection of an impl for any `Vec<I>` is decided as well.
fn read_item<I, R: Reader<Vec<I>>>(input: I) -> usize {
    R::from(2).parse(input)
}

fn main() {
    println!("{}", read_text::<Scaled>(10));
    println!("{}", read_item::<_, Scaled>([3, 4]));
}
