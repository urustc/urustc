//! The supertrait of an object's trait may take an associated type of the trait's argument, which an impl decides:
//! `dyn Reader<Text>` has the methods of `Parse<String>` and is upcast to `dyn Parse<String>`.
trait Format {
    type Input;
}

struct Text;
impl Format for Text {
    type Input = String;
}

struct Number;
impl Format for Number {
    type Input = u16;
}

trait Parse<I> {
    fn parse(&self, input: I) -> usize;
    fn name(&self) -> &str {
        "plain"
    }
}

// Two applications of one supertrait are two parts of the method table.
trait Reader<F: Format>: Parse<u8> + Parse<F::Input> {
    fn factor(&self) -> usize;
}

struct Scaled(usize);

impl Parse<u8> for Scaled {
    fn parse(&self, input: u8) -> usize {
        usize::from(input) * self.0
    }
}
impl Parse<String> for Scaled {
    fn parse(&self, input: String) -> usize {
        input.len() * self.0
    }
    fn name(&self) -> &str {
        "scaled"
    }
}
impl Parse<u16> for Scaled {
    fn parse(&self, input: u16) -> usize {
        usize::from(input) + self.0
    }
}
impl Reader<Number> for Scaled {
    fn factor(&self) -> usize {
        0
    }
}
impl Reader<Text> for Scaled {
    fn factor(&self) -> usize {
        self.0
    }
}

trait Lines<F: Format>: Iterator<Item = F::Input> {}
impl<F: Format, I: Iterator<Item = F::Input>> Lines<F> for I {}

fn read(reader: &dyn Reader<Text>) -> usize {
    reader.parse(String::from("four")) + reader.parse(2u8) + reader.factor()
}

fn text_parser(reader: Box<dyn Reader<Text>>) -> Box<dyn Parse<String>> {
    reader
}

// Here a bound decides the associated type, and no impl does.
fn read_number<F: Format<Input = u16>>(reader: &dyn Reader<F>) -> usize {
    let parser: &dyn Parse<u16> = reader;
    reader.parse(300u16) + parser.parse(5)
}

fn longest(lines: &mut dyn Lines<Text>) -> Option<usize> {
    lines.map(|line| line.len()).max()
}

fn main() {
    println!("{}", read(&Scaled(100)));
    let parser = text_parser(Box::new(Scaled(3)));
    println!("{} {}", parser.name(), parser.parse("abc".into()));
    println!("{}", read_number::<Number>(&Scaled(1)));
    println!("{:?}", longest(&mut ["a", "bcd", "ef"].map(String::from).into_iter()));
}
