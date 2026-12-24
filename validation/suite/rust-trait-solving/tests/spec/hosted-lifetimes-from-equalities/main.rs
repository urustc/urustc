//! `T: Stream<Item = &'a V>` decides `'a` once `T` is known, as it would decide
//! a type. The implementation's associated types and a struct's parameters may
//! then name `'a`, although neither the header nor a field does.

trait Stream {
    type Item;

    fn pull(&mut self) -> Option<Self::Item>;
}

struct Words<'t> {
    text: &'t str,
}

impl<'t> Stream for Words<'t> {
    type Item = &'t str;

    fn pull(&mut self) -> Option<&'t str> {
        let (word, rest) = self.text.split_once(' ')?;
        self.text = rest;
        Some(word)
    }
}

/// Reads the fields `name=value` of a stream of words.
struct Fields<T>(T);

impl<'a, T: Stream<Item = &'a str>> Stream for Fields<T> {
    type Item = (&'a str, &'a str);

    fn pull(&mut self) -> Option<(&'a str, &'a str)> {
        self.0.pull()?.split_once('=')
    }
}

/// `'de` is the trait's and `'a` is the stream's: they are unrelated.
trait Reader<'de> {
    type Error;

    fn read(&mut self, default: &'de str) -> Result<&'de str, Self::Error>;
}

impl<'a, 'de, T: Stream<Item = &'a str>> Reader<'de> for Fields<T> {
    type Error = &'a str;

    fn read(&mut self, default: &'de str) -> Result<&'de str, Self::Error> {
        match self.0.pull() {
            Some(word) if word != default => Err(word),
            _ => Ok(default),
        }
    }
}

/// A callable's result decides a lifetime too.
struct Call<F>(F);

impl<'a, F: FnMut() -> &'a str> Stream for Call<F> {
    type Item = &'a str;

    fn pull(&mut self) -> Option<&'a str> {
        Some((self.0)()).filter(|text| !text.is_empty())
    }
}

/// No field names `'a`: the bound on `T` does.
struct Longest<'a, T: Stream<Item = &'a str>> {
    words: T,
}

impl<'a, T: Stream<Item = &'a str>> Longest<'a, T> {
    fn find(mut self) -> &'a str {
        let mut longest = "";
        while let Some(word) = self.words.pull() {
            if word.len() > longest.len() {
                longest = word;
            }
        }
        longest
    }
}

/// The result borrows from the text, not from the local stream.
fn first_field<'t>(text: &'t str) -> Option<(&'t str, &'t str)> {
    let mut fields = Fields(Words { text });
    fields.pull()
}

#[cfg(outlives)]
fn too_long<'t>(text: &'t str) -> Option<(&'static str, &'t str)> {
    Fields(Words { text }).pull()
}

#[cfg(bound_only)]
trait Of<'a> {}

#[cfg(bound_only)]
struct Tagged<T>(T);

/// A bound that is no equality does not decide `'a`.
#[cfg(bound_only)]
impl<'a, T: Of<'a>> Stream for Tagged<T> {
    type Item = &'a str;

    fn pull(&mut self) -> Option<&'a str> {
        None
    }
}

#[cfg(unused_lifetime)]
struct Unused<'a, T: Stream + 'a> {
    words: T,
}

fn main() {
    let text = String::from("name=ada year=1815 end");
    println!("{:?}", first_field(&text));

    let mut fields = Fields(Words { text: &text });
    println!("{:?} {:?}", fields.read("name=ada"), fields.read("none"));

    println!("{:?}", Call(|| text.as_str()).pull());
    println!("{}", Longest { words: Words { text: &text } }.find());
}
