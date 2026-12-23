//! `unreachable_patterns` (PA13): a warning for each wholly unreachable
//! match arm, as coverage decided it (`useful=false`), at the arm's
//! pattern. Its level is the arm's: the body owner's levels with the
//! lint attributes of every attributed node from the body down to the arm
//! applied, outermost first. Individual redundant alternatives of a
//! useful arm are not reported.

use super::{LResult, Levels, Lint, LintError, Linter};
use crate::names::{FxMap, walk};
use crate::syntax::{Kind, NodeId};
use crate::types::Typed;
use crate::types::select::MatchRec;

const UNREACHABLE: &str = "unreachable pattern";

/// Reports the unreachable arms of every match, in match order.
pub fn check_unreachable(linter: &mut Linter<'_>, typed: &Typed) -> LResult<()> {
    let p = &typed.patterns;
    // The parents within the body of the latest unreachable arm, walked
    // once for all of that body's arms.
    let mut body: Option<((u32, u32), FxMap<u32, u32>)> = None;
    for m in &p.matches {
        if p.arms[m.first as usize..m.end as usize]
            .iter()
            .all(|arm| arm.useful)
        {
            continue;
        }
        if body.as_ref().is_none_or(|b| b.0 != (m.file, m.root)) {
            let ast = &linter.k.files[m.file as usize].ast;
            body = Some(((m.file, m.root), parents(ast, NodeId::from_index(m.root))));
        }
        report_arms(linter, typed, m, &body.as_ref().expect("the arm's body").1)?;
    }
    Ok(())
}

/// Reports the unreachable arms of match `m`, whose body's nodes have
/// parents `parent`.
pub(super) fn report_arms(
    linter: &mut Linter<'_>,
    typed: &Typed,
    m: &MatchRec,
    parent: &FxMap<u32, u32>,
) -> LResult<()> {
    let root = NodeId::from_index(m.root);
    for arm in &typed.patterns.arms[m.first as usize..m.end as usize] {
        if arm.useful {
            continue;
        }
        let arm_node = NodeId::from_index(arm.node);
        let levels = node_levels(linter, m.def, m.file, (root, parent), arm_node)?;
        let ast = &linter.k.files[m.file as usize].ast;
        let Kind::Arm { pat, .. } = ast.node(arm_node).kind else {
            continue;
        };
        let at = ast.node(pat).span.lo;
        linter.report(
            &levels,
            Lint::UnreachablePatterns,
            LintError::new(m.file, at, UNREACHABLE),
        )?;
    }
    Ok(())
}

/// The parent of every node below `root`.
pub(super) fn parents(ast: &crate::syntax::Ast, root: NodeId) -> FxMap<u32, u32> {
    let mut parent: FxMap<u32, u32> = FxMap::default();
    let mut stack = vec![root];
    let mut children = Vec::new();
    while let Some(node) = stack.pop() {
        children.clear();
        walk::children(ast, node, &mut children);
        for &child in &children {
            parent.insert(child.index(), node.index());
        }
        stack.extend_from_slice(&children);
    }
    parent
}

/// The levels at `target` inside the body rooted at `root` of `def`: the
/// definition's levels (a function body's inner attributes included),
/// then each attributed node strictly between the root and the target,
/// and the target's own wrapper.
pub(super) fn node_levels(
    linter: &mut Linter<'_>,
    def: u32,
    file: u32,
    (root, parent): (NodeId, &FxMap<u32, u32>),
    target: NodeId,
) -> LResult<Levels> {
    let mut levels = linter.levels(def)?;
    let source = &linter.k.files[file as usize];
    let ast = &source.ast;
    let mut path = Vec::new();
    let mut at = target.index();
    while let Some(&up) = parent.get(&at) {
        if up == root.index() {
            break;
        }
        if matches!(
            ast.node(NodeId::from_index(up)).kind,
            Kind::Attributed { .. }
        ) {
            path.push(NodeId::from_index(up));
        }
        at = up;
    }
    // The scopes' expectations took their levels when evaluated.
    let mut touched = Vec::new();
    for &node in path.iter().rev() {
        let effects = linter
            .expanded
            .state
            .effective_attrs(ast, &source.text, file, node)
            .map_err(|error| LintError::new(file, error.offset, error.message))?;
        for effect in effects.iter() {
            linter.apply(&mut levels, file, effect, &mut touched)?;
        }
    }
    Ok(levels)
}
