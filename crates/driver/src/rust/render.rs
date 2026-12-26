//! One diagnostic as text: rustc's human form with its source line, its
//! short form, and its JSON message objects.

use std::fmt::Write;

/// A diagnostic's level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Error,
    Warning,
    /// rustc's `failure-note`, which closes a failed compile.
    Note,
}

impl Level {
    fn name(self) -> &'static str {
        match self {
            Level::Error => "error",
            Level::Warning => "warning",
            Level::Note => "failure-note",
        }
    }
}

/// Where a diagnostic points.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    file: String,
    /// The bytes of the file's normalized text.
    bytes: (u32, u32),
    /// The 1-based line and column, in characters, of both ends.
    start: (u32, u32),
    end: (u32, u32),
    /// The text of the lines it covers.
    lines: Vec<String>,
    /// Whether `::` is beside it.
    in_path: bool,
}

impl Span {
    /// The span of `text`, the text of `file`, from `lo` to `hi`, or over
    /// the token at `lo`.
    pub fn new(file: &str, text: &str, lo: u32, hi: Option<u32>) -> Span {
        let mut lo = (lo as usize).min(text.len());
        while !text.is_char_boundary(lo) {
            lo -= 1;
        }
        // An offset at the end is what a file lacks: its last character.
        if lo == text.len() {
            let last = text.trim_end().char_indices().next_back();
            lo = last.map_or(0, |(at, _)| at);
        }
        let mut hi = match hi {
            Some(hi) => hi as usize,
            None => urc_frontend_rust::source::token_end(text, lo),
        };
        hi = hi.clamp(lo, text.len());
        while !text.is_char_boundary(hi) {
            hi += 1;
        }
        let place = |at: usize| {
            let start = text[..at].rfind('\n').map_or(0, |line| line + 1);
            let line = text[..start].matches('\n').count() + 1;
            let column = text[start..at].chars().count() + 1;
            (line as u32, column as u32)
        };
        let (start, end) = (place(lo), place(hi));
        let covered = (end.0 - start.0) as usize + 1;
        let (before, after) = (text[..lo].trim_end(), text[hi..].trim_start());
        Span {
            file: file.to_owned(),
            bytes: (lo as u32, hi as u32),
            start,
            end,
            lines: (text.split('\n').skip(start.0 as usize - 1))
                .take(covered)
                .map(str::to_owned)
                .collect(),
            in_path: before.ends_with("::") || after.starts_with("::"),
        }
    }

    /// `file:line:column`.
    pub fn place(&self) -> String {
        format!("{}:{}:{}", self.file, self.start.0, self.start.1)
    }
}

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub level: Level,
    /// An error's code, or the lint a warning is of.
    pub code: Option<&'static str>,
    pub message: String,
    pub span: Option<Span>,
    pub notes: Vec<String>,
}

impl Diagnostic {
    /// `error[E0308]`: a lint's name is no part of its warning's head.
    fn head(&self) -> String {
        match (self.level, self.code) {
            (Level::Error, Some(code)) => format!("error[{code}]"),
            (level, _) => level.name().to_owned(),
        }
    }
}

/// The error code rustc gives what `message` reports at `span`, when it
/// surely has one: the wording is this compiler's own, and one message
/// can stand for several of rustc's.
pub fn code(message: &str, span: Option<&Span>) -> Option<&'static str> {
    match message {
        "an executable requires a root main function" => Some("E0601"),
        "this calling convention is not supported for the current target" => Some("E0570"),
        "cannot transmute between types of different sizes, or dependently-sized types" => {
            Some("E0512")
        }
        // A path's own codes depend on what its prefix names.
        "unresolved value name" if span.is_some_and(|span| !span.in_path) => Some("E0425"),
        _ if message.starts_with("couldn't find crate `") => Some("E0461"),
        _ if message.starts_with("can't find crate for `") => Some("E0463"),
        _ if message.starts_with("multiple candidates for `rlib` dependency `") => Some("E0464"),
        _ => None,
    }
}

const BOLD: &str = "\u{1b}[1m";
const RESET: &str = "\u{1b}[0m";
const RED: &str = "\u{1b}[1m\u{1b}[91m";
const YELLOW: &str = "\u{1b}[1m\u{1b}[33m";
const BLUE: &str = "\u{1b}[1m\u{1b}[94m";

/// The human form of `d`, in colors when `color`, its source line cut
/// to `width` columns when given.
pub fn human(d: &Diagnostic, color: bool, width: Option<usize>) -> String {
    let paint = |style: &str, text: &str| match color {
        true => format!("{style}{text}{RESET}"),
        false => text.to_owned(),
    };
    if d.level == Level::Note {
        return format!("{}\n", paint(BOLD, &d.message));
    }
    let style = match d.level {
        Level::Error => RED,
        _ => YELLOW,
    };
    let mut out = paint(style, &d.head());
    out.push_str(&paint(BOLD, &format!(": {}", d.message)));
    out.push('\n');
    let mut gutter = String::from(" ");
    if let Some(span) = &d.span {
        let number = span.start.0.to_string();
        gutter = " ".repeat(number.len());
        let _ = writeln!(out, "{gutter}{}{}", paint(BLUE, "--> "), span.place());
        let line = match span.lines.first() {
            Some(line) => line.as_str(),
            None => "",
        };
        let from = span.start.1 as usize - 1;
        let to = match span.lines.len() {
            1 => span.end.1 as usize - 1,
            _ => line.chars().count(),
        };
        let (line, from, to) = cut(line, from, to.max(from + 1), width, gutter.len() + 3);
        let bar = paint(BLUE, "|");
        // Tabs are written as four spaces, as rustc writes them.
        let mut lead = 0;
        let mut marks = 0;
        for (at, c) in line.chars().enumerate() {
            let columns = if c == '\t' { 4 } else { 1 };
            match at {
                _ if at < from => lead += columns,
                _ if at < to => marks += columns,
                _ => break,
            }
        }
        let _ = writeln!(out, "{gutter} {bar}");
        let shown = line.replace('\t', "    ");
        let _ = writeln!(out, "{} {bar} {}", paint(BLUE, &number), shown.trim_end());
        let marks = paint(style, &"^".repeat(marks.max(1)));
        let _ = writeln!(out, "{gutter} {bar} {}{marks}", " ".repeat(lead));
    }
    if !d.notes.is_empty() {
        let _ = writeln!(out, "{gutter} {}", paint(BLUE, "|"));
    }
    for note in &d.notes {
        let equals = paint(BLUE, "= ");
        let _ = writeln!(out, "{gutter} {equals}{}: {note}", paint(BOLD, "note"));
    }
    out.push('\n');
    out
}

/// `line` cut to `width` less the gutter's `taken` columns around its
/// marked characters `from..to`, with where they are then.
fn cut(
    line: &str,
    from: usize,
    to: usize,
    width: Option<usize>,
    taken: usize,
) -> (String, usize, usize) {
    const ELLIPSIS: &str = "...";
    let chars: Vec<char> = line.chars().collect();
    let room = match width {
        Some(width) if width > taken + 20 && chars.len() > width - taken => width - taken,
        _ => return (line.to_owned(), from, to),
    };
    // The marks start a third into the room.
    let start = from.saturating_sub(room / 3);
    let start = start.min(chars.len().saturating_sub(room));
    let end = (start + room).min(chars.len());
    let mut shown: Vec<char> = chars[start..end].to_vec();
    if start > 0 {
        shown.splice(..3, ELLIPSIS.chars());
    }
    if end < chars.len() {
        let tail = shown.len() - 3;
        shown.splice(tail.., ELLIPSIS.chars());
    }
    (
        shown.into_iter().collect(),
        from - start,
        (to - start).min(room),
    )
}

/// The one-line form of `d`.
pub fn short(d: &Diagnostic) -> String {
    match &d.span {
        _ if d.level == Level::Note => String::new(),
        Some(span) => format!("{}: {}: {}\n", span.place(), d.head(), d.message),
        None => format!("{}: {}\n", d.head(), d.message),
    }
}

/// rustc's JSON object for `d`, whose other rendering is `rendered`.
pub fn json(d: &Diagnostic, rendered: &str) -> String {
    let mut out = String::from(r#"{"$message_type":"diagnostic","message":"#);
    quote(&mut out, &d.message);
    out.push_str(r#","code":"#);
    match d.code {
        Some(code) => {
            out.push_str(r#"{"code":"#);
            quote(&mut out, code);
            out.push_str(r#","explanation":null}"#);
        }
        None => out.push_str("null"),
    }
    let _ = write!(out, r#","level":"{}","spans":["#, d.level.name());
    if let Some(span) = &d.span {
        out.push_str(r#"{"file_name":"#);
        quote(&mut out, &span.file);
        let _ = write!(
            out,
            r#","byte_start":{},"byte_end":{},"line_start":{},"line_end":{},"column_start":{},"column_end":{},"is_primary":true,"text":["#,
            span.bytes.0, span.bytes.1, span.start.0, span.end.0, span.start.1, span.end.1
        );
        let last = span.lines.len().saturating_sub(1);
        for (at, line) in span.lines.iter().enumerate() {
            out.push_str(if at == 0 {
                r#"{"text":"#
            } else {
                r#",{"text":"#
            });
            quote(&mut out, line);
            let from = if at == 0 { span.start.1 } else { 1 };
            let to = match at == last {
                true => span.end.1,
                false => line.chars().count() as u32 + 1,
            };
            let _ = write!(out, r#","highlight_start":{from},"highlight_end":{to}}}"#);
        }
        out.push_str(
            r#"],"label":null,"suggested_replacement":null,"suggestion_applicability":null,"expansion":null}"#,
        );
    }
    out.push_str(r#"],"children":["#);
    for (at, note) in d.notes.iter().enumerate() {
        out.push_str(if at == 0 {
            r#"{"message":"#
        } else {
            r#",{"message":"#
        });
        quote(&mut out, note);
        out.push_str(r#","code":null,"level":"note","spans":[],"children":[],"rendered":null}"#);
    }
    out.push_str(r#"],"rendered":"#);
    quote(&mut out, rendered);
    out.push_str("}\n");
    out
}

/// rustc's artifact message for output `path` of kind `emit`.
pub fn artifact(path: &str, emit: &str) -> String {
    let mut out = String::from(r#"{"$message_type":"artifact","artifact":"#);
    quote(&mut out, path);
    let _ = writeln!(out, r#","emit":"{emit}"}}"#);
    out
}

/// Appends `text` as a JSON string.
pub fn quote(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::{Diagnostic, Level, Span, human, json, short};

    fn sample() -> Diagnostic {
        let text = "fn é() {\n\tlet x: u8 = \"no\";\n}\n";
        let lo = text.find("\"no\"").expect("a literal") as u32;
        Diagnostic {
            level: Level::Error,
            code: Some("E0308"),
            message: "mismatched types".into(),
            span: Some(Span::new("a.rs", text, lo, None)),
            notes: vec!["a note".into()],
        }
    }

    #[test]
    fn the_human_form_marks_the_token() {
        assert_eq!(
            human(&sample(), false, None),
            "error[E0308]: mismatched types\n --> a.rs:2:14\n  |\n2 |     let x: u8 = \"no\";\n  |                 ^^^^\n  |\n  = note: a note\n\n"
        );
    }

    #[test]
    fn the_short_form_is_one_line() {
        assert_eq!(
            short(&sample()),
            "a.rs:2:14: error[E0308]: mismatched types\n"
        );
    }

    #[test]
    fn json_strings_are_escaped() {
        let line = json(&sample(), "\u{1b}[0m");
        assert!(line.contains(r#""rendered":"\u001b[0m"}"#));
        assert!(
            line.contains(
                r#""text":"\tlet x: u8 = \"no\";","highlight_start":14,"highlight_end":18"#
            )
        );
    }

    #[test]
    fn an_offset_past_the_end_is_the_last_character() {
        let span = Span::new("a.rs", "pub fn f() {}\n", 99, None);
        assert_eq!(span.place(), "a.rs:1:13");
        assert_eq!(Span::new("a.rs", "", 0, None).place(), "a.rs:1:1");
    }

    #[test]
    fn a_long_line_is_cut_around_the_marks() {
        let line = format!("{}bad{}", "a".repeat(200), "b".repeat(200));
        let d = Diagnostic {
            span: Some(Span::new("a.rs", &line, 200, Some(203))),
            ..sample()
        };
        let shown = human(&d, false, Some(80));
        assert!(shown.lines().all(|line| line.chars().count() <= 80));
        assert!(shown.contains("bad"));
    }
}
