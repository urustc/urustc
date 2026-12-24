//! The crate root's own attributes and name: `#![recursion_limit]`,
//! `#![crate_name]` and the features expansion reads, and the name a
//! crate has from its command line, its attribute or its file.

use super::ExpandError;
use crate::configuration::Config;
use crate::lexer::TokenKind;
use crate::names::{self, walk};

/// A crate root's recursion limit, its name with the name's position, and
/// which of its library attributes it has.
type RootAttributes = (u32, Option<(String, u32)>, (bool, bool, bool));

/// The default `recursion_limit`.
const RECURSION_LIMIT: u32 = 128;

pub(super) fn file_name_stem(file_name: &str) -> Option<String> {
    if file_name == "<anon>" {
        return None;
    }
    let path = std::path::Path::new(file_name);
    let stem = path.file_stem()?.to_str()?;
    Some(stem.replace('-', "_"))
}

/// `#![recursion_limit]` and `#![crate_name]` of crate root `root`, unit
/// `file`.
pub(super) fn root_attributes(
    file: u32,
    root: &names::SourceFile,
    config: &Config,
) -> Result<RootAttributes, ExpandError> {
    use crate::attr::{AttrInput, AttrKind};
    let node = root.ast.root();
    let attrs = walk::effective_attrs(&root.ast, &root.text, config, node).map_err(|error| {
        ExpandError {
            file,
            offset: error.offset,
            message: error.message.into(),
            notes: Vec::new(),
        }
    })?;
    let forest = root.ast.attr_forest();
    // Of repeated attributes, the first one counts.
    let mut limit = None;
    let mut name = None;
    for effect in &attrs {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        let value = |item: crate::attr::AttrItem| -> Option<String> {
            let AttrInput::Value { first, after } = item.input else {
                return None;
            };
            if after != first + 1 {
                return None;
            }
            let node = forest.node(first);
            let crate::tree::NodeKind::Token(kind @ (TokenKind::Str | TokenKind::RawStr)) =
                node.kind
            else {
                return None;
            };
            let token = crate::lexer::Token {
                span: node.span,
                kind,
            };
            let mut scratch = Vec::new();
            match crate::literal::decode(&root.text, token, &mut scratch) {
                Ok(Some(crate::literal::Literal::Str(value))) => Some(value.to_owned()),
                _ => None,
            }
        };
        if item.path.is_word(forest, &root.text, "recursion_limit") {
            limit = limit.or_else(|| value(item)?.parse::<u32>().ok());
        } else if item.path.is_word(forest, &root.text, "crate_name") {
            let offset = effect.attr.span.lo;
            match value(item) {
                Some(found) => {
                    if name.is_none() {
                        name = Some((found, offset));
                    }
                }
                None => {
                    return Err(ExpandError {
                        file,
                        offset,
                        message: "crate_name requires a string value".into(),
                        notes: Vec::new(),
                    });
                }
            }
        }
    }
    let staged = walk::lists_word(&root.ast, &root.text, &attrs, "feature", "staged_api");
    let suggestion = walk::lists_word(
        &root.ast,
        &root.text,
        &attrs,
        "feature",
        "deprecated_suggestion",
    );
    let decl_macro = walk::lists_word(&root.ast, &root.text, &attrs, "feature", "decl_macro");
    let limit = limit.unwrap_or(RECURSION_LIMIT);
    Ok((limit, name, (staged, suggestion, decl_macro)))
}

pub(super) fn resolve_crate_name(
    explicit: Option<String>,
    attr: Option<(String, u32)>,
    stem: Option<String>,
) -> Result<String, ExpandError> {
    let valid =
        |name: &str| !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    if let Some((name, offset)) = &attr {
        if !valid(name) {
            return Err(ExpandError {
                file: 0,
                offset: *offset,
                message: "invalid crate name".into(),
                notes: Vec::new(),
            });
        }
        if let Some(explicit) = &explicit
            && explicit != name
        {
            return Err(ExpandError {
                file: 0,
                offset: *offset,
                message: "--crate-name disagrees with #![crate_name]".into(),
                notes: Vec::new(),
            });
        }
    }
    let name = explicit
        .or(attr.map(|(name, _)| name))
        .or(stem)
        .unwrap_or_else(|| "rust_out".to_owned());
    if !valid(&name) {
        return Err(ExpandError {
            file: 0,
            offset: 0,
            message: "invalid crate name".into(),
            notes: Vec::new(),
        });
    }
    Ok(name)
}
