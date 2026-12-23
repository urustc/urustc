// The returned type gives each closure its input's type, whose lifetime is
// the function's own.

struct Label<'t>(&'t str);

fn longer<'t>(first: &'t str) -> impl Fn(Label<'t>) -> &'t str {
    move |next| if next.0.len() > first.len() { next.0 } else { first }
}

// One lifetime is the function's, the other is each call's.
fn above<'a>(least: &'a u32) -> impl for<'c> Fn(&'a u32, &'c u32) -> &'a u32 {
    move |value, scale| if *value * *scale > *least { value } else { least }
}

fn latest<'a>(first: &'a u32) -> impl FnMut(&'a [u32]) -> &'a u32 {
    let mut best = first;
    move |values| {
        for value in values {
            if *value > *best {
                best = value;
            }
        }
        best
    }
}

// The same functions as objects.
fn boxed<'a, F>(f: F) -> Box<dyn Fn(&'a u32, &u32) -> &'a u32 + 'a>
where
    F: Fn(&'a u32, &u32) -> &'a u32 + 'a,
{
    Box::new(f)
}

fn main() {
    let text = String::from("pear");
    let pick = longer(&text);
    println!("{} {}", pick(Label("fig")), pick(Label("orange")));

    let (least, value) = (10, 4);
    let check = above(&least);
    println!("{} {}", check(&value, &2), check(&value, &3));
    println!("{}", boxed(check)(&value, &3));

    let mut largest = latest(&least);
    println!("{} {}", largest(&[3, 12]), largest(&[11]));
}
