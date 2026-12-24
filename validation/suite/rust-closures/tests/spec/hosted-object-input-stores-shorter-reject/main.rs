// The input of the closure is `&mut Line<'a>`: the call decides `M`, and
// `'a` in it stays the function's. A text with another lifetime does not
// fit there.

struct Line<'a> {
    text: &'a str,
}

fn change<M>(mut value: M, action: &dyn Fn(&mut M)) -> M {
    action(&mut value);
    value
}

fn replaced<'a, 'b>(line: Line<'a>, other: &'b str) -> Line<'a> {
    change(line, &|line| line.text = other)
}

fn main() {
    println!("{}", replaced(Line { text: "one" }, "two").text);
}
