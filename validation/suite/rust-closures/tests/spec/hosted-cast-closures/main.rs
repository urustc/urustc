//! A closure that is cast to a function pointer takes its parameter types, its result and their lifetimes from the
//! cast's type, as it would from the type of a `let`.

struct Context<'a> {
    words: &'a [&'a str],
}

type Command = fn(&Context, usize) -> Option<usize>;
type Pick = for<'a> fn(&'a str, &str) -> &'a str;

// The two kinds of entry give the closure the same signature.
const COMMANDS: &[(&str, Command)] = &[
    ("length", (|context, at| Some(context.words.get(at)?.len())) as Command),
    ("total", |context, from| Some(context.words[from..].concat().len())),
];

static FIRST: fn(&[u8]) -> &u8 = (|bytes| &bytes[0]) as fn(&[u8]) -> &u8;

fn push(list: &mut Vec<u32>) -> &mut u32 {
    let add = (|list| {
        list.push(7);
        list.last_mut().unwrap()
    }) as fn(&mut Vec<u32>) -> &mut u32;
    add(list)
}

fn main() {
    let context = Context {
        words: &["one", "three"],
    };
    for (name, command) in COMMANDS {
        println!("{name}: {:?} {:?}", command(&context, 0), command(&context, 1));
    }
    println!("{}", FIRST(&[5, 6]));

    let pick = (|text, prefix| text.strip_prefix(prefix).unwrap_or(text)) as Pick;
    let rest = pick("prefix", &String::from("pre"));
    println!("{rest}");

    let mut list = vec![1];
    *push(&mut list) += 1;
    println!("{list:?}");

    let compare = ({ |x, y| x > y }) as unsafe fn(&u8, &u8) -> bool;
    // SAFETY: the closure has no conditions of its own.
    println!("{}", unsafe { compare(&2, &1) });
    let sum = (|(a, b), [c, ..]| a + b + c) as fn((u8, u8), [u8; 2]) -> _;
    println!("{}", sum((1, 2), [3, 4]));
}
