//! The symbol map: which source function each `rg.N` is.
//!
//! A profile of generated code names procedures by their LowIR symbols,
//! `rg.N` and `rg.N.iK` for definition `N`. The map has one line per
//! function definition of the unit's crates: the number, the function's
//! name, its file's number and the offset of its item in that file, and the
//! start of the item's first line. No other output depends on it.

use std::fmt::Write;

use crate::names::{Crate, DefKind, NONE};
use crate::syntax::{Kind, NodeId};

/// The map of `k`.
pub fn render(k: &Crate) -> String {
    let mut out = String::new();
    for (def, d) in k.defs.iter().enumerate() {
        if d.kind != DefKind::Function || d.file == NONE {
            continue;
        }
        let source = &k.files[d.file as usize];
        let node = source.ast.node(NodeId::from_index(d.node));
        let at = match node.kind {
            Kind::Item(_) => node.span.lo as usize,
            _ => continue,
        };
        let rest = &source.text[at..];
        let line = rest.lines().next().unwrap_or("");
        let shown: String = line.chars().take(96).collect();
        let name = k.names.get(d.name);
        let _ = writeln!(out, "{def}\t{name}\t{}\t{at}\t{shown}", d.file);
    }
    out
}
