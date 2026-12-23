//! `asm!`, `global_asm!` and `naked_asm!` (PA32, PA42): each expands to
//! the parser's `builtin # asm(..)`, `builtin # global_asm(..)` or
//! `builtin # naked_asm(..)`, spelled at the invocation (where the
//! reference locates the block's errors), after its arguments'
//! `#[cfg]` and `#[cfg_attr]` attributes apply (rustc's
//! `parse_asm_args`): a disabled argument is left out with its comma, and
//! any other attribute is an error at its `#`, as is an invocation left
//! without arguments. A module's `global_asm!` is an anonymous constant
//! item, `const _: () = builtin # global_asm(..);`, whose initializer is
//! the block (rustc's `ItemKind::GlobalAsm`, a body owner of its own:
//! the typer and lowering recognize it); one elsewhere is an error.

use super::declared::{Part, word};
use super::{ExpandError, InvPos, Pending, Session};
use crate::cfg::{Configurer, Effect};
use crate::diag::SourceError;
use crate::lexer::{Punct, TokenKind};
use crate::syntax::Kind;
use crate::syntax::generated::ItemContext;
use crate::tree::{Forest, NodeKind};

const ATTRIBUTE: &str = "assembly arguments only support cfg and cfg_attr attributes";
const TEMPLATE: &str = "assembly requires a template";
/// A `global_asm!` outside a module's items: before typing, at the
/// invocation and outside its expansion (the reference's order, probes
/// `student.tests/pa42/module/`).
const GLOBAL_CONTEXT: &str = "global assembly requires a module item context";

/// Which assembly macro an invocation expands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AsmMacro {
    Inline,
    Global,
    Naked,
}

impl AsmMacro {
    fn name(self) -> &'static str {
        match self {
            AsmMacro::Inline => "asm",
            AsmMacro::Global => "global_asm",
            AsmMacro::Naked => "naked_asm",
        }
    }
}

const fn punct(punct: Punct, text: &str) -> Part<'_> {
    Part::Text(TokenKind::Punct(punct), text)
}

impl Session<'_> {
    /// Expands invocation `p` of `mac`, the assembly macro `kind`.
    pub(super) fn expand_asm(
        &mut self,
        p: Pending,
        mac: u32,
        kind: AsmMacro,
    ) -> Result<(), ExpandError> {
        let at = self.c.krate.files[p.ctx.file as usize]
            .ast
            .node(p.node)
            .span;
        let item = matches!(p.pos, InvPos::Items(ItemContext::Module));
        if kind == AsmMacro::Global && !item {
            return Err(ExpandError {
                file: p.ctx.file,
                offset: at.lo,
                message: GLOBAL_CONTEXT.into(),
                notes: Vec::new(),
            });
        }
        let arguments = match self.asm_arguments(&p) {
            Ok(arguments) => arguments,
            Err(error) => {
                return Err(self.uncommitted_error(&p, mac, error.offset, error.message.into()));
            }
        };
        let item = kind == AsmMacro::Global;
        let mut parts = Vec::with_capacity(16);
        if item {
            parts.extend([
                word("const"),
                word("_"),
                punct(Punct::Colon, ":"),
                punct(Punct::OpenParen, "("),
                punct(Punct::CloseParen, ")"),
                punct(Punct::Eq, "="),
            ]);
        }
        parts.extend([
            Part::Spelled(TokenKind::Ident, at, "builtin"),
            Part::Spelled(TokenKind::Punct(Punct::Pound), at, "#"),
            Part::Spelled(TokenKind::Ident, at, kind.name()),
            punct(Punct::OpenParen, "("),
        ]);
        match arguments {
            None => parts.push(Part::Input(0, usize::MAX)),
            Some(kept) => {
                for (i, &(first, end)) in kept.iter().enumerate() {
                    if i > 0 {
                        parts.push(punct(Punct::Comma, ","));
                    }
                    parts.push(Part::Input(first, end));
                }
            }
        }
        parts.push(punct(Punct::CloseParen, ")"));
        if item {
            parts.push(punct(Punct::Semi, ";"));
        }
        self.expand_synthesized(p, mac, &parts)
    }

    /// The flattened input ranges of invocation `p`'s arguments its
    /// attributes keep, or `None` when no argument has an attribute (the
    /// whole input).
    fn asm_arguments(&mut self, p: &Pending) -> Result<Option<Vec<(usize, usize)>>, SourceError> {
        let file = p.ctx.file;
        let (k, state) = self.parts();
        let source = &k.files[file as usize];
        let node = *source.ast.node(p.node);
        let Kind::Macro { capture, .. } = node.kind else {
            unreachable!("an invocation is a macro node");
        };
        let forest = &source.ast.capture(capture).forest;
        let children = forest.children(0);
        if children.is_empty() {
            return Err(SourceError::new(0, TEMPLATE));
        }
        let mut id = children.start;
        let mut attributes = false;
        while id < children.end {
            attributes |= forest.node(id).is_punct(Punct::Pound);
            id = forest.node(id).after;
        }
        if !attributes {
            return Ok(None);
        }
        let allowance = |offset, feature: &str| state.allows_cfg(file, offset, feature);
        let mut ext = state.cfg_ext(file, node.span.lo, &allowance);
        if let Some(captured) = &mut ext.captured {
            captured.unit = Some(&source.ast);
        }
        let mut configurer = Configurer::with_ext(forest, &source.text, &state.config, ext);
        let starts = token_starts(forest);
        let (mut kept, mut effects) = (Vec::new(), Vec::new());
        let mut at = children.start;
        while at < children.end {
            let comma = forest.find_sibling(at, children.end, Punct::Comma);
            let (mut start, mut enabled) = (at, true);
            while start < comma && forest.node(start).is_punct(Punct::Pound) {
                let Some((attr, next)) =
                    crate::attr::parse_attribute(forest, &source.text, start, comma)?
                else {
                    break;
                };
                effects.clear();
                enabled &= configurer.apply(attr, &mut effects)?;
                if let Some(other) = effects.iter().find(|e| e.effect == Effect::Keep) {
                    return Err(SourceError::new(other.attr.span.lo, ATTRIBUTE));
                }
                start = next;
            }
            if enabled {
                kept.push((starts[start as usize], starts[comma as usize]));
            }
            at = comma + 1;
        }
        if kept.is_empty() {
            return Err(SourceError::new(forest.offset(children.start), TEMPLATE));
        }
        Ok(Some(kept))
    }
}

/// Each node's first token in the flattened input
/// ([`super::builtins::flatten`]: a group is its opening token, its
/// children and its closing token), and the input's end.
fn token_starts(forest: &Forest) -> Vec<usize> {
    let children = forest.children(0);
    let mut starts = vec![0; children.end as usize + 1];
    let mut open: Vec<u32> = Vec::new();
    let mut n = 0;
    for id in children.clone() {
        while open.last().is_some_and(|&after| after <= id) {
            open.pop();
            n += 1;
        }
        starts[id as usize] = n;
        n += 1;
        if let NodeKind::Group(_) = forest.node(id).kind {
            open.push(forest.node(id).after);
        }
    }
    starts[children.end as usize] = n + open.len();
    starts
}
