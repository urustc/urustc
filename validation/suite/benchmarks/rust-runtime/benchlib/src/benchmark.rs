//! The registration of benchmarks and their execution.

use std::collections::BTreeMap;
use std::env;
pub use std::hint::black_box;

use crate::measure::{Counter, checksum, cpu_time};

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
    /// Adds a benchmark. Each iteration calls `constructor` for a closure and measures the call of that closure alone,
    /// without the drop of its result.
    pub fn register_benchmark<Ctor, Bench, R>(&mut self, name: &'static str, constructor: Ctor)
    where
        Ctor: Fn() -> Bench + 'a,
        Bench: FnOnce() -> R,
    {
        let run = move |counter: &Counter| {
            let bench = constructor();
            let started = cpu_time();
            counter.start();
            let result = bench();
            let instructions = counter.stop();
            let nanoseconds = cpu_time() - started;
            let result = black_box(result);
            let text = |value: Option<u64>| value.map_or("-".to_owned(), |value| value.to_string());
            format!("{nanoseconds}\t{}\t{}", text(instructions), text(checksum(&result)))
        };
        if self.benchmarks.insert(name, Box::new(run)).is_some() {
            panic!("the benchmark `{name}` is registered twice");
        }
    }
}
