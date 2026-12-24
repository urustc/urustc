//! `Clone` and `Copy` can be implemented for a type built from a generic
//! trait's object or from a function pointer.
trait Rule<T> {
    fn check(&self, value: &T) -> bool;
    fn boxed(&self) -> Box<dyn Rule<T>>;
}

impl<T> Clone for Box<dyn Rule<T>> {
    fn clone(&self) -> Self {
        (**self).boxed()
    }
}

#[derive(Clone)]
struct AtLeast(u32);

impl Rule<u32> for AtLeast {
    fn check(&self, value: &u32) -> bool {
        *value >= self.0
    }
    fn boxed(&self) -> Box<dyn Rule<u32>> {
        Box::new(self.clone())
    }
}

/// Derived from the implementation above.
#[derive(Clone)]
struct Named {
    name: &'static str,
    rule: Box<dyn Rule<u32>>,
}

struct Step<F>(F);

impl<T> Clone for Step<fn(T) -> T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Step<fn(T) -> T> {}

fn main() {
    let rules = vec![Named { name: "adult", rule: Box::new(AtLeast(18)) }];
    let copies = rules.clone();
    drop(rules);
    for Named { name, rule } in copies {
        println!("{name} {} {}", rule.check(&17), rule.check(&18));
    }

    let step: Step<fn(u8) -> u8> = Step(|n| n + 1);
    let again = step;
    println!("{}", (step.0)((again.0)(1)));
}
