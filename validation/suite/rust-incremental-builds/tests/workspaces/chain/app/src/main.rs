//! Prints something of every kind that the crates below can change.

use std::panic::catch_unwind;

witness::compiled!();

/// A method of `Meter` itself would come before this one.
trait Read {
    fn read(&self) -> &'static str;
}

impl Read for leaf::Meter {
    fn read(&self) -> &'static str {
        "read by app"
    }
}

fn main() {
    println!("sum {} top {}", mid::sum(5), mid::top());
    println!("lengths {} {}", [0u8; mid::LIMIT].len(), [0u8; leaf::width()].len());
    println!("scale {} label {}", leaf::scale(7), leaf::label!());
    println!("note {} flavor {}", mid::note().trim(), mid::flavor());
    println!("word {} table {}", mid::word(), side::table());
    println!("names {} season {}", mid::names(), mid::season());
    println!("meter {} of {} bytes", mid::measure(8), size_of::<leaf::Meter>());
    let meter = leaf::Meter::new(6);
    println!("{}, {} at {}", Read::read(&meter), meter.read(), meter.at());
    // Their messages name the places of the panics.
    let refused = [
        catch_unwind(|| leaf::check(101)),
        catch_unwind(|| mid::check(&[1, 102])),
        catch_unwind(mid::refuse),
    ];
    println!("refused {}", refused.iter().filter(|each| each.is_err()).count());
}
