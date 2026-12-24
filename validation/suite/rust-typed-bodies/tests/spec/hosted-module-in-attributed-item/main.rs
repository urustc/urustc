//! An attribute macro takes its item away with every module inside it, and its
//! output brings back what it keeps. Other modules are not affected.

// Not part of a normal build, and neither is `expected`.
#[test]
fn counts_words() {
    mod expected {
        pub(super) const WORDS: usize = 2;
    }
    assert_eq!(words::count("two words"), expected::WORDS);
}

// The derive returns the type with the module in its length.
#[derive(Clone, Debug)]
struct Line {
    words: [u8; {
        mod limits {
            pub(super) const LONGEST: usize = 3;
        }
        limits::LONGEST
    }],
}

fn longest(line: &Line) -> u8 {
    mod start {
        pub(super) fn value() -> u8 {
            1
        }
    }
    line.words.iter().copied().fold(start::value(), u8::max)
}

mod words {
    pub(crate) fn count(text: &str) -> usize {
        separators::split(text).count()
    }

    mod separators {
        pub(super) fn split(text: &str) -> impl Iterator<Item = &str> {
            text.split(' ')
        }
    }
}

fn main() {
    let line = Line { words: [3, 5, 4] };
    println!("{} {:?}", longest(&line), line.clone());
    println!("{}", words::count("a line of words"));
}
