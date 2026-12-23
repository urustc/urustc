//! Supplied adapter for the Rust token lesson.
mod lexer;

use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

pub struct Token {
    pub kind: &'static str,
    pub start: usize,
    pub end: usize,
}

pub struct Error {
    pub offset: usize,
    pub message: &'static str,
}

fn emit(out: &mut impl Write, token: Token, source: &str) -> io::Result<()> {
    let text = &source[token.start..token.end];
    write!(out, "{} {} {} \"", token.kind, token.start, token.end)?;
    for byte in text.bytes() {
        match byte {
            b'"' => out.write_all(b"\\\"")?,
            b'\\' => out.write_all(b"\\\\")?,
            b'\n' => out.write_all(b"\\n")?,
            b'\r' => out.write_all(b"\\r")?,
            b'\t' => out.write_all(b"\\t")?,
            32..=126 => out.write_all(&[byte])?,
            _ => write!(out, "\\x{byte:02x}")?,
        }
    }
    writeln!(out, "\"")
}

fn run(input: Option<PathBuf>, output: Option<PathBuf>) -> io::Result<()> {
    let mut bytes = Vec::new();
    match input {
        Some(path) if path.as_os_str() != "-" => bytes = fs::read(path)?,
        _ => {
            io::stdin().read_to_end(&mut bytes)?;
        }
    }
    let mut out: Box<dyn Write> = match output {
        Some(path) => Box::new(fs::File::create(path)?),
        None => Box::new(io::stdout().lock()),
    };
    let original = std::str::from_utf8(&bytes)
        .map_err(|err| io::Error::other(format!("invalid UTF-8 at byte {}", err.valid_up_to())))?;
    let source = original.replace("\r\n", "\n");
    let mut lexer = lexer::Lexer::new(&source);
    let mut end = 0;
    loop {
        match lexer.next_token() {
            Ok(Some(token)) => {
                assert!(
                    token.start >= end && token.end > token.start,
                    "token must advance"
                );
                end = token.end;
                emit(&mut out, token, &source)?;
            }
            Ok(None) => {
                writeln!(out, "eof {}", source.len())?;
                return out.flush();
            }
            Err(error) => {
                out.flush()?;
                return Err(io::Error::other(format!(
                    "{}: {}",
                    error.offset, error.message
                )));
            }
        }
    }
}

fn usage() -> ! {
    eprintln!("USAGE: rust-tokens --emit-tokens [--edition=2024] [-o OUTPUT] [SOURCE|-]");
    std::process::exit(2)
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    if args.next().as_deref() != Some("--emit-tokens".as_ref()) {
        usage();
    }
    let (mut input, mut output) = (None, None);
    while let Some(arg) = args.next() {
        if arg == "--edition=2024" {
            continue;
        }
        if arg == "-o" && output.is_none() {
            output = Some(PathBuf::from(args.next().unwrap_or_else(|| usage())));
        } else if input.is_none() && (arg == "-" || !arg.as_encoded_bytes().starts_with(b"-")) {
            input = Some(PathBuf::from(arg));
        } else {
            usage();
        }
    }
    match run(input, output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ERROR: {error}");
            ExitCode::FAILURE
        }
    }
}
