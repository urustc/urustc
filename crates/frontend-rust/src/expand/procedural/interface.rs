//! A macro crate's interface: its entries in source order, each with its
//! name, kind, derive helpers and definition location, and the identity of
//! the host built for it. The interface session writes it with the harness
//! that registers the entries as rustc's proc-macro harness does; a target
//! compilation reads it to resolve invocations.

use crate::attr::{AttrInput, AttrKind};
use crate::lexer::{Punct, TokenKind};
use crate::names::DefKind;
use crate::tree::NodeKind;

/// The first line of an interface file.
pub const FORMAT: &str = "urustc-proc-macro-interface 1";

/// An entry's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    Bang,
    Attribute,
    Derive,
}

impl EntryKind {
    pub fn name(self) -> &'static str {
        match self {
            EntryKind::Bang => "bang",
            EntryKind::Attribute => "attribute",
            EntryKind::Derive => "derive",
        }
    }

    fn parse(text: &str) -> Option<EntryKind> {
        Some(match text {
            "bang" => EntryKind::Bang,
            "attribute" => EntryKind::Attribute,
            "derive" => EntryKind::Derive,
            _ => return None,
        })
    }

    /// The kind of byte `byte`, in metadata and on the wire.
    pub fn from_byte(byte: u8) -> Option<EntryKind> {
        let kinds = [EntryKind::Bang, EntryKind::Attribute, EntryKind::Derive];
        kinds.into_iter().find(|&kind| kind as u8 == byte)
    }
}

/// One exported macro.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub kind: EntryKind,
    /// The macro's name: the function's, or a derive's written name.
    pub name: String,
    /// The function the harness registers.
    pub function: String,
    /// A derive's helper attributes.
    pub helpers: Vec<String>,
    /// `PATH:LINE:COLUMN` of the function's item.
    pub location: String,
}

/// A macro crate's interface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interface {
    pub crate_name: String,
    /// The macro crate's edition: rustc gives the spans a macro makes
    /// (call, mixed and def site) its definition's edition, which decides
    /// reserved words in printing and prefixes in `from_str`. An interface
    /// without the record reads as 2021.
    pub edition: crate::edition::Edition,
    pub identity: String,
    pub entries: Vec<Entry>,
}

/// The identity of the host that the library of macro crate `name` is.
pub fn library_identity(name: &str, disambiguator: &str) -> String {
    format!("{name}-{disambiguator}")
}

impl Interface {
    /// The interface file's text: one tab-separated record per line.
    pub fn text(&self) -> String {
        let mut out = format!(
            "{FORMAT}\ncrate\t{}\nedition\t{}\nidentity\t{}\nentries\t{}\n",
            self.crate_name,
            self.edition.year(),
            self.identity,
            self.entries.len()
        );
        for (at, entry) in self.entries.iter().enumerate() {
            out.push_str(&format!(
                "entry\t{at}\t{}\t{}\t{}\t{}\t{}\n",
                entry.kind.name(),
                entry.name,
                entry.function,
                entry.location,
                entry.helpers.join(",")
            ));
        }
        out.push_str("end\n");
        out
    }

    /// Reads an interface file's text.
    pub fn parse(text: &str) -> Result<Interface, &'static str> {
        const MALFORMED: &str = "malformed procedural-macro interface";
        let mut lines = text.lines().peekable();
        if lines.next() != Some(FORMAT) {
            return Err("not a urustc procedural-macro interface");
        }
        let mut field = |key: &str| -> Result<String, &'static str> {
            if key == "edition" && !lines.peek().is_some_and(|l| l.starts_with("edition\t")) {
                return Ok("2021".to_owned());
            }
            let line = lines.next().ok_or(MALFORMED)?;
            match line.split_once('\t') {
                Some((k, value)) if k == key && !value.is_empty() => Ok(value.to_owned()),
                _ => Err(MALFORMED),
            }
        };
        let crate_name = field("crate")?;
        let edition = crate::edition::Edition::parse(&field("edition")?).ok_or(MALFORMED)?;
        let identity = field("identity")?;
        let count: usize = field("entries")?.parse().map_err(|_| MALFORMED)?;
        let mut entries = Vec::with_capacity(count.min(4096));
        for at in 0..count {
            let line = lines.next().ok_or(MALFORMED)?;
            let parts: Vec<&str> = line.split('\t').collect();
            let ["entry", index, kind, name, function, location, helpers] = parts.as_slice() else {
                return Err(MALFORMED);
            };
            if index.parse::<usize>() != Ok(at) {
                return Err(MALFORMED);
            }
            entries.push(Entry {
                kind: EntryKind::parse(kind).ok_or(MALFORMED)?,
                name: (*name).to_owned(),
                function: (*function).to_owned(),
                helpers: helpers
                    .split(',')
                    .filter(|h| !h.is_empty())
                    .map(str::to_owned)
                    .collect(),
                location: (*location).to_owned(),
            });
        }
        if lines.next() != Some("end") || lines.next().is_some() {
            return Err(MALFORMED);
        }
        Ok(Interface {
            crate_name,
            edition,
            identity,
            entries,
        })
    }

    /// The harness crate: the entry table rustc's harness generates, in
    /// source order, served by the course's bridge server.
    pub fn harness(&self) -> String {
        let name = &self.crate_name;
        let mut out = format!(
            "//! The procedural-macro harness of `{name}`, generated by urustc.\n\
             #![feature(proc_macro_internals)]\n\
             #![allow(internal_features)]\n\
             extern crate proc_macro;\n\
             extern crate urustc_proc_macro_server;\n\
             extern crate {name};\n\n\
             static TABLE: [proc_macro::bridge::client::Client; {}] = [\n",
            self.entries.len()
        );
        for entry in &self.entries {
            let expand = match entry.kind {
                EntryKind::Attribute => "expand2",
                EntryKind::Bang | EntryKind::Derive => "expand1",
            };
            out.push_str(&format!(
                "    proc_macro::bridge::client::Client::{expand}({name}::{}),\n",
                entry.function
            ));
        }
        out.push_str(&format!(
            "];\n\nfn main() -> std::process::ExitCode {{\n    \
             urustc_proc_macro_server::serve(&TABLE, {:?})\n}}\n",
            self.identity
        ));
        out
    }
}

/// The entries of the guest crate of key `name`: its root functions marked
/// `#[proc_macro]`, `#[proc_macro_attribute]` or `#[proc_macro_derive]`,
/// in source order.
pub fn collect(
    expanded: &crate::expand::Expanded,
    name: &str,
) -> Result<Vec<Entry>, crate::expand::ExpandError> {
    let k = &expanded.krate;
    let Some(guest) = k.guests.iter().find(|g| k.name(g.key) == name) else {
        return Err(crate::expand::ExpandError {
            file: 0,
            offset: 0,
            message: format!("the session has no procedural-macro crate `{name}`").into(),
            notes: Vec::new(),
        });
    };
    let scope = k.modules[guest.module as usize].scope;
    let linter = crate::lints::Linter::new(expanded);
    let mut entries = Vec::new();
    for (def, d) in k.defs.iter().enumerate() {
        if d.kind != DefKind::Function || d.scope != scope {
            continue;
        }
        let attrs = linter
            .item_attrs(def as u32)
            .map_err(|error| error.locate(expanded))?;
        let file = &k.files[d.file as usize];
        let (ast, text) = (&file.ast, file.text.as_str());
        let forest = ast.attr_forest();
        let function = k.name(d.name).to_owned();
        for effect in attrs.iter() {
            let AttrKind::Normal(item) = effect.attr.kind else {
                continue;
            };
            let kind = if item.path.is_word(forest, text, "proc_macro") {
                EntryKind::Bang
            } else if item.path.is_word(forest, text, "proc_macro_attribute") {
                EntryKind::Attribute
            } else if item.path.is_word(forest, text, "proc_macro_derive") {
                EntryKind::Derive
            } else {
                continue;
            };
            let (macro_name, helpers) = match (kind, item.input) {
                (EntryKind::Derive, AttrInput::Group(group)) => derive_names(forest, text, group),
                _ => (function.clone(), Vec::new()),
            };
            let item_lo = ast.node(crate::syntax::NodeId::from_index(d.node)).span.lo;
            let (unit, offset) = expanded.state.physical(d.file, item_lo);
            let location = location(expanded, unit, offset);
            entries.push(Entry {
                kind,
                name: macro_name,
                function: function.clone(),
                helpers,
                location,
            });
        }
    }
    Ok(entries)
}

/// A derive's name and helper attributes: `Name, attributes(a, b)`.
pub(super) fn derive_names(
    forest: &crate::tree::Forest,
    text: &str,
    group: u32,
) -> (String, Vec<String>) {
    let mut name = String::new();
    let mut helpers = Vec::new();
    let mut after_attributes = false;
    for id in forest.children(group) {
        let node = forest.node(id);
        match node.kind {
            NodeKind::Token(TokenKind::Ident) if name.is_empty() => {
                name = text[node.span.range()].to_owned();
            }
            NodeKind::Token(TokenKind::Ident) => {
                after_attributes = &text[node.span.range()] == "attributes";
            }
            NodeKind::Group(_) if after_attributes => {
                for inner in forest.children(id) {
                    let n = forest.node(inner);
                    if matches!(n.kind, NodeKind::Token(TokenKind::Ident)) {
                        helpers.push(text[n.span.range()].to_owned());
                    }
                }
            }
            NodeKind::Token(TokenKind::Punct(Punct::Comma)) => {}
            _ => {}
        }
    }
    (name, helpers)
}

/// `PATH:LINE:COLUMN` of `offset` in physical unit `unit`.
fn location(expanded: &crate::expand::Expanded, unit: u32, offset: u32) -> String {
    let text = &expanded.krate.files[unit as usize].text;
    let before = &text[..(offset as usize).min(text.len())];
    let line = before.bytes().filter(|&b| b == b'\n').count() + 1;
    let column = before.len() - before.rfind('\n').map_or(0, |at| at + 1) + 1;
    let path = &expanded.state.files[unit as usize].path;
    format!("{path}:{line}:{column}")
}
