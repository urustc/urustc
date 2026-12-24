//! `Plot for T` names `C: Plot` before the condition that decides `C`. For a
//! `T` that is no pointer nothing does, so this impl is not the one to use.

use std::ops::Deref;
use std::rc::Rc;

trait Plot {
    type Unit;

    fn plot(&self) -> String;
}

impl<C, T> Plot for T
where
    C: Plot,
    T: Deref<Target = C>,
{
    type Unit = C::Unit;

    fn plot(&self) -> String {
        "to ".to_string() + &self.deref().plot()
    }
}

struct Shift(i32);

impl Plot for Shift {
    type Unit = i32;

    fn plot(&self) -> String {
        "shift ".to_string() + &self.0.to_string()
    }
}

/// Each use of `Area` needs a proof of `P: Plot`.
struct Area<P: Plot> {
    plot: P,
    unit: Option<P::Unit>,
}

struct Chart<'a> {
    direct: &'a Area<Shift>,
    shared: Area<Rc<Shift>>,
    nested: Area<&'a Rc<Shift>>,
}

/// Here a parameter's bound says what `C` is.
struct Alias<T: Deref<Target = Shift>>(Area<T>);

#[cfg(no_pointer)]
struct Plain(Area<u8>);

#[cfg(unknown_target)]
struct Unknown<T: Deref>(Area<T>);

fn main() {
    let shift = Rc::new(Shift(3));
    let chart = Chart {
        direct: &Area { plot: Shift(1), unit: Some(4) },
        shared: Area { plot: Rc::new(Shift(2)), unit: Some(5) },
        nested: Area { plot: &shift, unit: None },
    };
    println!("{} {:?}", chart.direct.plot.plot(), chart.direct.unit);
    println!("{} {:?}", chart.shared.plot.plot(), chart.shared.unit);
    println!("{} {:?}", chart.nested.plot.plot(), chart.nested.unit);
    println!("{}", Alias(Area { plot: Box::new(Shift(6)), unit: Some(7) }).0.plot.plot());
}
