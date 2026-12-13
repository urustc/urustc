//! Validation only: fixed-width observations of the production classifications.
use std::io::{self, Read, Write};
use urc_driver::char_classes_h::*;

fn main() -> io::Result<()> {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;
    assert_eq!(input.len() % 4, 0);
    let mut output = io::BufWriter::new(io::stdout().lock());
    for word in input.as_chunks::<4>().0 {
        let value = u32::from_le_bytes(*word);
        let c = value as i32;
        let predicates = [
            IsAsciiDigit(c),
            IsOctalDigit(c),
            IsHexDigit(c),
            IsAsciiNondigit(c),
            IsHorizontalWhitespace(c),
            IsIdentifierStart(c, false),
            IsIdentifierContinue(c, false),
            IsControlCharacter(c),
            IsUniversalCharacterValue(value),
            IsRawStringDelimiterChar(c),
            IsAnnexE1Allowed(c),
            IsAnnexE2DisallowedInitially(c),
            IsBasicSourceCharacter(c),
        ];
        let mut flags = 0_u32;
        for (bit, result) in predicates.iter().enumerate() {
            flags |= (*result as u32) << bit;
        }
        // Below this bound the C++ fallback subtraction has signed overflow.
        // Observe all predicates there, but never invoke that undefined call.
        let hex_value = if c >= i32::MIN + 65 {
            flags |= 1 << 13;
            HexDigitValue(c)
        } else {
            0
        };
        output.write_all(&flags.to_le_bytes())?;
        output.write_all(&hex_value.to_le_bytes())?;
    }
    output.flush()
}
