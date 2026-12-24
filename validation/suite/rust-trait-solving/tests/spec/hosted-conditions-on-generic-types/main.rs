//! `Cell for A` asks for a scale whose `Step` is `Even`. A generic scale whose
//! impl gives another `Step` for every parameter can have its own `Cell`.

struct Even;
struct Uneven;

trait Scale {
    type Step;
}

trait Cell {
    fn cell(&self) -> String;
}

impl<A: Scale<Step = Even>> Cell for A {
    fn cell(&self) -> String {
        "even".to_string()
    }
}

struct Linear<T>(T);

impl<T> Scale for Linear<T> {
    type Step = Even;
}

struct Months<T>(T);

impl<T: Clone> Scale for Months<T> {
    #[cfg(not(even_months))]
    type Step = Uneven;
    #[cfg(even_months)]
    type Step = Even;
}

impl<T: ToString> Cell for Months<T> {
    fn cell(&self) -> String {
        "month of ".to_string() + &self.0.to_string()
    }
}

/// The step of `Log<Linear<T>>` is known after two impls.
struct Log<A>(A);

impl<A: Scale> Scale for Log<A> {
    type Step = [A::Step; 2];
}

impl<T: ToString> Cell for Log<Linear<T>> {
    fn cell(&self) -> String {
        "log of ".to_string() + &self.0.0.to_string()
    }
}

/// This step is a parameter, so it may be `Even`.
struct Nested<S>(S);

impl<S> Scale for Nested<S> {
    type Step = S;
}

#[cfg(any_step)]
impl<S> Cell for Nested<S> {
    fn cell(&self) -> String {
        "nested".to_string()
    }
}

#[cfg(not(any_step))]
impl<S> Cell for Nested<Option<S>> {
    fn cell(&self) -> String {
        "nested option".to_string()
    }
}

fn main() {
    println!("{}", Linear(1).cell());
    println!("{}", Months("May").cell());
    println!("{}", Log(Linear(2)).cell());
    println!("{}", Nested(Even).cell());
    println!("{}", Nested(Some(3)).cell());
}
