//! Implement the token boundaries here. The driver handles I/O and encoding.
use crate::{Error, Token};

pub struct Lexer<'a> {
    source: &'a str,
    offset: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self { source, offset: 0 }
    }

    pub fn next_token(&mut self) -> Result<Option<Token>, Error> {
        // Replace this stub. Advance offset in bytes, including any skipped prefix.
        if self.offset == self.source.len() {
            return Ok(None);
        }
        Err(Error {
            offset: self.offset,
            message: "implement the lexer",
        })
    }
}
