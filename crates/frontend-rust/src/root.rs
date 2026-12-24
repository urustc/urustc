//! What a crate root says of the crate, which a command line needs before
//! it compiles: `#![crate_name]`, `#![crate_type]` and `#![feature]`.

use crate::attr::{AttrInput, AttrKind};
use crate::configuration::Config;
use crate::names::walk;

#[derive(Debug, Default)]
pub struct Attributes {
    pub name: Option<String>,
    /// Each crate type, as it is written.
    pub types: Vec<String>,
    /// The bytes of each `#![feature]`.
    pub features: Vec<(u32, u32)>,
}

impl Attributes {
    /// These, or none for a root `text` that does not parse as a whole:
    /// an error in its syntax comes before one in what they say.
    pub fn of_whole(self, text: &str, config: &Config) -> Attributes {
        match crate::syntax::parse_crate_in(text, config.edition) {
            Ok(_) => self,
            Err(_) => Attributes::default(),
        }
    }

    /// Reads them from the head of a root's source `text` under `config`,
    /// not its items. One with an error has none: compiling the root
    /// reports it.
    pub fn read(text: &str, config: &Config) -> Attributes {
        let mut found = Attributes::default();
        let Ok(ast) = crate::syntax::parse_crate_head(text, config.edition) else {
            return found;
        };
        let Ok(attrs) = walk::effective_attrs(&ast, text, config, ast.root()) else {
            return found;
        };
        found.features = walk::named_attrs(&ast, text, &attrs, "feature")
            .map(|span| (span.lo, span.hi))
            .collect();
        let forest = ast.attr_forest();
        for effect in &attrs {
            let AttrKind::Normal(item) = effect.attr.kind else {
                continue;
            };
            let AttrInput::Value { first, after } = item.input else {
                continue;
            };
            let value = crate::lints::attrs::string_value(forest, text, first, after);
            let Some(value) = value else { continue };
            if item.path.is_word(forest, text, "crate_name") {
                found.name.get_or_insert(value);
            } else if item.path.is_word(forest, text, "crate_type") {
                found.types.push(value);
            }
        }
        found
    }
}
