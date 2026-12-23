//! `unexpected_cfgs`: the configuration options the predicates of the
//! crate a rustc command line compiles demand and its `--check-cfg` does
//! not expect. Like rustc's buffered lints they wait until the crate
//! resolves ([`State::finish_lints`]), each at the levels around the
//! syntax its predicate configures.
//!
//! `cfg!` and `cfg_select!` hold theirs as they expand. The attributes'
//! are found once the crate is expanded, by applying the owners' again:
//! configuration evaluated the same ones, a disabled owner's up to its
//! false `cfg`.

use super::State;
use crate::configuration::{Configurer, Demand};
use crate::lints::Lint;
use crate::names::{Crate, FxMap, NONE};
use crate::syntax::Kind;

/// The lint chain links of a crate's units.
#[derive(Default)]
struct Links {
    /// By attributed node.
    of: FxMap<(u32, u32), u32>,
    /// The chain around each unit's first link.
    around: FxMap<u32, u32>,
    /// The crate's own.
    root: u32,
}

impl State {
    /// Whether predicates' options are checked.
    pub(super) fn checks_options(&self) -> bool {
        let session = self.config.session.as_ref();
        session.is_some_and(|session| session.lints.expected.is_some())
    }

    /// Holds what is unexpected of `demanded` in unit `file` under lint
    /// chain `link`.
    pub(super) fn hold_unexpected(&mut self, link: u32, file: u32, demanded: Option<Vec<Demand>>) {
        let session = self.config.session.as_ref();
        let Some(expected) = session.and_then(|session| session.lints.expected.clone()) else {
            return;
        };
        for demand in demanded.unwrap_or_default() {
            let Some(message) = expected.unexpected(&demand.name, demand.value.as_deref()) else {
                continue;
            };
            // A macro's own predicate is reported once.
            let (at, offset) = self.physical(file, demand.at);
            if self.unexpected.insert((at, offset, message.clone())) {
                self.hold_lint(
                    link,
                    Lint::UnexpectedCfgs,
                    (file, demand.at),
                    message.into(),
                );
            }
        }
    }

    /// Holds what is unexpected of the attributes of `krate`'s units.
    pub(super) fn check_attribute_options(&mut self, k: &Crate, krate: u32) {
        let session = self.config.session.as_ref();
        if !self.checks_options() || session.is_none_or(|session| session.krate != krate) {
            return;
        }
        let mut links = Links::default();
        for (at, link) in self.lint_chain.iter().enumerate() {
            if k.crate_of_file(link.file) == krate {
                links.of.insert((link.file, link.node.index()), at as u32);
                links.around.entry(link.file).or_insert(link.parent);
            }
        }
        // The crate's own attributes are its root unit's first link.
        let root = k.modules[k.root_of_crate(krate) as usize].file;
        let first = self.lint_chain.iter().position(|link| link.file == root);
        links.root = first.map_or(NONE, |at| at as u32);
        for file in 0..k.files.len() as u32 {
            if k.crate_of_file(file) == krate {
                for (link, demanded) in self.demanded_by(k, file, &links) {
                    self.hold_unexpected(link, file, Some(demanded));
                }
            }
        }
    }

    /// The options each owner of unit `file` demands, with the lint chain
    /// around the owner.
    fn demanded_by(&self, k: &Crate, file: u32, links: &Links) -> Vec<(u32, Vec<Demand>)> {
        let source = &k.files[file as usize];
        let (ast, src) = (&source.ast, source.text.as_str());
        let forest = ast.attr_forest();
        let around = match links.around.get(&file) {
            Some(&parent) if parent != NONE => parent,
            _ => links.root,
        };
        let mut out = Vec::new();
        // The owners around the one being visited, with their chains.
        let mut outer: Vec<(u32, u32)> = Vec::new();
        for owner in &source.configured.owners {
            let Kind::Attributed { first, end, .. } = ast.node(owner.node).kind else {
                continue;
            };
            let node = owner.node.index();
            while outer.last().is_some_and(|&(last, _)| last < node) {
                outer.pop();
            }
            let captures = &ast.attr_captures()[first as usize..end as usize];
            let Some(start) = captures.first().map(|capture| capture.span.lo) else {
                continue;
            };
            let own = links.of.get(&(file, node)).copied().unwrap_or(NONE);
            let context = super::syntax_context(&self.files, file, start);
            let link = match (own, outer.last()) {
                (NONE, Some(&(_, link))) => link,
                (NONE, None) if context != 0 && context != super::INHERIT => {
                    self.invocations[context as usize - 1].lint
                }
                (NONE, None) => around,
                (own, _) => self.lint_chain[own as usize].parent,
            };
            outer.push((node, if own == NONE { link } else { own }));
            let allowance = |offset, feature: &str| self.allows_cfg(file, offset, feature);
            let mut ext = self.cfg_ext(file, start, &allowance);
            if let Some(captured) = &mut ext.captured {
                captured.unit = Some(ast);
            }
            let mut configurer = Configurer::with_ext(forest, src, &self.config, ext).demanding();
            let mut effects = Vec::new();
            for capture in captures {
                let parsed =
                    crate::attr::parse_attribute(forest, src, capture.first, capture.after);
                let Ok(Some((attr, _))) = parsed else {
                    break;
                };
                effects.clear();
                if !matches!(
                    configurer.apply_until_disabled(attr, &mut effects),
                    Ok(true)
                ) {
                    break;
                }
            }
            let demanded = configurer.take_demanded();
            if !demanded.is_empty() {
                out.push((link, demanded));
            }
        }
        out
    }
}
