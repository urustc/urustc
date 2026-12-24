trait Source {
    type View<'a>;
}

trait Sink<V> {
    fn take(&self, view: V);
}

type Every<S> = dyn for<'a> Sink<<S as Source>::View<'a>>;

fn every<S: Source + 'static>(sink: Box<dyn Sink<S::View<'static>>>) -> Box<Every<S>> {
    sink
}

fn main() {}
