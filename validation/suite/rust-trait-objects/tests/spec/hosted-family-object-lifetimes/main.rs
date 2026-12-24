//! An object for every lifetime of an associated type is one for any single
//! lifetime.

trait Source {
    type View<'a>;
    fn view<'a>(text: &'a str) -> Self::View<'a>;
}

struct Upper;

impl Source for Upper {
    type View<'a> = Option<&'a str>;
    fn view<'a>(text: &'a str) -> Option<&'a str> {
        text.strip_prefix('#')
    }
}

trait Sink<V> {
    fn take(&self, view: V) -> V;
}

struct Same;

impl<V> Sink<V> for Same {
    fn take(&self, view: V) -> V {
        view
    }
}

type Every<S> = dyn for<'a> Sink<<S as Source>::View<'a>>;
type One<'v, S> = dyn Sink<<S as Source>::View<'v>>;

fn one<'v, S: Source + 'static>(sink: &'v Every<S>) -> &'v One<'v, S> {
    sink
}

fn boxed<S: Source + 'static>(sink: Box<Every<S>>) -> Box<One<'static, S>> {
    sink
}

fn main() {
    let text = String::from("#title");
    println!("{:?}", one::<Upper>(&Same).take(Upper::view(&text)));
    println!("{:?}", boxed::<Upper>(Box::new(Same)).take(Upper::view("none")));
}
