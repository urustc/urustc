//! `repr` attribute hints (PA12).
//!
//! [`parse`] reads one `#[repr(...)]` attribute as `rustc_attr_parsing`'s
//! `ReprParser` does: a parenthesized list of hints, each checked against
//! its owner before its arguments. [`conflict`] is `check_attr`'s
//! `check_repr` over every hint of one owner. The attribute contracts
//! ([`crate::lints::attrs`]) report both before type checking; a
//! declaration ([`super::adt`]) folds the same hints into its
//! [`super::adt::Repr`]. A hint word or an alignment may be a macro
//! fragment that holds the one token.

use crate::attr::{AttrInput, AttrItem, Safety};
use crate::lexer::{Punct, Token, TokenKind};
use crate::literal::{self, IntTy, Literal};
use crate::tree::{Delim, Forest, Node, NodeKind};

pub const UNSAFE: &str = "repr attribute cannot use an unsafe wrapper";
pub const HINT: &str = "invalid representation hint";
pub const ALIGN_LIMIT: &str = "alignment must be a power of two no greater than 2^29";
pub const CONFLICT: &str = "conflicting representation hints";
pub const INT_STRUCT: &str = "integer representation requires an enum";
pub const PACKED_ENUM: &str = "packed representation requires a struct";
pub const OWNER: &str = "representation hints require a struct or enum";
/// `repr(simd)` (PA32, stdarch's vector types): the reference's checks.
pub const SIMD_FEATURE: &str = "SIMD representation requires repr_simd";
pub const SIMD_STRUCT: &str = "SIMD representation requires a struct";
pub const SIMD_FIELDS: &str = "SIMD representation requires exactly one array field";
pub const SIMD_ARRAY: &str = "SIMD representation requires an array field";
pub const SIMD_LANES: &str = "SIMD lane count must be between 1 and 32768";
pub const SIMD_LANE: &str =
    "SIMD declaration lane must be an integer, float, raw pointer or parameter";
/// The most lanes a vector may have (rustc's `MAX_SIMD_LANES`).
pub const MAX_LANES: u64 = 1 << 15;

/// One representation hint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hint {
    C,
    Rust,
    Transparent,
    /// `packed` or `packed(N)`.
    Packed(u32),
    Align(u32),
    Int(IntTy),
    /// `simd` (PA32): a vector of its one array field's lanes. It takes
    /// any owner here; its feature and owner are checked by the caller.
    Simd,
}

/// The item a `repr` attribute is applied to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    Struct,
    Enum,
    /// Any other item, statement or expression.
    Other,
}

/// Where a `repr` error is reported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    /// The attribute: its form or an alignment value.
    Attribute,
    /// The owner's syntax: a hint the owner does not allow, as the
    /// course reports `repr(u8)` on a struct.
    Owner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HintError {
    pub site: Site,
    pub message: &'static str,
}

fn at_attribute(message: &'static str) -> HintError {
    HintError {
        site: Site::Attribute,
        message,
    }
}

/// The one token a substituted fragment holds at an opaque node, if it
/// holds one ([`crate::expand::State::captured_token`]).
pub type Captured<'a> = &'a dyn Fn(&Node) -> Option<Node>;

/// The hints of one `repr` attribute, appended to `out`. An empty list
/// adds none (rustc warns that it has no effect; see [`is_empty`]).
pub fn parse(
    (forest, src, captured): (&Forest, &str, Captured<'_>),
    item: &AttrItem,
    owner: Owner,
    out: &mut Vec<Hint>,
) -> Result<(), HintError> {
    if item.safety == Safety::Unsafe {
        return Err(at_attribute(UNSAFE));
    }
    let AttrInput::Group(group) = item.input else {
        return Err(at_attribute(HINT));
    };
    if forest.node(group).group() != Some(Delim::Paren) {
        return Err(at_attribute(HINT));
    }
    let children = forest.children(group);
    if children.is_empty() && owner == Owner::Other {
        return Err(owner_error(OWNER));
    }
    let mut start = children.start;
    while start < children.end {
        let end = forest.find_sibling(start, children.end, Punct::Comma);
        out.push(hint((forest, src, captured), start, end, owner)?);
        start = end + 1;
    }
    Ok(())
}

/// Whether a `repr` attribute is the empty list `repr()`.
pub fn is_empty(forest: &Forest, item: &AttrItem) -> bool {
    matches!(item.input, AttrInput::Group(group)
        if forest.node(group).group() == Some(Delim::Paren) && forest.children(group).is_empty())
}

fn owner_error(message: &'static str) -> HintError {
    HintError {
        site: Site::Owner,
        message,
    }
}

/// One comma-separated element `start..end`: a hint word, optionally
/// with a parenthesized argument list or a `= value`.
fn hint(
    (forest, src, captured): (&Forest, &str, Captured<'_>),
    start: u32,
    end: u32,
    owner: Owner,
) -> Result<Hint, HintError> {
    if start == end {
        return Err(at_attribute(HINT));
    }
    let first = written(forest.node(start), captured);
    let Some((name, _)) = first.as_ref().and_then(|n| crate::tree::ident_name(src, n)) else {
        // A literal is not a meta item.
        return Err(at_attribute(HINT));
    };
    let next = start + 1;
    // The hint's arguments: none, a list group, or a `= value`.
    let args = if next == end {
        Args::None
    } else if forest.node(next).is_punct(Punct::Eq) {
        Args::Value
    } else if forest.node(next).group() == Some(Delim::Paren) && forest.node(next).after == end {
        Args::List(next)
    } else {
        return Err(at_attribute(HINT));
    };
    let structural = || match owner {
        Owner::Struct | Owner::Enum => Ok(()),
        Owner::Other => Err(owner_error(OWNER)),
    };
    let word = |hint| match args {
        Args::None => Ok(hint),
        _ => Err(at_attribute(HINT)),
    };
    let alignment = |group| alignment((forest, src, captured), group);
    match name {
        "C" => structural().and_then(|()| word(Hint::C)),
        "Rust" => structural().and_then(|()| word(Hint::Rust)),
        "transparent" => structural().and_then(|()| word(Hint::Transparent)),
        "simd" => word(Hint::Simd),
        "align" => {
            structural()?;
            match args {
                Args::List(group) => alignment(group).map(Hint::Align),
                _ => Err(at_attribute(ALIGN_LIMIT)),
            }
        }
        "packed" => {
            if owner != Owner::Struct {
                return Err(owner_error(PACKED_ENUM));
            }
            match args {
                Args::None => Ok(Hint::Packed(1)),
                Args::List(group) => alignment(group).map(Hint::Packed),
                Args::Value => Err(at_attribute(HINT)),
            }
        }
        _ => match int_named(name) {
            Some(int) => {
                if owner != Owner::Enum {
                    return Err(owner_error(INT_STRUCT));
                }
                word(Hint::Int(int))
            }
            None => Err(at_attribute(HINT)),
        },
    }
}

#[derive(Clone, Copy)]
enum Args {
    None,
    List(u32),
    Value,
}

/// The token written at `node`: its own, or the one of a fragment.
fn written(node: &Node, captured: Captured<'_>) -> Option<Node> {
    match node.kind {
        NodeKind::Token(TokenKind::Opaque) => captured(node),
        _ => Some(*node),
    }
}

/// An `align(N)` or `packed(N)` argument: one unsuffixed integer literal
/// (any base) that is a power of two no greater than 2^29.
fn alignment(
    (forest, src, captured): (&Forest, &str, Captured<'_>),
    group: u32,
) -> Result<u32, HintError> {
    let children = forest.children(group);
    let mut trailing = children.end;
    if trailing > children.start + 1 && forest.node(trailing - 1).is_punct(Punct::Comma) {
        trailing -= 1;
    }
    let one = trailing == children.start + 1;
    let node = one.then(|| forest.node(children.start));
    let written = node.and_then(|node| written(node, captured));
    if let Some(node) = written
        && let NodeKind::Token(kind) = node.kind
    {
        let span = node.span;
        let mut scratch = Vec::new();
        let decoded = literal::decode(src, Token { span, kind }, &mut scratch);
        if let Ok(Some(Literal::Int(int))) = decoded
            && int.ty.is_none()
            && int.magnitude.is_power_of_two()
            && int.magnitude <= 1 << 29
        {
            return Ok(int.magnitude as u32);
        }
    }
    Err(at_attribute(ALIGN_LIMIT))
}

/// What `check_repr` finds in every hint of one owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conflict {
    /// `transparent` with another hint, `Rust` with `C`, an integer or
    /// `simd`, or `simd` with `C`.
    Error,
    /// The deny-by-default `conflicting_repr_hints` lint: two integer
    /// hints, or `C` with an integer on an enum of unit variants.
    Lint,
}

/// rustc's `check_repr` over an owner's hints in attribute order;
/// `c_like` is an enum whose variants are all units.
pub fn conflict(hints: &[Hint], c_like: bool) -> Option<Conflict> {
    let count = |want: fn(&Hint) -> bool| hints.iter().filter(|h| want(h)).count();
    let ints = count(|h| matches!(h, Hint::Int(_)));
    let c = count(|h| *h == Hint::C) > 0;
    let rust = count(|h| *h == Hint::Rust) > 0;
    let transparent = count(|h| *h == Hint::Transparent) > 0;
    let simd = count(|h| *h == Hint::Simd) > 0;
    if (transparent && hints.len() > 1) || (rust && (ints > 0 || c || simd)) || (simd && c) {
        return Some(Conflict::Error);
    }
    (ints > 1 || (ints == 1 && c && c_like)).then_some(Conflict::Lint)
}

/// The integer type a representation hint names.
pub fn int_named(name: &str) -> Option<IntTy> {
    Some(match name {
        "i8" => IntTy::I8,
        "i16" => IntTy::I16,
        "i32" => IntTy::I32,
        "i64" => IntTy::I64,
        "i128" => IntTy::I128,
        "isize" => IntTy::Isize,
        "u8" => IntTy::U8,
        "u16" => IntTy::U16,
        "u32" => IntTy::U32,
        "u64" => IntTy::U64,
        "u128" => IntTy::U128,
        "usize" => IntTy::Usize,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conflicts_follow_check_repr() {
        use Hint::*;
        assert_eq!(conflict(&[C, Rust], false), Some(Conflict::Error));
        assert_eq!(
            conflict(&[Rust, Int(IntTy::U8)], false),
            Some(Conflict::Error)
        );
        assert_eq!(conflict(&[Rust, Packed(1), Align(4)], false), None);
        assert_eq!(
            conflict(&[Transparent, Transparent], false),
            Some(Conflict::Error)
        );
        assert_eq!(conflict(&[Transparent], false), None);
        assert_eq!(
            conflict(&[Int(IntTy::U8), Int(IntTy::U8)], false),
            Some(Conflict::Lint)
        );
        assert_eq!(conflict(&[C, Int(IntTy::U8)], true), Some(Conflict::Lint));
        assert_eq!(conflict(&[C, Int(IntTy::U8)], false), None);
        assert_eq!(conflict(&[C, C, Align(8), Align(8)], true), None);
        assert_eq!(conflict(&[Simd, C], false), Some(Conflict::Error));
        assert_eq!(conflict(&[Simd, Transparent], false), Some(Conflict::Error));
        assert_eq!(conflict(&[Simd, Packed(1)], false), None);
    }
}
