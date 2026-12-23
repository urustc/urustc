//! Text adapter for `--emit-token-trees`: the token forest, then the root
//! attributes and their demanded expansions.
//!
//! ```text
//! group ID DEPTH paren|bracket|brace START END AFTER
//! token ID DEPTH KIND START END "SPELLING"
//! doc ID DEPTH outer|inner START END "BODY"
//! attribute ID PARENT STYLE START END SAFETY EFFECT PATH word
//! attribute ID PARENT STYLE START END SAFETY EFFECT PATH group TREE_ID
//! attribute ID PARENT STYLE START END SAFETY EFFECT PATH value FIRST_ID AFTER_ID
//! attribute ID PARENT STYLE START END SAFETY keep doc value "BODY"
//! eof NORMALIZED_BYTE_LENGTH
//! ```
//!
//! Analysis finishes before any record is written, so a source error
//! leaves the output empty.

use std::io::{self, Write};

use crate::attr::{self, AttrInput, AttrKind};
use crate::configuration::{AttrEffect, Config, Configurer};
use crate::diagnostics::SourceError;
use crate::records::{EmitError, Records};
use crate::tokens;
use crate::tree::{Forest, NodeKind, doc_comment};

/// Writes the forest and root attribute records of `src` (normalized
/// source text) to `out`, which needs no buffering of its own.
pub fn emit_token_trees(src: &str, config: &Config, out: &mut impl Write) -> Result<(), EmitError> {
    let (forest, effects) = analyze(src, config).map_err(|error| EmitError::Source {
        offset: error.offset,
        message: error.message,
        written: Ok(()),
    })?;
    let mut records = Records::new(out);
    write_forest(&mut records, src, &forest)?;
    for (id, effect) in effects.iter().enumerate() {
        write_attribute(&mut records, src, &forest, id as u32, effect)?;
    }
    records.finish(src.len() as u32)?;
    Ok(())
}

/// Builds the forest and applies the attributes among its root siblings in
/// order. Groups stay opaque: attribute-looking tokens inside them are not
/// interpreted.
fn analyze(src: &str, config: &Config) -> Result<(Forest, Vec<AttrEffect>), SourceError> {
    let forest = Forest::build(src)?;
    let mut effects = Vec::new();
    let mut configurer = Configurer::new(&forest, src, config).for_token_trees();
    let roots = forest.roots();
    let mut at = roots.start;
    while at < roots.end {
        match attr::parse_attribute(&forest, src, at, roots.end)? {
            Some((attr, next)) => {
                configurer.apply(attr, &mut effects)?;
                at = next;
            }
            None => at = forest.node(at).after,
        }
    }
    Ok((forest, effects))
}

fn write_forest<W: Write>(
    records: &mut Records<'_, W>,
    src: &str,
    forest: &Forest,
) -> io::Result<()> {
    // The `after` index of each open group; its length is the depth.
    let mut open: Vec<u32> = Vec::new();
    for (id, node) in forest.nodes().iter().enumerate() {
        let id = id as u32;
        while open.last() == Some(&id) {
            open.pop();
        }
        let depth = open.len() as u32;
        match node.kind {
            NodeKind::Group(delim) => {
                records.push(b"group");
                records.field_u32(id);
                records.field_u32(depth);
                records.push(b" ");
                records.push(delim.name().as_bytes());
                records.field_u32(node.span.lo);
                records.field_u32(node.span.hi);
                records.field_u32(node.after);
                open.push(node.after);
            }
            NodeKind::Token(kind) => {
                let (record, label, text) = match doc_comment(kind, node.span) {
                    Some((style, body)) => ("doc", style.name(), body),
                    None => ("token", tokens::label(kind), node.span),
                };
                records.push(record.as_bytes());
                records.field_u32(id);
                records.field_u32(depth);
                records.push(b" ");
                records.push(label.as_bytes());
                records.field_u32(node.span.lo);
                records.field_u32(node.span.hi);
                records.field_quoted(&src.as_bytes()[text.range()])?;
            }
        }
        records.end()?;
    }
    Ok(())
}

fn write_attribute<W: Write>(
    records: &mut Records<'_, W>,
    src: &str,
    forest: &Forest,
    id: u32,
    effect: &AttrEffect,
) -> io::Result<()> {
    let attr = &effect.attr;
    records.push(b"attribute");
    records.field_u32(id);
    match effect.parent {
        Some(parent) => records.field_u32(parent),
        None => records.push(b" root"),
    }
    records.push(b" ");
    records.push(attr.style.name().as_bytes());
    records.field_u32(attr.span.lo);
    records.field_u32(attr.span.hi);
    match attr.kind {
        AttrKind::Doc(body) => {
            records.push(b" safe keep doc value");
            records.field_quoted(&src.as_bytes()[body.range()])?;
        }
        AttrKind::Normal(item) => {
            records.push(b" ");
            records.push(item.safety.name().as_bytes());
            records.push(b" ");
            records.push(effect.effect.name().as_bytes());
            records.push(b" ");
            if item.path.is_absolute(forest) {
                records.push(b"::");
            }
            for (index, segment) in item.path.segments(forest, src).enumerate() {
                if index > 0 {
                    records.push(b"::");
                }
                records.push(segment.as_bytes());
            }
            match item.input {
                AttrInput::Word => records.push(b" word"),
                AttrInput::Group(group) => {
                    records.push(b" group");
                    records.field_u32(group);
                }
                AttrInput::Value { first, after } => {
                    records.push(b" value");
                    records.field_u32(first);
                    records.field_u32(after);
                }
            }
        }
    }
    records.end()
}
