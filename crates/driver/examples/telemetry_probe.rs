//! Separate validation driver; only the Rust crate supplies implementations.
use urc_driver::telemetry_h as telemetry;

#[cfg(not(feature = "telemetry-off"))]
fn numeric_controls() {
    use std::io::Read;
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    for line in input.lines() {
        let fields: Vec<u64> = line
            .split_whitespace()
            .map(|v| v.parse().unwrap())
            .collect();
        let (kind, p, v) = (fields[0], fields[1], fields[2]);
        macro_rules! integer_peak {
            ($p:ty, $v:ty) => {{
                let mut peak = p as $p;
                telemetry::note_peak(&mut peak, v as $v);
                println!("i {kind} {p} {v} {}", peak as u64);
            }};
        }
        match kind {
            0 => integer_peak!(u32, u32),
            1 => integer_peak!(u32, u64),
            2 => integer_peak!(u32, usize),
            3 => integer_peak!(u64, u32),
            4 => integer_peak!(u64, u64),
            5 => integer_peak!(u64, usize),
            6 => integer_peak!(usize, u32),
            7 => integer_peak!(usize, u64),
            8 => integer_peak!(usize, usize),
            9 => {
                let mut peak = f64::from_bits(p);
                telemetry::note_peak(&mut peak, f64::from_bits(v));
                println!("f64 {p} {v} {}", peak.to_bits());
            }
            10 => {
                let mut peak = f32::from_bits(p as u32);
                telemetry::note_peak(&mut peak, f32::from_bits(v as u32));
                println!("f32 {p} {v} {}", peak.to_bits());
            }
            11 => integer_peak!(i64, i64),
            _ => panic!("invalid probe input"),
        }
    }
    use std::cell::Cell;
    struct Peak(i32);
    #[derive(Clone)]
    struct Value<'a>(i32, &'a Cell<u32>);
    impl Drop for Value<'_> {
        fn drop(&mut self) {
            self.1.set(self.1.get() * 10 + 3);
        }
    }
    impl telemetry::PeakValue<Peak> for Value<'_> {
        fn greater_than(&self, peak: &Peak) -> bool {
            self.1.set(self.1.get() * 10 + 1);
            self.0 > peak.0
        }
        fn assign_to(&self, peak: &mut Peak) {
            self.1.set(self.1.get() * 10 + 2);
            peak.0 = self.0;
        }
    }
    let trace = Cell::new(0);
    for n in [4, 5, 6] {
        let mut peak = Peak(5);
        let value = Value(n, &trace);
        trace.set(0);
        telemetry::note_peak(&mut peak, value.clone());
        println!("trace {n} {} {}", peak.0, trace.get());
    }
}

#[cfg(feature = "telemetry-off")]
fn null_controls() {
    use std::cell::Cell;
    let evaluations = Cell::new(0u32);
    let destructions = Cell::new(0u32);
    struct Opaque<'a>(&'a Cell<u32>);
    impl Drop for Opaque<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }
    fn null_counter<T: Copy>(
        label: &str,
        value: T,
        evaluations: &Cell<u32>,
        destructions: &Cell<u32>,
    ) {
        use telemetry::NullCounter as C;
        let evaluated = |v| {
            evaluations.set(evaluations.get() + 1);
            v
        };
        let mut counter = C::<T>::new();
        let initialized = C::from_value(evaluated(value));
        let copied = initialized;
        println!(
            "layout {label} {} {} {}",
            size_of::<C<T>>(),
            align_of::<C<T>>(),
            size_of::<[C<T>; 3]>()
        );
        let address = &raw const counter;
        let result = counter.assign(evaluated(value)) as *const _;
        println!(
            "op {label} assign {} {}",
            i32::from(result == address),
            evaluations.get()
        );
        let result = counter.pre_increment() as *const _;
        println!("op {label} pre {}", i32::from(result == address));
        evaluations.set(evaluations.get() + 1);
        let result = counter.post_increment(0) as *const _;
        println!(
            "op {label} post {} {}",
            i32::from(result == address),
            evaluations.get()
        );
        let result = counter.pre_decrement() as *const _;
        println!("op {label} dec {}", i32::from(result == address));
        let result = counter.add_value(evaluated(value)) as *const _;
        println!(
            "op {label} add {} {}",
            i32::from(result == address),
            evaluations.get()
        );
        let result = counter.add_counter(&initialized) as *const _;
        println!("op {label} other {}", i32::from(result == address));
        let result = counter.add_counter(address) as *const _;
        println!("op {label} self {}", i32::from(result == address));
        let result = counter.subtract_value(evaluated(value)) as *const _;
        println!(
            "op {label} sub {} {}",
            i32::from(result == address),
            evaluations.get()
        );
        counter = copied;
        {
            let opaque = Opaque(destructions);
            telemetry::note_peak(&mut counter, Opaque(opaque.0));
            println!("opaque {label} {}", destructions.get());
        }
        println!("destroyed {label} {}", destructions.get());
        telemetry::note_peak(&mut counter, evaluated(value));
        println!("peak {label} {}", evaluations.get());
    }
    null_counter("u64", u64::MAX, &evaluations, &destructions);
    null_counter("u32", u32::MAX, &evaluations, &destructions);
    null_counter("f64", f64::NAN, &evaluations, &destructions);
}

fn main() {
    println!(
        "enabled {}\n{}",
        i32::from(telemetry::kEnabled),
        telemetry::kUnavailable.to_str().unwrap()
    );
    println!(
        "aliases {} {} {}",
        size_of::<telemetry::Counter>(),
        size_of::<telemetry::SmallCounter>(),
        size_of::<telemetry::Milliseconds>()
    );
    #[cfg(not(feature = "telemetry-off"))]
    numeric_controls();
    #[cfg(feature = "telemetry-off")]
    null_controls();
}
