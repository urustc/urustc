// Each call fails a check inside the library, most of them in generic
// bodies, which are compiled here. The panic names the place in the library,
// is caught, and leaves the next call working.

use bins::Bins;
use std::panic;

fn attempt(name: &str, work: impl FnOnce() -> u32 + panic::UnwindSafe) {
    match panic::catch_unwind(work) {
        Ok(value) => println!("{name}: {value}"),
        Err(payload) => {
            let text = payload.downcast_ref::<String>().map(String::as_str);
            let text = text.or(payload.downcast_ref::<&str>().copied());
            println!("{name}: caught {:?}", text.unwrap());
        }
    }
}

fn main() {
    panic::set_hook(Box::new(|info| {
        let place = info.location().unwrap();
        println!("failed at {}:{}", place.line(), place.column());
    }));
    let bins = || Bins::new([3u8, 5]);
    attempt("count", || bins().count(1));
    attempt("no bin", || bins().count(2));
    attempt("share", || bins().share(0, 4));
    attempt("no whole", || bins().share(0, 0));
    attempt("fewer", || bins().fewer(1, 5));
    attempt("too few", || bins().fewer(1, 6));
    attempt("scaled", || bins().scaled(3)(1));
    attempt("too far", || bins().scaled(32)(1));
    attempt("mean", || bins::mean(vec![2u16, 4]));
    attempt("no mean", || bins::mean(Vec::<u16>::new()));
    attempt("no last", || bins::last(&[]).into());
}
