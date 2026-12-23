# Tokenize Rust source

Implement the pull lexer in `src/lexer.rs` for Rust 1.98.0, edition 2024. You need Rust, Cargo, Make and Perl with its standard modules. Start with the exported lesson directory and run the following commands.

~~~sh
make test CASE=tests/spec/100-no-final-newline.rs
make test
~~~

The starter accepts an empty file and the adapter rejects malformed UTF-8. Other cases initially fail. After a build, try a small example.

~~~sh
printf 'fn x()' | target/release/rust-tokens --emit-tokens --edition=2024
~~~

Your finished program should print these records.

~~~text
identifier 0 2 "fn"
whitespace 2 3 " "
identifier 3 4 "x"
punctuation 4 5 "("
punctuation 5 6 ")"
eof 6
~~~

## Your part

Keep the public interface of `Lexer::new` and `Lexer::next_token`. You can change the fields and add helpers. Work on the supplied immutable string. Store offsets and return one token at a time. Avoid a copy of each spelling, a per-character table or a list of all tokens.

* Return `Ok(Some(Token { kind, start, end }))` with a static kind label and a nonempty range. Offsets count bytes from zero in the normalized string. The end is exclusive. Always advance to a UTF-8 boundary.
* Return `Ok(None)` only when you finish the input. Return `Err(Error { offset, message })` on the first lexical error. The adapter keeps the preceding records and omits the EOF record.
* The adapter checks the original bytes for invalid UTF-8 and replaces each CRLF pair with LF in one pass. A lone CR stays in the source. Keep the exact spelling, including whitespace, comments and Unicode. Do not synthesize a final newline.

## Boundaries to recognize

1. Skip an initial BOM. After that optional BOM, skip an initial `#!` line unless the next token after whitespace and ordinary comments is `[`. Leave the terminating LF to the lexer. The skipped bytes still count toward offsets.
2. Recognize ordinary and documentation comments, both line and block forms. Count nested block comments iteratively. Distinguish identifiers, raw identifiers, lifetimes, raw lifetimes, punctuation and unknown literal prefixes. Treat keywords and the underscore like identifiers. Use the longest compound punctuation available.
3. Scan integers, floats, character and byte literals, strings, byte strings and C strings, including their raw forms. Keep suffixes inside a literal. Match the opening hash count for raw delimiters, up to 255. Literal validation comes later. Spellings such as `0b9`, `0x` and `'ab'` can be tokens.
4. Diagnose unclosed comments, unterminated quoted and raw literals, too many raw delimiter hashes and unknown token starts. Use the exact offsets, messages and token labels in the fixtures.

## Supplied interface and tests

The executable accepts `--emit-tokens [--edition=2024] [-o OUTPUT] [SOURCE|-]`. It defaults to standard input and output. The driver writes each spelling as a quoted ASCII byte sequence. It escapes quotes, backslashes, LF, CR and tab, and prints other nonprintable or non-ASCII bytes as lowercase hex escapes. It appends `eof LENGTH` on success.

Each case in `tests/manifest.json` has a source, expected stdout in `.ref`, stderr in `.ref.stderr` and status in `.ref.exit_status`. The runner checks all three byte for byte. Success returns 0, a lexical or input error returns 1, and a usage error returns 2. Invalid UTF-8 diagnostics use the original byte offset. Other lexical diagnostics use the normalized offset. Use `perl test.pl --check` to check the fixture inventory without building.

Adapted from the RustGM source and tokens handout, copyright 2026 The RustGM Authors, under Apache-2.0. The export includes the source revision, original upstream paths and digests in `provenance.json` and notices in `licenses/rustgm/`.
