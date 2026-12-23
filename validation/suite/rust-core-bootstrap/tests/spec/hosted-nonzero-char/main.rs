use std::mem::size_of;
use std::num::NonZero;

type Mark = NonZero<char>;

const STAR: Option<Mark> = Mark::new('*');
const NONE: Option<Mark> = Mark::new('\0');

enum Token {
    Mark(Mark),
    Space,
    End,
}

fn token(c: char) -> Token {
    match Mark::new(c) {
        None => Token::End,
        Some(mark) if mark.get().is_whitespace() => Token::Space,
        Some(mark) => Token::Mark(mark),
    }
}

fn nested(c: Option<char>) -> Option<Option<Mark>> {
    c.map(Mark::new)
}

fn main() {
    println!("{STAR:?} {NONE:?}");
    println!(
        "{} {} {}",
        size_of::<Option<Mark>>(),
        size_of::<Option<Option<Mark>>>(),
        size_of::<Token>()
    );
    for c in ['a', ' ', '\0', char::MAX] {
        match token(c) {
            Token::Mark(mark) => println!("mark {mark:?}"),
            Token::Space => println!("space"),
            Token::End => println!("end"),
        }
    }
    for c in [None, Some('\0'), Some('é')] {
        println!("{:?}", nested(c));
    }
    println!("{}", Mark::new('b') > Mark::new('a'));
}
