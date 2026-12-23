//! `#[rustc_reservation_impl = "message"]` (PA32 core's `impl<T>
//! From<!> for T`): a trait impl coherence lets overlap any other and
//! selection never picks, whose members are still checked
//! ([`crate::types`]).
//!
//! The reference validates the attribute before the feature requests,
//! without a position: one on a trait impl, its input a string literal
//! (probes `loop177/typing2` `rv_*`).

use crate::attr::{AttrInput, AttrKind};
use crate::lints::{LResult, LintError, Linter};
use crate::syntax::{ItemKind, Kind};

const WORD: &str = "rustc_reservation_impl";
const OWNER: &str = "rustc_reservation_impl requires one actual trait impl owner";
const MESSAGE: &str = "rustc_reservation_impl requires a string message";
const LITERAL: &str = "rustc_reservation_impl requires a string literal";

/// Checks every attributed node of the files that spell the attribute,
/// in file and node order.
pub fn check(linter: &Linter<'_>) -> LResult<()> {
    let k = linter.k;
    let files: Vec<u32> = (0..k.files.len() as u32)
        .filter(|&f| k.files[f as usize].text.contains(WORD))
        .collect();
    if files.is_empty() {
        return Ok(());
    }
    let mut owners = linter.attributed_in(&files);
    owners.sort_unstable();
    for (file, node) in owners {
        let attrs = linter.wrapper_attrs(file, node)?;
        let source = &k.files[file as usize];
        let forest = source.ast.attr_forest();
        let src = source.text.as_str();
        let mut inputs = attrs.iter().filter_map(|e| match e.attr.kind {
            AttrKind::Normal(item) if item.path.is_word(forest, src, WORD) => Some(item.input),
            _ => None,
        });
        let Some(input) = inputs.next() else {
            continue;
        };
        let trait_impl = matches!(source.ast.node(crate::syntax::NodeId::from_index(node)).kind,
            Kind::Item(id) if matches!(source.ast.item(id).kind, ItemKind::Impl { trait_path: Some(_), .. }));
        let message = match input {
            _ if !trait_impl || inputs.next().is_some() => OWNER,
            AttrInput::Value { first, after }
                if crate::lints::attrs::string_value(forest, src, first, after).is_some() =>
            {
                continue;
            }
            AttrInput::Value { .. } => LITERAL,
            AttrInput::Word | AttrInput::Group(_) => MESSAGE,
        };
        return Err(LintError::new(0, 0, message));
    }
    Ok(())
}
