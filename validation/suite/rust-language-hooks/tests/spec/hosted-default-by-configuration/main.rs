//! A `cfg_attr` can say which variant is an enum's default.

#[derive(Debug, Default, PartialEq)]
enum Backend {
    #[cfg_attr(any(), default)]
    Simple,
    #[cfg_attr(all(), doc = "The usual one.", default)]
    Fast,
}

#[derive(Debug, Default)]
enum Level {
    #[cfg_attr(all(), cfg_attr(not(any()), default))]
    Low,
    #[allow(dead_code)]
    High(u8),
}

#[derive(Debug, Default)]
struct Settings {
    backend: Backend,
    level: Level,
    #[cfg_attr(all(), allow(dead_code))]
    limit: Option<u32>,
}

fn main() {
    println!("{:?}", Settings::default());
    println!("{}", Backend::default() == Backend::Simple);
}
