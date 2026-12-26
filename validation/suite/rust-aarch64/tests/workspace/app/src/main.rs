//! Uses a crate with a build script and a macro, both of which run on the host.

use shout::shout;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("{} {}", shout!("built for"), table::TARGET);
    println!("{:?}", table::squares());
    println!("{args:?}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn runs_on_the_target() {
        assert_eq!(
            std::env::consts::ARCH,
            table::TARGET.split('-').next().unwrap()
        );
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn unwinds() {
        table::square(1000);
    }
}
