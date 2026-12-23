//! A `macro_rules!` definition's `#[diagnostic::on_unmatched_args]`
//! directive (PA41): the custom error of an invocation no rule matches.

use super::{MacroKind, Session};
use crate::names::{NONE, walk};
use crate::syntax::{Kind, NodeId};

impl Session<'_> {
    /// The custom message of an invocation of `macro_rules!` macro `mac`
    /// that no rule matches: its definition's
    /// `#[diagnostic::on_unmatched_args]` directive with `{This}` its
    /// name, when the definition's crate requests
    /// `diagnostic_on_unmatched_args` (PA41
    /// `diagnostic-directives/macro-custom-mismatch`; without the feature
    /// the reference ignores it, probe `/tmp/pa41/rc/d1.rs`).
    pub(super) fn unmatched_message(&mut self, mac: u32) -> Option<String> {
        let (k, state) = self.parts();
        let rec = state.macros[mac as usize];
        let MacroKind::Rules { file, node, .. } = rec.kind else {
            return None;
        };
        let source = k.files.get(file as usize).filter(|_| node != NONE)?;
        let root_file = k.modules[k.root_of_crate(k.crate_of_file(file)) as usize].file;
        let root = &k.files[root_file as usize];
        let crate_attrs = state
            .effective_attrs(&root.ast, &root.text, root_file, root.ast.root())
            .ok()?;
        let requested = "diagnostic_on_unmatched_args";
        if !walk::lists_word(&root.ast, &root.text, &crate_attrs, "feature", requested) {
            return None;
        }
        let wrapper = source.ast.nodes().iter().position(
            |n| matches!(n.kind, Kind::Attributed { owned, .. } if owned.index() == node),
        )?;
        let wrapper = NodeId::from_index(wrapper as u32);
        let attrs = state
            .effective_attrs(&source.ast, &source.text, file, wrapper)
            .ok()?;
        let forest = source.ast.attr_forest();
        let directive = crate::lints::unimplemented::directive_of(
            forest,
            &source.text,
            &attrs,
            "on_unmatched_args",
        )?;
        let name = k.name(rec.name).to_owned();
        let rendered = directive.eval(&|arg| (arg == "This").then(|| name.clone()));
        crate::lints::unimplemented::custom_text(rendered, crate::macros::msg::NO_RULE)
    }
}
