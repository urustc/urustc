//! The `cfg` argument of `#[link(..)]` (PA34, rustc's `link_cfg`): the
//! native library links only when its predicate holds in its crate's
//! configuration.
//!
//! The syntax owner checks the argument once it knows that the
//! attribute's owner is enabled ([`Configurer::check_link`]), as the
//! reference does while it configures the crate. The linkage owner
//! evaluates it and gates it on the crate's `link_cfg` feature.

use std::ops::Range;

use super::effects::Configurer;
use super::{CfgError, CfgErrorKind as E, error};
use crate::attr::{Attr, AttrInput, AttrKind};
use crate::lexer::Punct;
use crate::tree::{Delim, Forest, ident_name};

/// Whether `attr` is a `#[link(..)]` attribute. Every kept attribute is
/// asked twice (configuration and the `link_cfg` gate), so the path's
/// last bytes are compared before its spelling is read.
pub fn is_link(forest: &Forest, src: &str, attr: &Attr) -> bool {
    let AttrKind::Normal(item) = attr.kind else {
        return false;
    };
    let end = forest.node(item.path.lo).span.hi as usize;
    item.path.hi == item.path.lo + 1
        && src.as_bytes().get(end.wrapping_sub(4)..end) == Some(b"link")
        && item.path.is_word(forest, src, "link")
}

/// The predicate operands of the `cfg(..)` argument of `#[link(..)]`
/// attribute `attr`, `None` without one. A second `cfg` argument, or one
/// without exactly one parenthesized list, is an error.
pub fn operands(forest: &Forest, src: &str, attr: &Attr) -> Result<Option<Range<u32>>, CfgError> {
    let AttrKind::Normal(item) = attr.kind else {
        return Ok(None);
    };
    let AttrInput::Group(group) = item.input else {
        return Ok(None);
    };
    if forest.node(group).group() != Some(Delim::Paren) {
        return Ok(None);
    }
    let args = forest.children(group);
    let mut found = None;
    let mut at = args.start;
    while at < args.end {
        let end = forest.find_sibling(at, args.end, Punct::Comma);
        if ident_name(src, forest.node(at)).is_some_and(|(name, _)| name == "cfg") {
            if found.is_some() {
                return Err(error(attr.span.lo, E::LinkCfgDuplicate));
            }
            found = Some(argument(forest, at, end)?);
        }
        at = end + 1;
    }
    Ok(found)
}

/// The operands of the `cfg` argument `key..end`: `cfg(..)` alone. A
/// path, a value or tokens after the list want one predicate list; a
/// bracketed or braced group, a bare token or a lone `=` is malformed.
fn argument(forest: &Forest, key: u32, end: u32) -> Result<Range<u32>, CfgError> {
    let list = error(forest.offset(key), E::LinkCfgList);
    let next = forest.node(key).after;
    if next >= end {
        return Err(list);
    }
    let node = forest.node(next);
    match node.group() {
        Some(Delim::Paren) if node.after == end => Ok(forest.children(next)),
        Some(Delim::Paren) => Err(list),
        Some(_) => Err(error(node.span.lo, E::LinkArguments)),
        None if node.is_punct(Punct::PathSep) => Err(list),
        None if node.is_punct(Punct::Eq) && node.after < end => Err(list),
        None => Err(error(node.span.lo, E::LinkArguments)),
    }
}

impl Configurer<'_> {
    /// Checks the `cfg` argument of a `#[link(..)]` attribute of an
    /// enabled owner: exactly one predicate, which is not evaluated here.
    /// Returns whether there is one (the attribute needs `link_cfg`).
    pub fn check_link(&mut self, attr: Attr) -> Result<bool, CfgError> {
        let Some(operands) = operands(self.forest, self.src, &attr)? else {
            return Ok(false);
        };
        if operands.is_empty() {
            return Err(error(attr.span.hi, E::ExpectedPredicate));
        }
        let (_, after) = self.predicates.predicate(operands.start, operands.end, 1)?;
        if after != operands.end {
            let at = self.forest.offset(operands.start);
            return Err(error(at, E::ExpectedArguments));
        }
        Ok(true)
    }
}
