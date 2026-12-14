# Decode one UTF-8 character

A lexer reads a byte buffer one character at a time. It may receive only part of a character, and its caller needs to distinguish incomplete input from malformed input. Implement `DecodeUtf8` in **src/decode.rs**. Leave the supplied types and tests unchanged. Use safe Rust and the standard library. No other compiler stage is required.

Use Rust 1.98.0 and run `cargo test --locked --offline`. The starter compiles and returns `Truncated` for every call. Submit just `src/decode.rs` once all six tests pass.

## Contract

The caller guarantees `1 <= available <= bytes.len()`. Inspect only the first `available` bytes. Decode exactly one Unicode scalar starting at byte zero. An invalid byte after it has no effect. On success return `Ok`, the scalar as a number and its length in bytes.

| Leading byte in hexadecimal | Required bytes including the lead | Scalar range |
| --- | --- | --- |
| 00–7F | 1 | U+0000–U+007F |
| C2–DF | 2 | U+0080–U+07FF |
| E0–EF | 3 | U+0800–U+FFFF except U+D800–U+DFFF |
| F0–F4 | 4 | U+10000–U+10FFFF |

A lead outside the table returns `InvalidLeadingByte`. Each continuation must lie in 80–BF. The payload consists of the low 7, 5, 4 or 3 bits of the lead followed by the low 6 bits of each continuation, most significant group first.

Check visible continuations before reporting missing bytes. A bad continuation returns `InvalidContinuationByte`, even if the sequence is short. A valid partial prefix returns `Truncated`. Only a complete sequence can return `InvalidScalarValue` for overlong encoding, a surrogate or an out-of-range scalar. Every error sets both numeric fields to zero.

For example, `E2 82 AC` gives U+20AC and length 3. With only two bytes visible it is truncated. The prefix `E2 41` already contains a bad continuation.
