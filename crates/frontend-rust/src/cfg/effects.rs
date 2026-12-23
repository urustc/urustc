//! The configuration effects of attributes: `cfg` facts and `cfg_attr`
//! expansion with provenance.
//!
//! Effects go to one dense array in preorder: an attribute, then the
//! attributes its selected `cfg_attr` produces. Each produced attribute
//! records the index of its nearest producing `cfg_attr` and keeps the
//! source attribute's span.

use super::predicate::{Demand, Evaluator, Ext};
use super::{CfgError, CfgErrorKind as E, Config, NESTING_LIMIT, error};
use crate::attr::{self, Attr, AttrInput, AttrItem, AttrKind, Safety};
use crate::lexer::Punct;
use crate::tree::{Delim, Forest};

/// What configuration does with an attribute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Not a configuration attribute.
    Keep,
    /// `cfg(predicate)` and its value.
    Cfg(bool),
    /// `cfg_attr(predicate, ...)` and whether it is selected.
    CfgAttr(bool),
}

impl Effect {
    pub fn name(self) -> &'static str {
        match self {
            Effect::Keep => "keep",
            Effect::Cfg(true) => "cfg=true",
            Effect::Cfg(false) => "cfg=false",
            Effect::CfgAttr(true) => "cfg_attr=true",
            Effect::CfgAttr(false) => "cfg_attr=false",
        }
    }
}

/// One attribute and its configuration effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttrEffect {
    pub attr: Attr,
    /// The effect index of the `cfg_attr` that produced the attribute, or
    /// `None` for a source attribute.
    pub parent: Option<u32>,
    pub effect: Effect,
}

/// Applies attributes of one forest against a configuration.
pub struct Configurer<'a> {
    pub(super) forest: &'a Forest,
    pub(super) src: &'a str,
    pub(super) predicates: Evaluator<'a>,
    /// The attribute items of the `cfg_attr`s being expanded, innermost
    /// last.
    pending: Vec<AttrItem>,
    /// The token-tree view (PA3) reports an empty `cfg()` or a missing
    /// path segment at the next token, as the reference's does; configuring
    /// a crate reports it at the attribute's end.
    empty_at_next: bool,
}

impl<'a> Configurer<'a> {
    pub fn new(forest: &'a Forest, src: &'a str, config: &'a Config) -> Configurer<'a> {
        Configurer {
            forest,
            src,
            predicates: Evaluator::new(forest, src, config),
            pending: Vec::new(),
            empty_at_next: false,
        }
    }

    /// The token-tree view's configurer (PA3).
    pub fn for_token_trees(self) -> Self {
        Configurer {
            empty_at_next: true,
            ..self
        }
    }

    /// A configurer whose predicates consume opaque fragments and enforce
    /// the atomic feature gate (PA8).
    pub fn with_ext(forest: &'a Forest, src: &'a str, config: &'a Config, ext: Ext<'a>) -> Self {
        Configurer {
            predicates: Evaluator::new(forest, src, config).with_ext(ext),
            ..Configurer::new(forest, src, config)
        }
    }

    /// Applies a source attribute: appends its effect and the effects of
    /// its selected expansions to `out`, in preorder. Returns whether every
    /// cfg fact it produced is true.
    pub fn apply(&mut self, attr: Attr, out: &mut Vec<AttrEffect>) -> Result<bool, CfgError> {
        self.expand(attr, None, 1, false, out)
    }

    /// The options this configurer's predicates demand, from here on
    /// (PA46).
    pub fn demanding(mut self) -> Self {
        self.predicates = self.predicates.demanding(true);
        self
    }

    /// The options demanded since the last call.
    pub fn take_demanded(&mut self) -> Vec<Demand> {
        self.predicates
            .demanded
            .replace(Vec::new())
            .unwrap_or_default()
    }

    /// Applies a source attribute of a syntax owner (PA5): like
    /// [`Configurer::apply`], except that the first false cfg fact ends
    /// the expansion, so the attributes a selected `cfg_attr` produces
    /// after it are neither evaluated nor recorded. A disabled owner
    /// demands nothing more.
    pub fn apply_until_disabled(
        &mut self,
        attr: Attr,
        out: &mut Vec<AttrEffect>,
    ) -> Result<bool, CfgError> {
        self.expand(attr, None, 1, true, out)
    }

    /// `level` counts the `cfg_attr`s that produced `attr`, plus one.
    fn expand(
        &mut self,
        attr: Attr,
        parent: Option<u32>,
        level: u32,
        stop_at_false: bool,
        out: &mut Vec<AttrEffect>,
    ) -> Result<bool, CfgError> {
        let (forest, src) = (self.forest, self.src);
        let record = |effect| AttrEffect {
            attr,
            parent,
            effect,
        };
        let AttrKind::Normal(item) = attr.kind else {
            out.push(record(Effect::Keep));
            return Ok(true);
        };
        let is_cfg = item.path.is_word(forest, src, "cfg");
        if !(is_cfg || item.path.is_word(forest, src, "cfg_attr")) {
            out.push(record(Effect::Keep));
            return Ok(true);
        }
        // rustc's cfg and cfg_attr parsers expect a safe attribute, so
        // `#[unsafe(cfg(...))]` configures nothing.
        if item.safety == Safety::Unsafe {
            return Err(error(attr.span.lo, E::UnsafeCfg));
        }
        // The reference counts the predicates, and finds a `cfg_attr`'s
        // comma, before it reads any predicate.
        if is_cfg {
            let group = parenthesized(forest, &attr, item)?;
            let operands = forest.children(group);
            match predicate_count(forest, &operands) {
                0 if self.empty_at_next => {
                    return Err(error(forest.offset(operands.end), E::ExpectedPredicate));
                }
                0 => return Err(error(attr.span.hi, E::ExpectedPredicate)),
                1 => {}
                _ => return Err(error(attr.span.lo, E::CfgArity)),
            }
            let list = self.predicates.list(operands.clone(), 1)?;
            out.push(record(Effect::Cfg(list.all)));
            return Ok(list.all);
        }
        if level > NESTING_LIMIT {
            return Err(error(attr.span.lo, E::CfgAttrNesting));
        }
        let group = parenthesized(forest, &attr, item)?;
        let operands = forest.children(group);
        if forest.find_sibling(operands.start, operands.end, Punct::Comma) == operands.end {
            return Err(error(attr.span.lo, E::CfgAttrComma));
        }
        let (selected, comma) = self.predicates.predicate(operands.start, operands.end, 1)?;
        if comma == operands.end {
            return Err(error(attr.span.lo, E::CfgAttrComma));
        }
        // Validate every listed attribute before expanding any.
        let first = self.pending.len();
        let mut at = comma + 1;
        while at < operands.end {
            let item_end = forest.find_sibling(at, operands.end, Punct::Comma);
            let listed = attr::parse_item(forest, src, at..item_end, attr.span.lo);
            let next = self.empty_at_next || item_end < operands.end;
            let listed = listed.map_err(|error| match next {
                true => error,
                false => error.ends_at(attr.span.hi),
            })?;
            self.pending.push(listed);
            at = (item_end + 1).min(operands.end);
        }
        let last = self.pending.len();
        let id = out.len() as u32;
        out.push(record(Effect::CfgAttr(selected)));
        let mut enabled = true;
        if selected {
            for index in first..last {
                let item = self.pending[index];
                if item.path.is_word(forest, src, "crate_name")
                    || item.path.is_word(forest, src, "crate_type")
                {
                    return Err(error(attr.span.lo, E::CrateAttribute));
                }
                let produced = Attr {
                    kind: AttrKind::Normal(item),
                    ..attr
                };
                enabled &= self.expand(produced, Some(id), level + 1, stop_at_false, out)?;
                if !enabled && stop_at_false {
                    break;
                }
            }
        }
        self.pending.truncate(first);
        Ok(enabled)
    }
}

/// The number of comma-separated predicates in `operands`, where a final
/// comma ends the last one.
fn predicate_count(forest: &Forest, operands: &std::ops::Range<u32>) -> u32 {
    if operands.is_empty() {
        return 0;
    }
    let mut count = 1;
    let mut at = operands.start;
    loop {
        let comma = forest.find_sibling(at, operands.end, Punct::Comma);
        if comma + 1 >= operands.end {
            return count;
        }
        count += 1;
        at = comma + 1;
    }
}

/// The parenthesized group input of a `cfg` or `cfg_attr` attribute.
fn parenthesized(forest: &Forest, attr: &Attr, item: AttrItem) -> Result<u32, CfgError> {
    match item.input {
        AttrInput::Group(group) if forest.node(group).group() == Some(Delim::Paren) => Ok(group),
        _ => Err(error(attr.span.lo, E::RequiresParens)),
    }
}
