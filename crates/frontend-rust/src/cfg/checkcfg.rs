//! `--check-cfg` (PA46): the configuration options a command line expects
//! a crate's predicates to name, for the `unexpected_cfgs` lint. As in
//! rustc, the first specification turns the lint on, and the options of
//! every target ([`super::knowncfgs`]) are expected beside its own.

use std::collections::{BTreeMap, BTreeSet};

use crate::lexer::{Lexer, Punct, Token, TokenKind};
use crate::literal::{self, Literal};

const FORM: &str = "expected `cfg(name, values(\"value1\", \"value2\", ... \"valueN\"))`";

/// The values an option may have, `None` for the bare option; no set
/// allows any.
type Values = Option<BTreeSet<Option<String>>>;

/// The options a crate may name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Expected {
    names: BTreeMap<String, Values>,
    /// `cfg(any())`: every other name is expected too.
    any_name: bool,
}

/// One specification.
struct Spec {
    names: Vec<String>,
    values: Values,
}

impl Expected {
    /// The options `specs` and rustc's own table expect.
    pub fn new(specs: &[String]) -> Result<Expected, String> {
        let mut expected = Expected::default();
        for spec in specs {
            expected
                .add(spec)
                .map_err(|reason| format!("invalid `--check-cfg` argument: `{spec}` ({reason})"))?;
        }
        for line in super::knowncfgs::KNOWN.trim_start().lines() {
            let known = parse(line).expect("the table's specifications are valid");
            let Some(Spec { names, values }) = known else {
                continue;
            };
            let bare = values == Some(BTreeSet::from([None]));
            for name in names {
                // A bare option is known unless the command line says more.
                if !bare || !expected.names.contains_key(&name) {
                    expected.expect(name, &values);
                }
            }
        }
        Ok(expected)
    }

    fn add(&mut self, spec: &str) -> Result<(), &'static str> {
        match parse(spec)? {
            None => self.any_name = true,
            Some(Spec { names, values }) => {
                for name in names {
                    self.expect(name, &values);
                }
            }
        }
        Ok(())
    }

    fn expect(&mut self, name: String, values: &Values) {
        let known = self
            .names
            .entry(name)
            .or_insert_with(|| Some(BTreeSet::new()));
        match (known, values) {
            (Some(known), Some(values)) => known.extend(values.iter().cloned()),
            (known, None) => *known = None,
            (None, Some(_)) => {}
        }
    }

    /// What is unexpected about a predicate demanding `name`, with `value`
    /// if it has one.
    pub fn unexpected(&self, name: &str, value: Option<&str>) -> Option<String> {
        match self.names.get(name) {
            Some(Some(values)) if !values.contains(&value.map(str::to_owned)) => {
                let value = value.map_or_else(|| "(none)".to_owned(), |value| format!("`{value}`"));
                Some(format!("unexpected `cfg` condition value: {value}"))
            }
            None if !self.any_name => Some(format!("unexpected `cfg` condition name: `{name}`")),
            _ => None,
        }
    }
}

/// Reads one `cfg(...)` specification: `None` for `cfg(any())`.
fn parse(spec: &str) -> Result<Option<Spec>, &'static str> {
    let mut tokens = Vec::new();
    let mut lexer = Lexer::at(spec, 0);
    while let Some(token) = lexer.next_token() {
        let token = token.map_err(|_| FORM)?;
        if token.kind != TokenKind::Whitespace {
            tokens.push(token);
        }
    }
    let mut parser = Parser {
        spec,
        tokens: &tokens,
    };
    if parser.word() != Some("cfg") {
        return Err(FORM);
    }
    let parsed = parser.arguments()?;
    match parser.tokens.is_empty() {
        true => Ok(parsed),
        false => Err(FORM),
    }
}

struct Parser<'t> {
    spec: &'t str,
    tokens: &'t [Token],
}

impl<'t> Parser<'t> {
    fn eat(&mut self, punct: Punct) -> bool {
        let found = matches!(self.tokens, [first, ..] if first.kind == TokenKind::Punct(punct));
        if found {
            self.tokens = &self.tokens[1..];
        }
        found
    }

    /// An identifier, by its name.
    fn word(&mut self) -> Option<&'t str> {
        let (first, rest) = self.tokens.split_first()?;
        let name = &self.spec[first.span.range()];
        let name = match first.kind {
            TokenKind::Ident => name,
            TokenKind::RawIdent => name.strip_prefix("r#").unwrap_or(name),
            _ => return None,
        };
        self.tokens = rest;
        Some(name)
    }

    fn string(&mut self) -> Option<String> {
        let (first, rest) = self.tokens.split_first()?;
        if !matches!(first.kind, TokenKind::Str | TokenKind::RawStr) {
            return None;
        }
        let mut scratch = Vec::new();
        let Ok(Some(Literal::Str(text))) = literal::decode(self.spec, *first, &mut scratch) else {
            return None;
        };
        self.tokens = rest;
        Some(text.to_owned())
    }

    /// `()`.
    fn nothing(&mut self) -> bool {
        self.eat(Punct::OpenParen) && self.eat(Punct::CloseParen)
    }

    /// The comma after an element, or the list's end, which is `true`.
    fn ends(&mut self) -> Result<bool, &'static str> {
        let comma = self.eat(Punct::Comma);
        match self.eat(Punct::CloseParen) {
            true => Ok(true),
            false if comma => Ok(false),
            false => Err(FORM),
        }
    }

    fn arguments(&mut self) -> Result<Option<Spec>, &'static str> {
        if !self.eat(Punct::OpenParen) {
            return Err(FORM);
        }
        let mut names = Vec::new();
        let mut values: Option<Values> = None;
        let mut any = false;
        let mut done = self.eat(Punct::CloseParen);
        while !done {
            let word = self
                .word()
                .ok_or("`cfg()` arguments must be simple identifiers, `any()` or `values(...)`")?;
            let list = matches!(self.tokens, [first, ..] if first.kind == TokenKind::Punct(Punct::OpenParen));
            match word {
                "any" if list => {
                    if any {
                        return Err("`any()` cannot be specified multiple times");
                    }
                    any = true;
                    if !self.nothing() {
                        return Err("`any()` takes no argument");
                    }
                }
                "values" if list => {
                    if names.is_empty() {
                        return Err("`values()` cannot be specified before the names");
                    }
                    if values.is_some() {
                        return Err("`values()` cannot be specified multiple times");
                    }
                    values = Some(self.values()?);
                }
                _ if list => return Err(FORM),
                _ if values.is_some() => return Err("`cfg()` names cannot be after values"),
                "crate" | "self" | "super" | "Self" => {
                    return Err("malformed `cfg` input, expected a valid identifier");
                }
                _ => names.push(word.to_owned()),
            }
            done = self.ends()?;
        }
        match any {
            true if names.is_empty() => Ok(None),
            true => Err("`cfg(any())` can only be provided in isolation"),
            // Names alone are bare options.
            false => Ok(Some(Spec {
                names,
                values: values.unwrap_or_else(|| Some(BTreeSet::from([None]))),
            })),
        }
    }

    /// The parenthesized strings, `none()` and `any()` of `values`.
    fn values(&mut self) -> Result<Values, &'static str> {
        const ELEMENTS: &str = "`values()` arguments must be string literals, `none()` or `any()`";
        let mut values = BTreeSet::new();
        let mut any = false;
        self.eat(Punct::OpenParen);
        let mut done = self.eat(Punct::CloseParen);
        while !done {
            match self.string() {
                Some(value) => {
                    values.insert(Some(value));
                }
                None => match self.word() {
                    Some("any") if any => {
                        return Err("`any()` in `values()` cannot be specified multiple times");
                    }
                    Some("any") => {
                        any = true;
                        if !self.nothing() {
                            return Err("`any()` in `values()` takes no argument");
                        }
                    }
                    Some("none") => {
                        values.insert(None);
                        if !self.nothing() {
                            return Err("`none()` in `values()` takes no argument");
                        }
                    }
                    _ => return Err(ELEMENTS),
                },
            }
            done = self.ends()?;
        }
        match any {
            true if values.is_empty() => Ok(None),
            true => Err(
                "`values()` arguments cannot specify string literals and `any()` at the same time",
            ),
            false => Ok(Some(values)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Expected;

    fn expected(specs: &[&str]) -> Result<Expected, String> {
        let specs: Vec<String> = specs.iter().map(|spec| (*spec).to_owned()).collect();
        Expected::new(&specs)
    }

    #[test]
    fn specifications_follow_rustc() {
        for spec in [
            "cfg(docsrs,test)",
            "cfg(feature, values(\"a\", \"b\"))",
            "cfg(feature, values())",
            "cfg(a, values(none(), \"x\",),)",
            "cfg(a, values(any()))",
            "cfg(any())",
            "cfg(r#true, true)",
            "cfg()",
        ] {
            assert!(expected(&[spec]).is_ok(), "{spec}");
        }
        for spec in [
            "names(a)",
            "cfg(\"a\")",
            "cfg(a",
            "cfg(a) b",
            "cfg(a, values(b))",
            "cfg(values(\"b\"))",
            "cfg(a, values(), b)",
            "cfg(a, values(), values())",
            "cfg(a, any())",
            "cfg(any(), any())",
            "cfg(a, values(any(), none()))",
            "cfg(self)",
            "cfg(a, , b)",
        ] {
            assert!(expected(&[spec]).is_err(), "{spec}");
        }
    }

    #[test]
    fn names_and_values_are_expected() {
        let options = expected(&[
            "cfg(docsrs)",
            "cfg(feature, values(\"a\"))",
            "cfg(feature, values(\"b\"))",
            "cfg(free, values(any()))",
        ])
        .expect("valid specifications");
        for (name, value) in [
            ("docsrs", None),
            ("feature", Some("a")),
            ("feature", Some("b")),
            ("free", None),
            ("free", Some("x")),
            ("unix", None),
            ("target_os", Some("windows")),
            ("target_has_atomic", None),
        ] {
            assert_eq!(options.unexpected(name, value), None, "{name} {value:?}");
        }
        for (name, value, message) in [
            ("test", None, "unexpected `cfg` condition name: `test`"),
            ("feature", None, "unexpected `cfg` condition value: (none)"),
            (
                "feature",
                Some("c"),
                "unexpected `cfg` condition value: `c`",
            ),
            ("docsrs", Some("x"), "unexpected `cfg` condition value: `x`"),
        ] {
            let found = options.unexpected(name, value);
            assert_eq!(found.as_deref(), Some(message));
        }
        let any = expected(&["cfg(any())"]).expect("a valid specification");
        assert_eq!(any.unexpected("whatever", None), None);
        assert!(any.unexpected("target_os", Some("none such")).is_some());
    }
}
