//! An implementation's constant has a type that is a subtype of the declared
//! one: a longer lifetime will do where the type is covariant.

trait Style<'a> {
    type Color;

    const NAME: Option<&'a str>;
    const PAINT: Option<fn(Self::Color)>;
    const DEFAULT: Option<Self::Color>;
}

struct Pen<T>(T);

/// `Option<&'long str>` is a subtype of `Option<&'a str>`.
impl<'long: 'a, 'a> Style<'a> for Pen<&'long str> {
    type Color = &'a str;

    const NAME: Option<&'long str> = Some("pen");
    const PAINT: Option<fn(&'a str)> = Some(|color| println!("paint {color}"));
    const DEFAULT: Option<&'long str> = None;
}

#[cfg(shorter)]
impl<'a, 'b> Style<'a> for Pen<&'b u8> {
    type Color = u8;

    const NAME: Option<&'b str> = None;
    const PAINT: Option<fn(u8)> = None;
    const DEFAULT: Option<u8> = None;
}

/// `Self::Color` is `&'a u16`, and `'b` is another lifetime.
#[cfg(other_member)]
impl<'a, 'b> Style<'a> for Pen<&'b u16> {
    type Color = &'a u16;

    const NAME: Option<&'a str> = None;
    const PAINT: Option<fn(&'a u16)> = None;
    const DEFAULT: Option<&'b u16> = None;
}

/// A function takes its input: `fn(&'long str)` accepts too little.
#[cfg(input)]
impl<'long: 'a, 'a> Style<'a> for Pen<&'long u32> {
    type Color = &'a str;

    const NAME: Option<&'a str> = None;
    const PAINT: Option<fn(&'long str)> = None;
    const DEFAULT: Option<&'a str> = None;
}

fn name<'a, T: Style<'a>>(_: &T) -> Option<&'a str> {
    T::NAME
}

fn main() {
    let text = String::from("ink");
    let pen = Pen(text.as_str());
    println!("{:?} {:?}", name(&pen), <Pen<&str>>::DEFAULT);
    if let Some(paint) = <Pen<&str>>::PAINT {
        paint("blue");
    }
}
