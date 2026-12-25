//! The registration of benchmarks and their execution.

#[cfg(not(feature = "borrowed-results"))]
use std::any::Any;
use std::collections::BTreeMap;
use std::env;
pub use std::hint::black_box;

#[cfg(not(feature = "borrowed-results"))]
use crate::measure::checksum_any;
use crate::measure::{Counter, cpu_time};

/// Runs a benchmark once and returns what is printed after its name.
type Run<'a> = Box<dyn Fn(&Counter) -> String + 'a>;

/// Calls `register` to collect the benchmarks of a program, and runs those that the command line selects.
pub fn run_benchmark_group<'a, F>(register: F)
where
    F: FnOnce(&mut BenchmarkGroup<'a>),
{
    let mut group = BenchmarkGroup::default();
    register(&mut group);
    let mut arguments = env::args().skip(1);
    let Some(iterations) = arguments.next() else {
        for name in group.benchmarks.keys() {
            println!("{name}");
        }
        return;
    };
    let iterations: usize = iterations.parse().expect("the number of iterations");
    let selected: Vec<String> = arguments.collect();
    if let Some(name) = selected.iter().find(|name| !group.benchmarks.contains_key(name.as_str())) {
        panic!("there is no benchmark `{name}`");
    }
    let counter = Counter::new();
    for (name, run) in &group.benchmarks {
        if !selected.is_empty() && !selected.iter().any(|each| each == name) {
            continue;
        }
        run(&counter);
        for _ in 0..iterations {
            println!("{name}\t{}", run(&counter));
        }
    }
}

/// The benchmarks of a program in the order of their names.
#[derive(Default)]
pub struct BenchmarkGroup<'a> {
    benchmarks: BTreeMap<&'static str, Run<'a>>,
}

impl<'a> BenchmarkGroup<'a> {
    fn insert_runner<Ctor, Bench, R, Check>(
        &mut self,
        name: &'static str,
        constructor: Ctor,
        check: Check,
    ) where
        Ctor: Fn() -> Bench + 'a,
        Bench: FnOnce() -> R,
        Check: Fn(&R) -> Option<u64> + 'a,
    {
        let run = move |counter: &Counter| {
            let bench = constructor();
            let started = cpu_time();
            counter.start();
            let result = bench();
            let instructions = counter.stop();
            let nanoseconds = cpu_time() - started;
            let result = black_box(result);
            let digest = check(&result);
            let text = |value: Option<u64>| value.map_or("-".to_owned(), |value| value.to_string());
            format!("{nanoseconds}\t{}\t{}", text(instructions), text(digest))
        };
        if self.benchmarks.insert(name, Box::new(run)).is_some() {
            panic!("the benchmark `{name}` is registered twice");
        }
    }

    /// Adds a benchmark with an explicit safe result comparator evaluated outside the timed window.
    pub fn register_benchmark_checked<Ctor, Bench, R, Check>(
        &mut self,
        name: &'static str,
        constructor: Ctor,
        check: Check,
    ) where
        Ctor: Fn() -> Bench + 'a,
        Bench: FnOnce() -> R,
        Check: Fn(&R) -> u64 + 'a,
    {
        self.insert_runner(name, constructor, move |result| Some(check(result)));
    }

    /// Adds a benchmark whose result is borrowed or opaque and explicitly recorded as unverified (`-`).
    pub fn register_benchmark_unverified<Ctor, Bench, R>(&mut self, name: &'static str, constructor: Ctor)
    where
        Ctor: Fn() -> Bench + 'a,
        Bench: FnOnce() -> R,
    {
        self.insert_runner(name, constructor, |_| None);
    }

    /// Adds a benchmark. Each iteration calls `constructor` for a closure and measures the call of that closure alone,
    /// without the drop of its result. Owned `'static` results are checksummed safely via `Any::downcast_ref`.
    #[cfg(not(feature = "borrowed-results"))]
    pub fn register_benchmark<Ctor, Bench, R>(&mut self, name: &'static str, constructor: Ctor)
    where
        Ctor: Fn() -> Bench + 'a,
        Bench: FnOnce() -> R,
        R: Any,
    {
        self.insert_runner(name, constructor, |result| checksum_any(result));
    }

    /// Adds a benchmark when the program returns non-`'static` borrowed results; marks output unverified (`-`).
    #[cfg(feature = "borrowed-results")]
    pub fn register_benchmark<Ctor, Bench, R>(&mut self, name: &'static str, constructor: Ctor)
    where
        Ctor: Fn() -> Bench + 'a,
        Bench: FnOnce() -> R,
    {
        self.register_benchmark_unverified(name, constructor);
    }
}

#[cfg(test)]
mod tests {
    use super::BenchmarkGroup;
    use crate::measure::{Counter, checksum_bytes};

    #[test]
    fn checked_benchmark_handles_borrowed_bytes_and_unverified_emits_dash() {
        let backing = b"borrowed payload".to_vec();
        let counter = Counter::new();
        let mut group = BenchmarkGroup::default();
        group.register_benchmark_checked(
            "borrowed",
            || || &backing[..],
            |slice| checksum_bytes(slice),
        );
        group.register_benchmark_unverified("opaque", || || &backing[..]);

        let checked_line = (group.benchmarks["borrowed"])(&counter);
        let checked_parts: Vec<&str> = checked_line.split('\t').collect();
        assert_eq!(checked_parts.len(), 3);
        assert_eq!(checked_parts[2], checksum_bytes(&backing).to_string());

        let opaque_line = (group.benchmarks["opaque"])(&counter);
        let opaque_parts: Vec<&str> = opaque_line.split('\t').collect();
        assert_eq!(opaque_parts.len(), 3);
        assert_eq!(opaque_parts[2], "-");
    }
}
