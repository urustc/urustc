//! `format_args!`, `const_format_args!` and `format_args_nl!` bound in a
//! source core: rustc 1.98's builtin — `rustc_parse_format`'s template
//! grammar and `rustc_builtin_macros::format`'s argument rules — lowered
//! as `rustc_ast_lowering::format` lowers it (display literals inlined,
//! the template encoded as `core::fmt`'s byte code, one `Argument` per
//! distinct argument and trait in first-use order), but spelled as
//! syntax:
//!
//! - literals only: `$format_arguments::from_str("..")`, or
//!   `from_str_nonconst` once an argument was inlined;
//! - otherwise `{ super let args = (&(ARG), ..,); super let args =
//!   [$format_argument::new_display(args.0), ..]; unsafe {
//!   $format_arguments::new(b"TEMPLATE", &args) } }`: each argument is
//!   evaluated once, in order, outside the `unsafe` block, and the
//!   arguments live to the end of the enclosing statement, or as long as
//!   the binding a `let` initializes with them.
//!
//! `$format_argument` and `$format_arguments` are language-item path
//! heads only this expansion spells (rustc's
//! `expr_lang_item_type_relative`): resolution binds them to the source
//! core's language structs whatever module and privacy declare them.
//! A captured `{name}` is an identifier at the template literal, in its
//! hygiene context (the reference reports an unresolved capture there).
//!
//! Diagnostics follow the reference compiler (consumer probes against
//! its core): template and argument-list errors at offset 0 of file 0
//! without frames, an unmatched `}` at the literal, a template that is
//! not a string literal at the invocation inside its parent expansions.
//! Not modelled: nested `format_args!` flattening and a template a macro
//! call writes (`concat!`).

use std::borrow::Cow;

use super::declared::{Part, word};
use super::{ExpandError, Pending, Session, syntax_context};
use crate::configuration::Platform;
use crate::lexer::{Punct, Span, Token, TokenKind, is_id_continue, is_id_start};
use crate::literal::Literal;
use crate::names::{FxMap, NONE};
use crate::syntax::{Fragment, Kind, Tok};

/// An invalid invocation, by where the reference reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Error {
    /// A template the grammar rejects.
    Invalid,
    /// A `}` outside a placeholder (at the literal).
    Unmatched,
    /// An index, width or precision above `u16::MAX`.
    Count,
    /// An unknown trait, or `?` followed by `#`, `x` or `X`.
    Wider,
    /// A placeholder naming an argument that does not exist.
    Range,
    /// An explicit argument, this one, no placeholder uses.
    Unused(usize),
    Duplicate,
    PositionalAfterNamed,
    /// A capture from a template a macro call writes.
    NoArgNamed,
    /// A template that is not a string literal (at the invocation).
    NotLiteral,
    /// Arguments not separated by commas.
    Comma,
}

impl Error {
    fn message(self) -> &'static str {
        match self {
            Error::Invalid => "invalid formatting placeholder position or specifier",
            Error::Unmatched => "unmatched closing brace in formatting literal",
            Error::Count => "formatting count exceeds its u16 encoding",
            Error::Wider => "this formatting option requires a wider source constructor profile",
            Error::Range => "formatting argument index is out of range",
            Error::Unused(_) => "formatting has an unused argument",
            Error::Duplicate => "duplicate named formatting argument",
            Error::PositionalAfterNamed => {
                "positional formatting argument follows a named argument"
            }
            Error::NoArgNamed => "formatting cannot capture from a template a macro writes",
            Error::NotLiteral => "formatting requires an actual string literal",
            Error::Comma => "expected a comma between formatting arguments",
        }
    }
}

/// A placeholder's formatting trait (rustc's `FormatTrait`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Trait {
    Display,
    Debug,
    LowerExp,
    UpperExp,
    Octal,
    Pointer,
    Binary,
    LowerHex,
    UpperHex,
}

impl Trait {
    fn of(ty: &str) -> Option<Trait> {
        Some(match ty {
            "" => Trait::Display,
            "?" => Trait::Debug,
            "e" => Trait::LowerExp,
            "E" => Trait::UpperExp,
            "o" => Trait::Octal,
            "p" => Trait::Pointer,
            "b" => Trait::Binary,
            "x" => Trait::LowerHex,
            "X" => Trait::UpperHex,
            _ => return None,
        })
    }

    /// The `Argument` constructor (rustc's `make_argument`).
    fn constructor(self) -> &'static str {
        match self {
            Trait::Display => "new_display",
            Trait::Debug => "new_debug",
            Trait::LowerExp => "new_lower_exp",
            Trait::UpperExp => "new_upper_exp",
            Trait::Octal => "new_octal",
            Trait::Pointer => "new_pointer",
            Trait::Binary => "new_binary",
            Trait::LowerHex => "new_lower_hex",
            Trait::UpperHex => "new_upper_hex",
        }
    }
}

/// A resolved placeholder (rustc's `FormatPlaceholder`).
#[derive(Clone, Copy, Debug)]
struct Placeholder {
    arg: usize,
    tr: Trait,
    spec: Spec<usize>,
}

/// A placeholder's options; `C` is a count's argument reference.
#[derive(Clone, Copy, Debug)]
struct Spec<C> {
    fill: Option<char>,
    /// 0 left, 1 right, 2 center, 3 unspecified (the flags' encoding).
    align: u32,
    plus: bool,
    minus: bool,
    alternate: bool,
    zero_pad: bool,
    /// 0 none, 1 `x?`, 2 `X?`.
    debug_hex: u8,
    width: Option<RawCount<C>>,
    precision: Option<RawCount<C>>,
}

impl<C> Default for Spec<C> {
    fn default() -> Self {
        Spec {
            fill: None,
            align: 3,
            plus: false,
            minus: false,
            alternate: false,
            zero_pad: false,
            debug_hex: 0,
            width: None,
            precision: None,
        }
    }
}

impl<C> Spec<C> {
    /// Whether every option is its default (rustc's `FormatOptions` ==
    /// `Default::default()`).
    fn is_default(&self) -> bool {
        self.fill.is_none()
            && self.align == 3
            && !self.plus
            && !self.minus
            && !self.alternate
            && !self.zero_pad
            && self.debug_hex == 0
            && self.width.is_none()
            && self.precision.is_none()
    }
}

/// A width or precision (rustc's `FormatCount`) as written (`C` names an
/// argument) or resolved (`C` is its index).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RawCount<C> {
    Is(u16),
    Arg(C),
}

/// A placeholder's argument as written.
#[derive(Clone, Copy, Debug)]
enum Position<'a> {
    /// The next implicit index.
    Next(usize),
    Index(usize),
    Name(&'a str),
}

/// A parsed template piece.
enum RawPiece<'a> {
    Lit(&'a str),
    Arg(Position<'a>, Spec<Position<'a>>, &'a str, Parts),
}

/// Where the parts of a placeholder start in the cooked template, as
/// rustc's spans of them do.
#[derive(Clone, Copy, Debug, Default)]
struct Parts {
    /// Its `{`; the argument follows.
    open: usize,
    width: usize,
    /// The precision's `.`.
    precision: usize,
    ty: usize,
}

/// A lowered template piece.
#[derive(Debug)]
enum Piece {
    Lit(String),
    Hole(Placeholder),
}

/// rustc's `rustc_parse_format::Parser` in `ParseMode::Format`, over the
/// cooked template. The first error ends the parse.
struct Parser<'a> {
    text: &'a str,
    chars: Vec<(usize, char)>,
    at: usize,
    next_arg: usize,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str) -> Self {
        Parser {
            text,
            chars: text.char_indices().collect(),
            at: 0,
            next_arg: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).map(|c| c.1)
    }

    fn peek2(&self) -> Option<char> {
        self.chars.get(self.at + 1).map(|c| c.1)
    }

    /// The byte offset of the current character.
    fn pos(&self) -> usize {
        self.chars.get(self.at).map_or(self.text.len(), |c| c.0)
    }

    fn eat(&mut self, c: char) -> bool {
        let found = self.peek() == Some(c);
        self.at += usize::from(found);
        found
    }

    fn ws(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.at += 1;
        }
    }

    /// The literal text from byte `start` to the next brace.
    fn string(&mut self, start: usize) -> &'a str {
        while self.peek().is_some_and(|c| c != '{' && c != '}') {
            self.at += 1;
        }
        &self.text[start..self.pos()]
    }

    fn pieces(&mut self) -> Result<Vec<RawPiece<'a>>, Error> {
        let mut out = Vec::new();
        while let Some(c) = self.peek() {
            let start = self.pos();
            self.at += 1;
            match c {
                '{' | '}' if self.peek() == Some(c) => {
                    // `{{` and `}}`: the second brace starts a literal.
                    let second = self.pos();
                    self.at += 1;
                    out.push(RawPiece::Lit(self.string(second)));
                }
                '{' => {
                    let piece = self.argument(start)?;
                    self.ws();
                    if !self.eat('}') {
                        return Err(Error::Invalid);
                    }
                    out.push(piece);
                }
                '}' => return Err(Error::Unmatched),
                _ => {
                    self.at -= 1;
                    out.push(RawPiece::Lit(self.string(start)));
                }
            }
        }
        Ok(out)
    }

    /// The placeholder whose `{` is at `open`.
    fn argument(&mut self, open: usize) -> Result<RawPiece<'a>, Error> {
        let position = self.position()?;
        self.ws();
        let mut parts = Parts {
            open,
            ..Parts::default()
        };
        let (spec, ty) = self.format(&mut parts)?;
        // The implicit index after the spec's (`{:.*}`).
        let position = position.unwrap_or_else(|| {
            self.next_arg += 1;
            Position::Next(self.next_arg - 1)
        });
        Ok(RawPiece::Arg(position, spec, ty, parts))
    }

    fn position(&mut self) -> Result<Option<Position<'a>>, Error> {
        if let Some(index) = self.integer()? {
            return Ok(Some(Position::Index(usize::from(index))));
        }
        if !self.peek().is_some_and(is_id_start) {
            return Ok(None);
        }
        let word = self.word()?;
        // `r#name` (rustc's "raw identifiers are not supported").
        if word == "r" && self.peek() == Some('#') && self.peek2().is_some_and(is_id_start) {
            return Err(Error::Invalid);
        }
        Ok(Some(Position::Name(word)))
    }

    fn format(&mut self, parts: &mut Parts) -> Result<(Spec<Position<'a>>, &'a str), Error> {
        let mut spec = Spec::default();
        if !self.eat(':') {
            return Ok((spec, ""));
        }
        if let (Some(c), Some('<' | '>' | '^')) = (self.peek(), self.peek2()) {
            self.at += 1;
            spec.fill = Some(c);
        }
        for (c, align) in [('<', 0), ('>', 1), ('^', 2)] {
            if self.eat(c) {
                spec.align = align;
                break;
            }
        }
        if self.eat('+') {
            spec.plus = true;
        } else if self.eat('-') {
            spec.minus = true;
        }
        spec.alternate = self.eat('#');
        let mut have_width = false;
        parts.width = self.pos();
        if self.eat('0') {
            // `0$` is a width argument, not the zero flag.
            if self.eat('$') {
                spec.width = Some(RawCount::Arg(Position::Index(0)));
                have_width = true;
            } else {
                spec.zero_pad = true;
            }
        }
        if !have_width {
            parts.width = self.pos();
            spec.width = self.count()?;
        }
        parts.precision = self.pos();
        if self.eat('.') {
            spec.precision = if self.eat('*') {
                self.next_arg += 1;
                Some(RawCount::Arg(Position::Next(self.next_arg - 1)))
            } else {
                self.count()?
            };
        }
        parts.ty = self.pos();
        let ty = if self.eat('x') {
            if self.eat('?') {
                spec.debug_hex = 1;
                "?"
            } else {
                "x"
            }
        } else if self.eat('X') {
            if self.eat('?') {
                spec.debug_hex = 2;
                "?"
            } else {
                "X"
            }
        } else if self.eat('?') {
            if matches!(self.peek(), Some('#' | 'x' | 'X')) {
                return Err(Error::Wider);
            }
            "?"
        } else {
            self.word()?
        };
        Ok((spec, ty))
    }

    fn count(&mut self) -> Result<Option<RawCount<Position<'a>>>, Error> {
        if let Some(n) = self.integer()? {
            return Ok(Some(match self.eat('$') {
                true => RawCount::Arg(Position::Index(usize::from(n))),
                false => RawCount::Is(n),
            }));
        }
        let start = self.at;
        let word = self.word()?;
        if !word.is_empty() && self.eat('$') {
            return Ok(Some(RawCount::Arg(Position::Name(word))));
        }
        self.at = start;
        Ok(None)
    }

    /// An identifier or keyword, not a lone `_`.
    fn word(&mut self) -> Result<&'a str, Error> {
        let start = self.pos();
        if !self.peek().is_some_and(is_id_start) {
            return Ok("");
        }
        self.at += 1;
        while self.peek().is_some_and(is_id_continue) {
            self.at += 1;
        }
        let word = &self.text[start..self.pos()];
        if word == "_" {
            return Err(Error::Invalid);
        }
        Ok(word)
    }

    fn integer(&mut self) -> Result<Option<u16>, Error> {
        let (mut value, mut found, mut overflow) = (0u16, false, false);
        while let Some(digit) = self.peek().and_then(|c| c.to_digit(10)) {
            self.at += 1;
            let (times, a) = value.overflowing_mul(10);
            let (sum, b) = times.overflowing_add(digit as u16);
            overflow |= a || b;
            value = sum;
            found = true;
        }
        if overflow {
            return Err(Error::Count);
        }
        Ok(found.then_some(value))
    }
}

/// One formatting argument.
#[derive(Clone, Debug)]
struct Arg {
    /// A named or captured argument's name.
    name: Option<String>,
    source: Source,
}

#[derive(Clone, Debug)]
enum Source {
    /// The invocation's tokens `first..end`.
    Tokens(usize, usize),
    /// A name the template captures.
    Captured,
}

/// What the invocation holds.
struct Input {
    template: String,
    /// The template literal's span (the captures' site).
    literal: Span,
    args: Vec<Arg>,
}

/// The identifier a template's `{name}` captures: a keyword's is its raw
/// one (`{type}` captures `r#type`), but for a path's (`{self}`).
fn captured_identifier(name: &str) -> String {
    match crate::lexer::keyword(name.as_bytes()) {
        Some(k) if k.can_be_raw() => format!("r#{name}"),
        _ => name.to_owned(),
    }
}

/// rustc's `make_format_args`: the template's pieces, resolving each
/// placeholder's arguments (capturing unknown names); `args` gains the
/// captures.
fn resolve(template: &str, args: &mut Vec<Arg>, direct: bool) -> Result<Vec<Piece>, Error> {
    let raw = Parser::new(template).pieces()?;
    let explicit = args.len();
    let mut used = vec![false; explicit];
    let mut invalid = false;
    let mut no_capture = false;
    let mut lookup = |position: Position<'_>, args: &mut Vec<Arg>| -> usize {
        match position {
            Position::Next(index) | Position::Index(index) => {
                if index < explicit {
                    used[index] = true;
                } else {
                    invalid = true;
                }
                index
            }
            Position::Name(name) => match args.iter().position(|a| a.name.as_deref() == Some(name))
            {
                Some(index) => {
                    if index < explicit {
                        used[index] = true;
                    }
                    index
                }
                None => {
                    // Only a template written as a literal captures
                    // (rustc's `is_direct_literal`, RFC 2795).
                    if !direct {
                        no_capture = true;
                    }
                    args.push(Arg {
                        name: Some(name.to_owned()),
                        source: Source::Captured,
                    });
                    args.len() - 1
                }
            },
        }
    };
    let mut pieces = Vec::new();
    let mut literal = String::new();
    for piece in raw {
        let (position, spec, ty) = match piece {
            RawPiece::Lit(text) => {
                literal.push_str(text);
                continue;
            }
            RawPiece::Arg(position, spec, ty, _) => (position, spec, ty),
        };
        if !literal.is_empty() {
            pieces.push(Piece::Lit(std::mem::take(&mut literal)));
        }
        let arg = lookup(position, args);
        let tr = Trait::of(ty).ok_or(Error::Wider)?;
        let mut count = |count: Option<RawCount<Position<'_>>>| match count {
            Some(RawCount::Is(n)) => Some(RawCount::Is(n)),
            Some(RawCount::Arg(position)) => Some(RawCount::Arg(lookup(position, args))),
            None => None,
        };
        // rustc resolves the precision before the width.
        let precision = count(spec.precision);
        let width = count(spec.width);
        let spec = Spec {
            width,
            precision,
            fill: spec.fill,
            align: spec.align,
            plus: spec.plus,
            minus: spec.minus,
            alternate: spec.alternate,
            zero_pad: spec.zero_pad,
            debug_hex: spec.debug_hex,
        };
        pieces.push(Piece::Hole(Placeholder { arg, tr, spec }));
    }
    if !literal.is_empty() {
        pieces.push(Piece::Lit(literal));
    }
    if no_capture {
        return Err(Error::NoArgNamed);
    }
    if invalid {
        return Err(Error::Range);
    }
    if let Some(unused) = used.iter().position(|&used| !used) {
        return Err(Error::Unused(unused));
    }
    Ok(pieces)
}

/// Where in `template`, which takes `explicit` arguments, rustc places
/// the error [`resolve`] found in it: what its grammar stopped at, a
/// trait there is not, or a reference to an argument that is not given.
#[cold]
fn fault(template: &str, explicit: usize) -> Option<usize> {
    let mut parser = Parser::new(template);
    let raw = match parser.pieces() {
        Ok(raw) => raw,
        Err(Error::Count) => {
            let digits = |c: &(usize, char)| c.1.is_ascii_digit();
            let count = parser.chars[..parser.at]
                .iter()
                .rev()
                .take_while(|c| digits(c));
            return count.last().map(|c| c.0);
        }
        Err(Error::Unmatched) => return Some(parser.chars[parser.at - 1].0),
        Err(_) => return Some(parser.pos()),
    };
    // With a numbered reference, the first past the arguments; without
    // one, every implicit placeholder, of which the first leads.
    let (mut numbered, mut past, mut implicit) = (false, None, None);
    for piece in raw {
        let RawPiece::Arg(position, spec, ty, parts) = piece else {
            continue;
        };
        if Trait::of(ty).is_none() {
            return Some(parts.ty);
        }
        let counted = |count: Option<RawCount<Position<'_>>>| match count {
            Some(RawCount::Arg(Position::Next(index) | Position::Index(index))) => Some(index),
            _ => None,
        };
        let argument = match position {
            Position::Next(index) | Position::Index(index) => Some(index),
            Position::Name(_) => None,
        };
        for (index, at) in [
            (argument, parts.open + 1),
            (counted(spec.width), parts.width),
            (counted(spec.precision), parts.precision),
        ] {
            if index.is_some_and(|index| index >= explicit) {
                past = past.or(Some(at));
            }
        }
        let star = matches!(spec.precision, Some(RawCount::Arg(Position::Next(_))));
        numbered |= matches!(position, Position::Index(_))
            || matches!(spec.width, Some(RawCount::Arg(Position::Index(_))))
            || matches!(spec.precision, Some(RawCount::Arg(Position::Index(_))));
        implicit = implicit.or(match position {
            Position::Next(_) => Some(parts.open),
            _ if star => Some(parts.precision),
            _ => None,
        });
    }
    if numbered { past } else { implicit }
}

/// Every argument index the pieces name (rustc's
/// `for_all_argument_indexes`).
fn for_each_index(pieces: &mut [Piece], mut f: impl FnMut(&mut usize)) {
    for piece in pieces {
        let Piece::Hole(p) = piece else { continue };
        f(&mut p.arg);
        for count in [&mut p.spec.width, &mut p.spec.precision] {
            if let Some(RawCount::Arg(index)) = count {
                f(index);
            }
        }
    }
}

/// rustc's `inline_literals`: a default display placeholder of a literal
/// argument (`inline[i]`) becomes its text; arguments no longer used are
/// removed.
fn inline_literals(pieces: &mut [Piece], args: &mut Vec<Arg>, inline: &[Option<String>]) {
    let mut inlined = vec![false; args.len()];
    for piece in pieces.iter_mut() {
        if let Piece::Hole(p) = piece
            && p.tr == Trait::Display
            && p.spec.is_default()
            && let Some(Some(text)) = inline.get(p.arg)
        {
            inlined[p.arg] = true;
            *piece = Piece::Lit(text.clone());
        }
    }
    if !inlined.contains(&true) {
        return;
    }
    for_each_index(pieces, |index| inlined[*index] = false);
    let mut map = Vec::with_capacity(args.len());
    let mut kept = 0;
    for &removed in &inlined {
        map.push(kept);
        kept += usize::from(!removed);
    }
    let mut at = 0;
    args.retain(|_| {
        at += 1;
        !inlined[at - 1]
    });
    for_each_index(pieces, |index| *index = map[*index]);
}

/// An `Argument` the lowering builds: its argument and constructor
/// (`None` for a count's `from_usize`).
type ArgUse = (usize, Option<Trait>);

/// The lowering (rustc's `expand_format_args`): `Ok(text)` for a template
/// of literals only, else the byte code and the `Argument`s in order.
fn encode(pieces: &[Piece]) -> Result<String, (Vec<u8>, Vec<ArgUse>)> {
    let empty = [Piece::Lit(String::new())];
    let pieces = if pieces.is_empty() {
        &empty[..]
    } else {
        pieces
    };
    let mut uses: Vec<ArgUse> = Vec::new();
    let mut index: FxMap<ArgUse, usize> = FxMap::default();
    let mut position = |key: ArgUse, uses: &mut Vec<ArgUse>| {
        *index.entry(key).or_insert_with(|| {
            uses.push(key);
            uses.len() - 1
        })
    };
    let mut code = Vec::new();
    let mut pending = String::new();
    let mut implicit = 0;
    for (i, piece) in pieces.iter().enumerate() {
        match piece {
            Piece::Lit(text) => {
                pending.push_str(text);
                if matches!(pieces.get(i + 1), Some(Piece::Lit(_))) {
                    continue;
                }
                if i + 1 == pieces.len() && code.is_empty() {
                    return Ok(pending);
                }
                // Chunks of at most `u16::MAX` bytes at character
                // boundaries.
                let mut rest = pending.as_str();
                while !rest.is_empty() {
                    let mut len = rest.len().min(usize::from(u16::MAX));
                    while !rest.is_char_boundary(len) {
                        len -= 1;
                    }
                    if len < 0x80 {
                        code.push(len as u8);
                    } else {
                        code.push(0x80);
                        code.extend_from_slice(&(len as u16).to_le_bytes());
                    }
                    code.extend_from_slice(&rest.as_bytes()[..len]);
                    rest = &rest[len..];
                }
                pending.clear();
            }
            Piece::Hole(p) => {
                let start = code.len();
                code.push(0xC0);
                let at = position((p.arg, Some(p.tr)), &mut uses);
                let o = &p.spec;
                let flags: u32 = o.fill.unwrap_or(' ') as u32
                    | u32::from(o.plus) << 21
                    | u32::from(o.minus) << 22
                    | u32::from(o.alternate) << 23
                    | u32::from(o.zero_pad) << 24
                    | u32::from(o.debug_hex == 1) << 25
                    | u32::from(o.debug_hex == 2) << 26
                    | u32::from(o.width.is_some()) << 27
                    | u32::from(o.precision.is_some()) << 28
                    | o.align << 29;
                if flags != 0x6000_0020 {
                    code[start] |= 1;
                    code.extend_from_slice(&flags.to_le_bytes());
                    for (count, present, indirect) in
                        [(o.width, 1u8 << 1, 1u8 << 4), (o.precision, 1 << 2, 1 << 5)]
                    {
                        let (is_arg, value) = match count {
                            None => continue,
                            Some(RawCount::Is(n)) => (false, n),
                            Some(RawCount::Arg(arg)) => {
                                (true, position((arg, None), &mut uses) as u16)
                            }
                        };
                        if is_arg || value != 0 {
                            code[start] |= present | if is_arg { indirect } else { 0 };
                            code.extend_from_slice(&value.to_le_bytes());
                        }
                    }
                }
                if implicit != at {
                    code[start] |= 1 << 3;
                    code.extend_from_slice(&(at as u16).to_le_bytes());
                }
                implicit = at + 1;
            }
        }
    }
    code.push(0);
    Err((code, uses))
}

/// A token of the expansion, before it is spelled as a [`Part`].
enum Out {
    Word(&'static str),
    Punct(Punct, &'static str),
    Owned(TokenKind, String),
    /// The invocation's tokens `first..end`.
    Input(usize, usize),
    /// A captured name at the template literal.
    Captured(String),
}

const AND: Out = Out::Punct(Punct::And, "&");
const COMMA: Out = Out::Punct(Punct::Comma, ",");
const DOT: Out = Out::Punct(Punct::Dot, ".");
const OPEN_BRACE: Out = Out::Punct(Punct::OpenBrace, "{");
const CLOSE_BRACE: Out = Out::Punct(Punct::CloseBrace, "}");
const EQ: Out = Out::Punct(Punct::Eq, "=");
const SEMI: Out = Out::Punct(Punct::Semi, ";");
const SEP: Out = Out::Punct(Punct::PathSep, "::");
const OPEN: Out = Out::Punct(Punct::OpenParen, "(");
const CLOSE: Out = Out::Punct(Punct::CloseParen, ")");

/// The expansion's tokens for `args` and the lowering `encoded`, with
/// `from_str_nonconst` unless `allow_const`.
fn spell(
    args: &[Arg],
    encoded: Result<String, (Vec<u8>, Vec<ArgUse>)>,
    allow_const: bool,
) -> Vec<Out> {
    let (code, uses) = match encoded {
        Ok(text) => {
            let ctor = if allow_const {
                "from_str"
            } else {
                "from_str_nonconst"
            };
            let literal = super::builtins::string_literal(&text);
            return vec![
                Out::Word("$format_arguments"),
                SEP,
                Out::Word(ctor),
                OPEN,
                Out::Owned(TokenKind::Str, literal),
                CLOSE,
            ];
        }
        Err(lowered) => lowered,
    };
    let binding = || [Out::Word("super"), Out::Word("let"), Out::Word("args"), EQ];
    let mut out = vec![OPEN_BRACE];
    out.extend(binding());
    out.push(OPEN);
    for arg in args {
        out.extend([AND, OPEN]);
        match arg.source {
            Source::Tokens(first, end) => out.push(Out::Input(first, end)),
            Source::Captured => {
                let name = arg.name.as_deref().unwrap_or_default();
                out.push(Out::Captured(captured_identifier(name)));
            }
        }
        out.extend([CLOSE, COMMA]);
    }
    out.extend([CLOSE, SEMI]);
    out.extend(binding());
    out.push(Out::Punct(Punct::OpenBracket, "["));
    for (arg, tr) in uses {
        let ctor = tr.map_or("from_usize", Trait::constructor);
        out.extend([
            Out::Word("$format_argument"),
            SEP,
            Out::Word(ctor),
            OPEN,
            Out::Word("args"),
            DOT,
        ]);
        out.extend([
            Out::Owned(TokenKind::Integer, arg.to_string()),
            CLOSE,
            COMMA,
        ]);
    }
    out.extend([Out::Punct(Punct::CloseBracket, "]"), SEMI]);
    out.extend([
        Out::Word("unsafe"),
        OPEN_BRACE,
        Out::Word("$format_arguments"),
        SEP,
        Out::Word("new"),
        OPEN,
    ]);
    out.extend([
        Out::Owned(
            TokenKind::ByteStr,
            super::builtins::byte_string_literal(&code),
        ),
        COMMA,
        AND,
        Out::Word("args"),
    ]);
    out.extend([CLOSE, CLOSE_BRACE, CLOSE_BRACE]);
    out
}

/// The text of a literal argument rustc inlines (`try_inline_lit` after
/// `peel_parens_and_refs`): a string, or an integer within its type.
fn inline_text(
    (src, toks): (&str, &[Tok]),
    (mut first, mut end): (usize, usize),
    on: Platform,
) -> Option<String> {
    let punct = |at: usize| match toks.get(at)?.kind? {
        TokenKind::Punct(p) => Some(p),
        _ => None,
    };
    loop {
        match punct(first) {
            Some(Punct::And | Punct::AndAnd) => {
                first += 1;
                if toks
                    .get(first)
                    .is_some_and(|t| t.kw == Some(crate::lexer::Keyword::Mut))
                {
                    first += 1;
                }
            }
            Some(Punct::OpenParen)
                if punct(end - 1) == Some(Punct::CloseParen) && closes(toks, first, end - 1) =>
            {
                first += 1;
                end -= 1;
            }
            _ => break,
        }
        if first >= end {
            return None;
        }
    }
    if end != first + 1 {
        return None;
    }
    let tok = toks[first];
    let kind = tok.kind?;
    let mut scratch = Vec::new();
    match crate::literal::decode(
        src,
        Token {
            span: tok.span,
            kind,
        },
        &mut scratch,
    )
    .ok()??
    {
        Literal::Str(text) if matches!(kind, TokenKind::Str | TokenKind::RawStr) => {
            Some(text.to_owned())
        }
        Literal::Int(int) => {
            let max = match int.ty {
                None => i32::MAX as u128,
                Some(ty) if ty.is_signed() => (1u128 << (ty.bits(on) - 1)) - 1,
                Some(ty) => u128::MAX >> (128 - ty.bits(on)),
            };
            (int.magnitude <= max).then(|| int.magnitude.to_string())
        }
        _ => None,
    }
}

/// Whether the `(` at `open` closes at `close`.
fn closes(toks: &[Tok], open: usize, close: usize) -> bool {
    let mut depth = 0usize;
    for (at, tok) in toks.iter().enumerate().take(close + 1).skip(open) {
        match tok.kind {
            Some(TokenKind::Punct(Punct::OpenParen | Punct::OpenBracket | Punct::OpenBrace)) => {
                depth += 1
            }
            Some(TokenKind::Punct(Punct::CloseParen | Punct::CloseBracket | Punct::CloseBrace)) => {
                depth -= 1;
                if depth == 0 {
                    return at == close;
                }
            }
            _ => {}
        }
    }
    false
}

/// Where a failed invocation reports.
enum Failure {
    /// The reference's location-free errors: where rustc places one, or
    /// [`NONE`] at the invocation.
    Bare(Error, u32),
    /// At an offset of the invocation's file, after the commit, and where
    /// rustc places it.
    At(u32, Error, u32),
    /// At the invocation, inside its parent expansions.
    Site(Error),
    /// A syntax error at an offset, before the commit.
    Syntax(u32, Cow<'static, str>),
}

impl Session<'_> {
    /// Expands invocation `p` of a `format_args!` family builtin `mac`
    /// (`newline`: `format_args_nl!`). A template that is not a string
    /// literal expands first (rustc's `expr_to_spanned_string`: only the
    /// first argument's invocations, eagerly).
    pub(super) fn expand_format(
        &mut self,
        p: Pending,
        mac: u32,
        newline: bool,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let source = &self.c.krate.files[file as usize];
        let Kind::Macro { capture, .. } = source.ast.node(p.node).kind else {
            unreachable!("an invocation is a macro node");
        };
        let close = source.ast.capture(capture).span.hi - 1;
        let mut toks = std::mem::take(&mut self.toks);
        super::builtins::flatten(&source.ast.capture(capture).forest, &source.text, &mut toks);
        let literal = template_literal(&source.text, &toks);
        let input = literal.map(|(template, span)| {
            self.format_list(file, &toks, 1, close).map(|args| Input {
                template,
                literal: span,
                args,
            })
        });
        self.toks = toks;
        match input {
            Some(Ok(input)) => self.format_expansion(p, mac, None, input, (newline, true)),
            Some(Err(failure)) => Err(self.format_failure(&p, mac, failure)),
            None if self.toks.is_empty() => {
                Err(self.format_failure(&p, mac, Failure::Site(Error::NotLiteral)))
            }
            None => {
                let id = self.commit(&p, mac, crate::names::NONE, 1);
                self.wait_eager(p, id, super::Awaited::Format(newline))
            }
        }
    }

    /// Finishes committed invocation `p` (expansion `id`) once its
    /// template argument, the first of `args`, has expanded.
    pub(super) fn finish_format(
        &mut self,
        p: Pending,
        id: u32,
        args: crate::syntax::NodeId,
        newline: bool,
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let mac = self.state().invocations[id as usize].mac;
        let source = &self.c.krate.files[file as usize];
        let ast = &source.ast;
        let first = match ast.node(args).kind {
            Kind::Expansion { items, .. } => ast
                .list(items)
                .first()
                .map(|&raw| crate::syntax::NodeId::from_index(raw)),
            _ => None,
        };
        let template = first.and_then(|node| match ast.node(node).kind {
            Kind::Literal(lit) => match ast.literal_value(&source.text, lit) {
                Literal::Str(text) => Some((text.to_owned(), ast.node(node).span)),
                _ => None,
            },
            _ => None,
        });
        let Some((template, span)) = template else {
            return Err(self.format_failure(&p, mac, Failure::Site(Error::NotLiteral)));
        };
        // The arguments after the template, as written.
        let Kind::Macro { capture, .. } = ast.node(p.node).kind else {
            unreachable!("an invocation is a macro node");
        };
        let close = ast.capture(capture).span.hi - 1;
        let mut toks = std::mem::take(&mut self.toks);
        super::builtins::flatten(&ast.capture(capture).forest, &source.text, &mut toks);
        let listed = self
            .format_expr_end(file, &toks, 0, close)
            .and_then(|end| self.format_list(file, &toks, end, close));
        self.toks = toks;
        match listed {
            Ok(args) => self.format_expansion(
                p,
                mac,
                Some(id),
                Input {
                    template,
                    literal: span,
                    args,
                },
                (newline, false),
            ),
            Err(failure) => Err(self.format_failure(&p, mac, failure)),
        }
    }

    /// Resolves and lowers `input` of invocation `p` (committed as `id`
    /// if eager) and installs its expansion; `direct`: whether the
    /// template is a literal as written, which alone may capture.
    fn format_expansion(
        &mut self,
        p: Pending,
        mac: u32,
        id: Option<u32>,
        mut input: Input,
        (newline, direct): (bool, bool),
    ) -> Result<(), ExpandError> {
        let file = p.ctx.file;
        let platform = self.state().config.platform;
        if newline {
            input.template.push('\n');
        }
        let mut toks = std::mem::take(&mut self.toks);
        let source = &self.c.krate.files[file as usize];
        let Kind::Macro { capture, .. } = source.ast.node(p.node).kind else {
            unreachable!("an invocation is a macro node");
        };
        super::builtins::flatten(&source.ast.capture(capture).forest, &source.text, &mut toks);
        let explicit = input.args.len();
        let resolved = resolve(&input.template, &mut input.args, direct).map_err(|error| {
            let at = match error {
                Error::Unused(arg) => match input.args[arg].source {
                    Source::Tokens(first, _) => toks[first].span.lo,
                    Source::Captured => input.literal.lo,
                },
                _ if !direct => input.literal.lo,
                _ => fault(&input.template, explicit).map_or(input.literal.lo, |at| {
                    crate::literal::written(&source.text, input.literal, at)
                }),
            };
            match error {
                Error::Unmatched => Failure::At(input.literal.lo, error, at),
                _ => Failure::Bare(error, at),
            }
        });
        let out = resolved.map(|mut pieces| {
            // Captures count; inlining does not (rustc's `allow_const`).
            let allow_const = input.args.is_empty();
            let inline: Vec<Option<String>> = (input.args.iter())
                .map(|arg| match arg.source {
                    Source::Tokens(first, end) => {
                        inline_text((&source.text, &toks), (first, end), platform)
                    }
                    Source::Captured => None,
                })
                .collect();
            inline_literals(&mut pieces, &mut input.args, &inline);
            spell(&input.args, encode(&pieces), allow_const)
        });
        self.toks = toks;
        let out = match out {
            Ok(out) => out,
            Err(Failure::At(offset, error, at)) if id.is_some() => {
                let id = id.expect("eager");
                return Err(self.format_error(id, file, (offset, at), error));
            }
            Err(failure) => return Err(self.format_failure(&p, mac, failure)),
        };
        let literal = input.literal;
        let parts: Vec<Part<'_>> = (out.iter())
            .map(|out| match out {
                Out::Word(text) => word(text),
                Out::Punct(punct, text) => Part::Text(TokenKind::Punct(*punct), text),
                Out::Owned(kind, text) => Part::Text(*kind, text),
                Out::Input(first, end) => Part::Input(*first, *end),
                Out::Captured(name) => Part::Spelled(TokenKind::Ident, literal, name),
            })
            .collect();
        match id {
            Some(id) => self.synthesize(p, mac, id, &parts),
            None => self.expand_synthesized(p, mac, &parts),
        }
    }

    /// `error` in expansion `id` at `offset` of unit `file`, which rustc
    /// places at `at`.
    fn format_error(
        &mut self,
        id: u32,
        file: u32,
        (offset, at): (u32, u32),
        error: Error,
    ) -> ExpandError {
        let stated = self.expansion_error(id, file, offset, error.message().into());
        let (k, state) = self.parts();
        let context = match syntax_context(&state.files, file, at) {
            super::INHERIT => id + 1,
            context => context,
        };
        state.tell(k, (stated.file, stated.offset), (file, at), context);
        stated
    }

    fn format_failure(&mut self, p: &Pending, mac: u32, failure: Failure) -> ExpandError {
        let lo = self.c.krate.files[p.ctx.file as usize]
            .ast
            .node(p.node)
            .span
            .lo;
        match failure {
            // The course states it without a place, which the driver's
            // report knows.
            Failure::Bare(error, at) => {
                let (k, state) = self.parts();
                let (at, context) = match at {
                    NONE => (lo, p.parent),
                    at => match syntax_context(&state.files, p.ctx.file, at) {
                        super::INHERIT => (at, p.parent),
                        context => (at, context),
                    },
                };
                state.tell(k, (0, 0), (p.ctx.file, at), context);
                ExpandError {
                    file: 0,
                    offset: 0,
                    message: error.message().into(),
                    notes: Vec::new(),
                }
            }
            Failure::At(offset, error, at) => {
                let id = self.commit(p, mac, crate::names::NONE, 0);
                self.format_error(id, p.ctx.file, (offset, at), error)
            }
            Failure::Site(error) => {
                let (k, state) = self.parts();
                state.error_at(k, (p.ctx.file, lo), p.parent, error.message().into())
            }
            Failure::Syntax(offset, message) => self.uncommitted_error(p, mac, offset, message),
        }
    }

    /// The token index after the expression at `toks[at]`.
    fn format_expr_end(
        &mut self,
        file: u32,
        toks: &[Tok],
        at: usize,
        close: u32,
    ) -> Result<usize, Failure> {
        let (k, state) = self.parts();
        let edition = k.edition_of(file);
        let src = &k.files[file as usize].text;
        let parsed = crate::syntax::parse_fragment(
            src,
            toks,
            at,
            toks[at],
            close,
            Fragment::Expr,
            &mut state.engine.macros.fragments,
            &state.files[file as usize].opaques,
            &state.engine.macros.meta_toks,
            edition,
        )
        .map_err(|error| {
            let error = crate::diagnostics::SourceError::from(error);
            Failure::Syntax(error.offset, error.message.into())
        })?;
        if parsed.end <= at
            || toks
                .get(parsed.end)
                .is_some_and(|tok| !parsed.rest.is_eof() && parsed.rest.span.lo != tok.span.lo)
        {
            return Err(Failure::Bare(Error::Comma, parsed.rest.span.lo));
        }
        Ok(parsed.end)
    }

    /// rustc's `parse_args` after the template (`toks[at..]`):
    /// comma-separated positional arguments, then named ones.
    fn format_list(
        &mut self,
        file: u32,
        toks: &[Tok],
        mut at: usize,
        close: u32,
    ) -> Result<Vec<Arg>, Failure> {
        let mut args: Vec<Arg> = Vec::new();
        let mut named = false;
        while at < toks.len() {
            if toks[at].kind != Some(TokenKind::Punct(Punct::Comma)) {
                return Err(Failure::Bare(Error::Comma, toks[at].span.lo));
            }
            at += 1;
            if at == toks.len() {
                break;
            }
            let start = toks[at].span.lo;
            let name = match (toks[at].kind, toks.get(at + 1).and_then(|t| t.kind)) {
                (
                    Some(TokenKind::Ident | TokenKind::RawIdent),
                    Some(TokenKind::Punct(Punct::Eq)),
                ) => {
                    let text = &self.c.krate.files[file as usize].text[toks[at].span.range()];
                    at += 2;
                    Some(text.strip_prefix("r#").unwrap_or(text).to_owned())
                }
                _ => None,
            };
            if at == toks.len() {
                return Err(Failure::Bare(Error::Comma, NONE));
            }
            let end = self.format_expr_end(file, toks, at, close)?;
            match &name {
                Some(name)
                    if args
                        .iter()
                        .any(|a| a.name.as_deref() == Some(name.as_str())) =>
                {
                    return Err(Failure::Bare(Error::Duplicate, start));
                }
                Some(_) => named = true,
                None if named => {
                    return Err(Failure::Bare(Error::PositionalAfterNamed, start));
                }
                None => {}
            }
            args.push(Arg {
                name,
                source: Source::Tokens(at, end),
            });
            at = end;
        }
        Ok(args)
    }
}

/// The template a string literal token (or an opaque fragment spelling
/// one, an `expr` capture of a literal) writes as the first argument
/// before a comma or the end, with its span.
fn template_literal(src: &str, toks: &[Tok]) -> Option<(String, Span)> {
    let first = *toks.first()?;
    if toks
        .get(1)
        .is_some_and(|tok| tok.kind != Some(TokenKind::Punct(Punct::Comma)))
    {
        return None;
    }
    let (span, kind) = match first.kind? {
        kind @ (TokenKind::Str | TokenKind::RawStr) => (first.span, kind),
        TokenKind::Opaque => {
            let mut lexer = crate::lexer::Lexer::at(src, first.span.lo as usize);
            match lexer.next_token() {
                Some(Ok(token))
                    if token.span == first.span
                        && matches!(token.kind, TokenKind::Str | TokenKind::RawStr) =>
                {
                    (token.span, token.kind)
                }
                _ => return None,
            }
        }
        _ => return None,
    };
    let mut scratch = Vec::new();
    match crate::literal::decode(src, Token { span, kind }, &mut scratch) {
        Ok(Some(Literal::Str(text))) => Some((text.to_owned(), span)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lowered(template: &str, n: usize) -> Result<String, (Vec<u8>, Vec<ArgUse>)> {
        let mut args: Vec<Arg> = (0..n)
            .map(|i| Arg {
                name: None,
                source: Source::Tokens(i, i + 1),
            })
            .collect();
        let pieces = resolve(template, &mut args, true).expect("valid");
        encode(&pieces)
    }

    #[test]
    fn literal_only() {
        assert_eq!(lowered("hello {{x}}", 0), Ok("hello {x}".to_owned()));
        assert_eq!(lowered("", 0), Ok(String::new()));
    }

    #[test]
    fn byte_code() {
        // `"hello {}\n"` (the reference's consumer data: `\xC0\x01\n\0`).
        let (code, uses) = lowered("hello {}\n", 1).expect_err("placeholders");
        assert_eq!(code, b"\x06hello \xC0\x01\n\x00");
        assert_eq!(uses, vec![(0, Some(Trait::Display))]);
        // Placeholders name `Argument` positions, not arguments.
        let (code, uses) = lowered("{1} {0:x} {1:?}", 2).expect_err("placeholders");
        assert_eq!(code, b"\xC0\x01 \xC0\x01 \xC0\x00");
        assert_eq!(
            uses,
            vec![
                (1, Some(Trait::Display)),
                (0, Some(Trait::LowerHex)),
                (1, Some(Trait::Debug))
            ]
        );
        let (code, _) = lowered("{0} {0}", 1).expect_err("placeholders");
        assert_eq!(code, b"\xC0\x01 \xC8\x00\x00\x00");
        let (code, uses) = lowered("{:>1$.2}", 2).expect_err("placeholders");
        assert_eq!(code, b"\xD7\x20\x00\x00\x38\x01\x00\x02\x00\x00");
        assert_eq!(uses, vec![(0, Some(Trait::Display)), (1, None)]);
    }

    #[test]
    fn errors() {
        let mut args = vec![Arg {
            name: None,
            source: Source::Tokens(0, 1),
        }];
        assert_eq!(resolve("{", &mut args, true).unwrap_err(), Error::Invalid);
        assert_eq!(resolve("}", &mut args, true).unwrap_err(), Error::Unmatched);
        assert_eq!(resolve("{1}", &mut args, true).unwrap_err(), Error::Range);
        assert_eq!(resolve("x", &mut args, true).unwrap_err(), Error::Unused(0));
        assert_eq!(resolve("{:q}", &mut args, true).unwrap_err(), Error::Wider);
        assert_eq!(resolve("{:?#}", &mut args, true).unwrap_err(), Error::Wider);
        assert_eq!(
            resolve("{:99999}", &mut args, true).unwrap_err(),
            Error::Count
        );
        assert_eq!(
            resolve("{ 0 }", &mut args, true).unwrap_err(),
            Error::Invalid
        );
        assert_eq!(fault("{} {:.*}", 1), Some(0));
        assert_eq!(fault("{x:.*} {}", 1), Some(3));
        assert_eq!(fault("{0} {:1$.7$}", 1), Some(6));
        assert_eq!(fault("{:3>70000}", 1), Some(4));
        assert_eq!(fault("{} {:q}", 2), Some(5));
        assert!(resolve("{0 } {y}", &mut args, true).is_ok());
        assert_eq!(args.len(), 2);
    }
}
