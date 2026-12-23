//! The `#[coroutine]` marker's contracts (PA43): its empty input, its one
//! closure owner, the features its owner needs and its duplicates, in
//! source order. The closure's body is then a generated coroutine
//! ([`crate::names::DefKind::GeneratorBlock`]).
//!
//! The order of one attribute's checks is the reference's (notes/pa43.md):
//! the input, the owner, `coroutines`, a duplicate, then
//! `stmt_expr_attributes`, which it requires of this marker alone.

use super::{LResult, LintError, Linter, docattrs};
use crate::attr::{AttrInput, AttrKind};
use crate::syntax::Kind;

const INPUT: &str = "malformed coroutine attribute input";
const OWNER: &str = "coroutine attribute requires a closure";
const FEATURE: &str = "coroutine attribute requires coroutines";
const DUPLICATE: &str = "multiple coroutine attributes on one closure";
const EXPRESSION: &str = "source expression attributes require stmt_expr_attributes";

/// The first `#[coroutine]` contract violation of the crate graph.
pub fn check(linter: &Linter<'_>) -> LResult<()> {
    let k = linter.k;
    let state = &linter.expanded.state;
    docattrs::for_indexed_layers(
        linter,
        docattrs::LayerKind::Coroutine,
        |file, owner, attrs| {
            let source = &k.files[file as usize];
            let (forest, src) = (source.ast.attr_forest(), source.text.as_str());
            let mut owned = owner;
            while let Kind::Attributed { owned: inner, .. } = source.ast.node(owned).kind {
                owned = inner;
            }
            let closure = matches!(
                source.ast.node(owned).kind,
                Kind::Closure { .. } | Kind::ConstClosure(_)
            );
            let mut marked = false;
            for effect in attrs {
                let AttrKind::Normal(item) = effect.attr.kind else {
                    continue;
                };
                if !item.path.is_word(forest, src, "coroutine") {
                    continue;
                }
                let at = effect.attr.span.lo;
                let error = |message| Err(LintError::new(file, at, message));
                if item.input != AttrInput::Word {
                    return error(INPUT);
                }
                if !closure {
                    return error(OWNER);
                }
                let granted = |feature: &str| {
                    linter.requests(file, feature) || state.allows_internal(file, at, feature)
                };
                if !granted("coroutines") {
                    return error(FEATURE);
                }
                if std::mem::replace(&mut marked, true) {
                    return error(DUPLICATE);
                }
                if !granted("stmt_expr_attributes") {
                    return error(EXPRESSION);
                }
            }
            Ok(())
        },
    )
}
