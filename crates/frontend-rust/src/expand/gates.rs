//! The syntax of an expanded crate that needs a feature of that crate:
//! `#[bench]` and `#[test_case]` (PA10), and the tuple and record patterns
//! of a type-qualified path, `<E>::V(x)` (PA13). Expansion keeps the few
//! attributes and the parser the patterns ([`Ast::qualified_patterns`]), so
//! a crate without either costs nothing.

use super::attrs::GATED_MACROS;
use super::{ExpandError, Session, State};
use crate::attr::{Attr, AttrKind};
use crate::names::{NameError, walk};
use crate::syntax::{Ast, NodeId};

const QUALIFIED: &str = "qualified constructor patterns require more_qualified_paths";

/// A kept attribute that needs a feature of its crate: what module and
/// unit it is in, its offset and its entry of [`GATED_MACROS`].
#[derive(Clone, Copy, Debug)]
pub(super) struct GatedAttr {
    module: u32,
    file: u32,
    offset: u32,
    gate: usize,
}

impl State {
    /// Keeps attribute `attr` of module `module`, unit `file`, whose
    /// feature the crate must enable ([`Session::check_gates`]).
    #[cold]
    pub(crate) fn gated_attr(
        &mut self,
        ast: &Ast,
        src: &str,
        (module, file): (u32, u32),
        attr: &Attr,
    ) {
        let AttrKind::Normal(item) = attr.kind else {
            return;
        };
        let forest = ast.attr_forest();
        let gate = GATED_MACROS
            .iter()
            .position(|&(name, _)| item.path.is_word(forest, src, name));
        self.gated.extend(gate.map(|gate| GatedAttr {
            module,
            file,
            offset: attr.span.lo,
            gate,
        }));
    }
}

impl Session<'_> {
    /// Reports the first syntax whose feature its crate does not enable:
    /// a kept attribute, then a constructor pattern.
    pub(super) fn check_gates(&mut self) -> Result<(), ExpandError> {
        self.check_attributes()?;
        self.check_patterns()
    }

    /// The first kept attribute whose feature is missing. The view of an
    /// expanded crate only lists attributes.
    fn check_attributes(&mut self) -> Result<(), ExpandError> {
        let gated = std::mem::take(&mut self.state().gated);
        if self.state().config.lists_definitions {
            return Ok(());
        }
        let refused = gated.iter().find(|attr| {
            let feature = GATED_MACROS[attr.gate].1;
            !self.c.root_feature(attr.module, feature)
        });
        let Some(attr) = refused else {
            return Ok(());
        };
        let (name, feature) = GATED_MACROS[attr.gate];
        let message = format!("{name} requires the {feature} feature");
        Err(self.name_error(NameError::new(attr.file, attr.offset, message)))
    }

    /// The first tuple or record pattern of a type-qualified path that
    /// configuration keeps, in a crate without `more_qualified_paths`.
    fn check_patterns(&mut self) -> Result<(), ExpandError> {
        let k = &self.c.krate;
        let found = (0u32..).zip(&k.files).find_map(|(file, source)| {
            let patterns = &source.ast.qualified_patterns;
            if patterns.is_empty() || self.c.root_feature(k.root_of(file), "more_qualified_paths") {
                return None;
            }
            let kept = |&&id: &&u32| !walk::is_disabled(&source.configured, NodeId::from_index(id));
            let id = *patterns.iter().find(kept)?;
            let at = source.ast.node(NodeId::from_index(id)).span.lo;
            Some(NameError::new(file, at, QUALIFIED))
        });
        found.map_or(Ok(()), |error| Err(self.name_error(error)))
    }
}
