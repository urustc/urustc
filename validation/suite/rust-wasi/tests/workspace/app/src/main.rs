//! Uses a crate with a build script and a macro, both of which run on the host.

use shout::shout;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("{} {}", shout!("built for"), table::TARGET);
    println!("{:?}", table::squares());
    println!("{args:?}");
    println!("{} {}", counter::count(2), counter::count(3));
}

#[cfg(test)]
mod tests {
    #[test]
    fn runs_on_the_target() {
        assert_eq!(
            std::env::consts::ARCH,
            table::TARGET.split('-').next().unwrap()
        );
        assert_eq!(usize::BITS, 32);
    }

    /// Nothing catches a panic here, so the harness leaves this test out.
    #[test]
    #[should_panic(expected = "out of range")]
    fn panics() {
        table::square(1000);
    }
}
