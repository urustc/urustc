//! Exported macros and deprecations in crate metadata (PA31, version 17).
//!
//! ```text
//! edition       YEAR                                                  its tokens' (version 41)
//! macros        N (NAME BODY LOCAL_INNER:u8 ALLOW:u8 DEPRECATION BUILTIN F (FEATURE)*F ENTRY)*N  exported macros, in unit order
//! macro names   M (MODULE:u32 NAME CRATE:u32 INDEX:u32)*M             published modules' public macro bindings (CRATE: 0 this one, k its k-th dependency)
//! deprecations  N (ORDINAL:u32 NOTE)*N                                published declarations deprecated in effect
//! ```
//!
//! `DEPRECATION` is `0 | 1 NOTE` and `NOTE` is `0 | 1 TEXT`: a
//! deprecation in effect and its note. A declaration's is its own
//! `#[deprecated]` or its nearest deprecated enclosing item's, as the
//! provider checked it; a re-export's own attribute does not travel (the
//! target's policy stays in force).
//!
//! `ENTRY` is `0`, or `1 KIND:u8 H (HELPER)*H LOCATION` for an
//! entry of a procedural-macro crate, which has no body (version 41,
//! [`super::host`]).
//!
//! A macro's body is its definition's delimited rules as the source
//! writes them, or, for a definition an expansion wrote, spelled from its
//! tokens: each token as written, one space wherever the source separated
//! two tokens. A client compiles it in a unit of its own when it first
//! expands, the text starting at the opening delimiter. A macro's
//! definition is a client definition after its crate's declarations; the
//! private `macro_rules!` of a source core are not declarations.

use super::wire::{Malformed, Reader, WResult, Writer};
use crate::edition::Edition;
use crate::expand::procedural::interface::EntryKind;
use crate::tree::{Forest, NodeKind};

/// An exported `macro_rules!` definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacroDecl {
    pub name: String,
    /// The spelled rules, from the opening delimiter.
    pub body: String,
    /// `#[macro_export(local_inner_macros)]`.
    pub local_inner: bool,
    /// The [`crate::expand::Allowance`] bits of its
    /// `#[allow_internal_unstable]`.
    pub allow: u8,
    /// Its deprecation in effect and note.
    pub deprecated: Option<Option<String>>,
    /// The builtin its `#[rustc_builtin_macro]` binds, or empty (version
    /// 18).
    pub builtin: String,
    /// The library features its `#[allow_internal_unstable]` grants to
    /// its expansions (version 25: core's derives and `panic!` family).
    pub features: Vec<String>,
    /// The entry it is of a procedural-macro crate (version 41).
    pub entry: Option<EntryDecl>,
}

/// An entry of a procedural-macro crate, numbered by its macro.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryDecl {
    pub kind: EntryKind,
    /// A derive's helper attributes.
    pub helpers: Vec<String>,
    /// `PATH:LINE:COLUMN` of its function.
    pub location: String,
}

impl EntryDecl {
    fn write(&self, w: &mut Writer) {
        w.u8(self.kind as u8);
        w.u32(self.helpers.len() as u32);
        self.helpers.iter().for_each(|helper| w.str(helper));
        w.str(&self.location);
    }

    fn read(r: &mut Reader<'_>) -> WResult<EntryDecl> {
        const INVALID: Malformed = Malformed("invalid metadata macro");
        let kind = EntryKind::from_byte(r.u8()?).ok_or(INVALID)?;
        let n = r.count(4)?;
        let helpers = (0..n).map(|_| r.str().map(str::to_owned));
        Ok(EntryDecl {
            kind,
            helpers: helpers.collect::<WResult<_>>()?,
            location: r.str()?.to_owned(),
        })
    }
}

/// A public macro binding of a published module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacroBinding {
    /// The module's ordinal, or [`super::ROOT`].
    pub module: u32,
    pub name: String,
    /// The macro's crate: 0 this one, `k` its `k`-th dependency (a
    /// re-export, version 41).
    pub krate: u32,
    /// The macro's index in that crate's macros.
    pub index: u32,
}

/// Why a definition's body cannot travel.
pub const DOC_BODY: &str = "doc comments in exported macro bodies";

/// The spelling of the delimited token forest `forest` over `src`: each
/// token's text, one space where the source has a gap between two tokens.
/// A documentation comment cannot be respelled as a token.
pub fn spell(forest: &Forest, src: &str) -> Result<String, &'static str> {
    spelled(forest, src, false)
}

/// A `macro` item's rules as a `macro_rules!` body (PA31 `decl_macro`):
/// its separating commas as semicolons, in the source's text when it is
/// `written` there.
pub fn spell_rules(body: &Forest, src: &str, written: bool) -> Result<String, &'static str> {
    if !written || body.len() == 0 {
        return spelled(body, src, true);
    }
    let root = body.node(0).span;
    let mut text = src[root.range()].as_bytes().to_vec();
    let mut id = 1;
    while id < body.len() {
        let node = body.node(id);
        if node.is_punct(crate::lexer::Punct::Comma) {
            text[(node.span.lo - root.lo) as usize] = b';';
        }
        id = match node.kind {
            NodeKind::Group(_) => node.after,
            NodeKind::Token(_) => id + 1,
        };
    }
    String::from_utf8(text).map_err(|_| DOC_BODY)
}

/// [`spell`], with the root group's commas as semicolons when `commas`.
fn spelled(forest: &Forest, src: &str, commas: bool) -> Result<String, &'static str> {
    let mut out = String::with_capacity(src.len().min(1 << 16));
    let mut prev: Option<u32> = None;
    let mut emit = |lo: u32, hi: u32, text: &str, out: &mut String| {
        if prev.is_some_and(|p| p < lo) {
            out.push(' ');
        }
        out.push_str(text);
        prev = Some(hi);
    };
    let at = |lo: u32, hi: u32| &src[lo as usize..hi as usize];
    // The closing delimiters of the open groups: `(after, offset)`.
    let mut closes: Vec<(u32, u32)> = Vec::new();
    for id in 0..forest.len() {
        while let Some(&(after, lo)) = closes.last()
            && after <= id
        {
            closes.pop();
            emit(lo, lo + 1, at(lo, lo + 1), &mut out);
        }
        let node = forest.node(id);
        match node.kind {
            NodeKind::Group(_) => {
                emit(
                    node.span.lo,
                    node.span.lo + 1,
                    at(node.span.lo, node.span.lo + 1),
                    &mut out,
                );
                closes.push((node.after, node.span.hi - 1));
            }
            NodeKind::Token(kind) => {
                if crate::tree::doc_comment(kind, node.span).is_some() {
                    return Err(DOC_BODY);
                }
                let text = match commas
                    && closes.len() == 1
                    && node.is_punct(crate::lexer::Punct::Comma)
                {
                    true => ";",
                    false => at(node.span.lo, node.span.hi),
                };
                emit(node.span.lo, node.span.hi, text, &mut out);
            }
        }
    }
    while let Some((_, lo)) = closes.pop() {
        emit(lo, lo + 1, at(lo, lo + 1), &mut out);
    }
    Ok(out)
}

fn write_note(w: &mut Writer, note: &Option<String>) {
    w.u8(u8::from(note.is_some()));
    if let Some(note) = note {
        w.str(note);
    }
}

fn read_note(r: &mut Reader<'_>) -> WResult<Option<String>> {
    Ok(if r.bool()? {
        Some(r.str()?.to_owned())
    } else {
        None
    })
}

/// Writes the three sections, after the edition of the crate's syntax.
pub fn write(
    w: &mut Writer,
    edition: Edition,
    macros: &[MacroDecl],
    bindings: &[MacroBinding],
    deprecated: &[(u32, Option<String>)],
) {
    w.str(edition.year());
    w.u32(macros.len() as u32);
    for m in macros {
        w.str(&m.name);
        w.str(&m.body);
        w.u8(u8::from(m.local_inner));
        w.u8(m.allow);
        w.u8(u8::from(m.deprecated.is_some()));
        if let Some(note) = &m.deprecated {
            write_note(w, note);
        }
        w.str(&m.builtin);
        w.u32(m.features.len() as u32);
        for feature in &m.features {
            w.str(feature);
        }
        w.u8(u8::from(m.entry.is_some()));
        if let Some(entry) = &m.entry {
            entry.write(w);
        }
    }
    w.u32(bindings.len() as u32);
    for b in bindings {
        w.u32(b.module);
        w.str(&b.name);
        w.u32(b.krate);
        w.u32(b.index);
    }
    w.u32(deprecated.len() as u32);
    for (ordinal, note) in deprecated {
        w.u32(*ordinal);
        write_note(w, note);
    }
}

/// The admitted sections of an artifact with `decls` declarations: every
/// macro body is delimited (its first use compiles it), every binding names a macro
/// and a module declaration, the deprecations are by increasing ordinal.
pub type Sections = (
    Edition,
    Vec<MacroDecl>,
    Vec<MacroBinding>,
    Vec<(u32, Option<String>)>,
);

pub fn read(
    r: &mut Reader<'_>,
    is_module: &dyn Fn(u32) -> bool,
    (decls, deps): (usize, usize),
) -> WResult<Sections> {
    const EDITION: Malformed = Malformed("invalid metadata edition");
    let edition = Edition::parse(r.str()?).ok_or(EDITION)?;
    let n = r.count(12)?;
    let mut macros: Vec<MacroDecl> = Vec::with_capacity(n as usize);
    for _ in 0..n {
        let name = r.str()?.to_owned();
        let body = r.str()?.to_owned();
        let local_inner = r.bool()?;
        let allow = r.u8()?;
        let deprecated = if r.bool()? { Some(read_note(r)?) } else { None };
        let builtin = r.str()?.to_owned();
        let f = r.count(4)?;
        let features = (0..f)
            .map(|_| r.str().map(str::to_owned))
            .collect::<WResult<Vec<String>>>()?;
        let entry = match r.bool()? {
            true => Some(EntryDecl::read(r)?),
            false => None,
        };
        let grouped = matches!(
            (body.as_bytes().first(), body.as_bytes().last()),
            (Some(b'('), Some(b')')) | (Some(b'['), Some(b']')) | (Some(b'{'), Some(b'}'))
        );
        // In the unit order the exporter chose ([`write`]); two macros of
        // different modules may share a name.
        if !grouped && (entry.is_none() || !body.is_empty()) {
            return Err(Malformed("invalid metadata macro"));
        }
        macros.push(MacroDecl {
            name,
            body,
            local_inner,
            allow,
            deprecated,
            builtin,
            features,
            entry,
        });
    }
    let m = r.count(16)?;
    let mut bindings = Vec::with_capacity(m as usize);
    for _ in 0..m {
        let module = r.u32()?;
        let name = r.str()?.to_owned();
        let krate = r.u32()?;
        let index = r.u32()?;
        // A dependency's index is checked with the graph.
        if krate as usize > deps
            || krate == 0 && index >= n
            || !(module == super::ROOT || is_module(module))
        {
            return Err(Malformed("invalid metadata macro binding"));
        }
        bindings.push(MacroBinding {
            module,
            name,
            krate,
            index,
        });
    }
    let d = r.count(5)?;
    let mut deprecated: Vec<(u32, Option<String>)> = Vec::with_capacity(d as usize);
    for _ in 0..d {
        let ordinal = r.u32()?;
        let note = read_note(r)?;
        if ordinal as usize >= decls || deprecated.last().is_some_and(|&(last, _)| last >= ordinal)
        {
            return Err(Malformed("invalid metadata deprecation"));
        }
        deprecated.push((ordinal, note));
    }
    Ok((edition, macros, bindings, deprecated))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn respelled(src: &str) -> String {
        spell(&Forest::build(src).expect("tokens"), src).expect("spelled")
    }

    #[test]
    fn spelling_keeps_adjacency_and_collapses_gaps() {
        assert_eq!(
            respelled("{   ()   =>   { /* c */   f()  } }"),
            "{ () => { f() } }"
        );
        assert_eq!(respelled("{ ()=>{1+2; x} }"), "{ ()=>{1+2; x} }");
        assert_eq!(respelled("{() => {\n   1\n   +2; }}"), "{() => { 1 +2; }}");
        assert_eq!(
            respelled("[ () => { r\"a b\" } ]"),
            "[ () => { r\"a b\" } ]"
        );
        assert!(
            spell(
                &Forest::build("{ () => { /// d\n 1 } }").expect("tokens"),
                "{ () => { /// d\n 1 } }"
            )
            .is_err()
        );
    }

    #[test]
    fn sections_round_trip() {
        let macros = vec![
            MacroDecl {
                name: "a".into(),
                body: "{ () => { 1 } }".into(),
                local_inner: false,
                allow: 0,
                deprecated: None,
                builtin: String::new(),
                features: Vec::new(),
                entry: None,
            },
            MacroDecl {
                name: "b".into(),
                body: "( ($x:expr) => { $x } )".into(),
                local_inner: true,
                allow: 2,
                deprecated: Some(Some("n".into())),
                builtin: "line".into(),
                features: vec!["f".into()],
                entry: None,
            },
        ];
        let bindings = vec![MacroBinding {
            krate: 0,
            module: super::super::ROOT,
            name: "a".into(),
            index: 0,
        }];
        let deprecated = vec![(0, None), (3, Some("x".into()))];
        let mut w = Writer::default();
        write(&mut w, Edition::E2018, &macros, &bindings, &deprecated);
        let mut r = Reader::new(&w.buf, 0);
        let read = read(&mut r, &|_| false, (4, 0)).expect("admitted");
        assert_eq!(read, (Edition::E2018, macros, bindings, deprecated));
        assert!(r.is_done());
    }
}
