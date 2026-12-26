//! Linkage: exact linker names and the foreign item rules checked before
//! typing.
//!
//! The attribute contracts ([`attribute`], from [`super::attrs`]) admit
//! `#[unsafe(no_mangle)]` and `#[unsafe(export_name = "..")]` on function
//! and static definitions and `#[link_name = ".."]` (without a wrapper)
//! on foreign declarations, where it is otherwise ignored. A spelling
//! must be a nonempty, NUL-free string literal. The first `export_name`
//! wins over `no_mangle`, and the first `link_name` over later ones.
//! `#[unsafe(link_section = "..")]` places a function or static
//! definition ([`section`]), and `#[used]` keeps a static whatever names
//! it ([`used`]).
//!
//! [`check_items`] follows the attribute contracts, as the reference
//! does: first every external block must be `unsafe` (in collection
//! order), then each definition in definition order:
//! - a `safe` qualifier needs a foreign declaration (a trait member's
//!   is its header's error);
//! - a variadic tail needs one too, or a feature and an `unsafe`
//!   function ([`variadic_definition`]), and there a name;
//! - a foreign function takes no `const`, `async` or `extern` qualifier,
//!   no type or const parameters, and no export attribute;
//! - an exported function has no type or const parameters (its own or
//!   its impl's): it has no stable external argument identity;
//! - an exported definition's symbol is not an earlier one's.

use super::{LResult, Lint, LintError, Linter};
use crate::attr::{AttrInput, Safety};
use crate::configuration::Platform;
use crate::literal::Literal;
use crate::lowered::hostimport;
use crate::names::{DefKind, FxMap, NONE, ScopeKind, walk};
use crate::syntax::{GenericKind, Item, ItemKind, Kind, NodeId};
use crate::tree::Forest;

pub const UNSAFE_WRAPPER: &str = "invalid unsafe wrapper for linkage attribute";
pub const OWNER: &str = "linkage attribute requires a function or static item";
pub const STRING: &str = "linkage attribute requires a string literal";
pub const SPELLING: &str = "external symbol spelling must be nonempty and NUL-free";
pub const OWNERSHIP: &str = "linkage attribute does not match declaration ownership";
pub const SECTION: &str = "link section name must be nonempty letters, digits, `_` and `.`";
pub const USED_OWNER: &str = "`#[used]` requires a static definition";
pub const USED_FORM: &str = "`#[used]` takes no argument but `compiler` or `linker`";
pub const USED_GATE: &str = "`#[used(compiler)]` and `#[used(linker)]` require used_with_arg";
pub const COLLISION: &str = "multiple definitions export the same exact symbol";
pub const GENERIC_EXPORT: &str =
    "generic function exports require a stable external argument identity";
pub const EXTERN_UNSAFE: &str = "external blocks require unsafe";
pub const FOREIGN_SAFETY: &str = "foreign safety qualifier requires an unsafe external block";
pub const SAFE_QUALIFIER: &str = "safe qualifier requires a foreign declaration";
pub const FOREIGN_QUALIFIER: &str = "invalid foreign function definition or qualifier";
pub const FOREIGN_GENERICS: &str = "foreign functions cannot have type or const parameters";
pub const VARIADIC_ASYNC: &str = "functions cannot be both `async` and C-variadic";
pub const VARIADIC_CONST: &str = "c-variadic const function definitions are unstable";
pub const VARIADIC_SAFE: &str = "functions with a C variable argument list must be unsafe";
pub const VARIADIC_UNNAMED: &str = "missing pattern for `...` argument";
pub const IMPORT_MODULE: &str =
    "`wasm_import_module` is incompatible with other arguments in `#[link]` attributes";
pub const LINK_CFG_GATE: &str = "conditional native links require the link_cfg crate feature";

/// The exact linker names the attributes select.
#[derive(Default)]
pub struct Linkage {
    /// The exported function and static definitions (and foreign
    /// declarations wrongly carrying an export attribute), in definition
    /// order.
    pub exported: Vec<u32>,
    /// Each exported definition's or renamed foreign declaration's
    /// spelling; an export without an entry is named by its identifier.
    pub names: FxMap<u32, Box<str>>,
    /// The foreign statics declared `#[linkage = "extern_weak"]`: each
    /// is a holder of its weak symbol's address, null when no definition
    /// links (rustc's `check_and_apply_linkage`).
    pub weak: FxMap<u32, ()>,
    /// What each function's attributes ask of the code generated for it
    /// ([`HINT_INLINE`] and the others): the first `#[inline]` it
    /// carries, and `#[cold]`. A function without either has no entry.
    pub hints: FxMap<u32, u8>,
    /// The object section `#[link_section]` names for a function or
    /// static definition, the first one it carries.
    pub sections: FxMap<u32, Box<str>>,
    /// The static definitions `#[used]` keeps, in definition order.
    pub used: Vec<u32>,
}

/// `#[inline]`: inlining the function is likely worth its size.
pub const HINT_INLINE: u8 = 1;
/// `#[inline(always)]`: every direct call of the function is inlined.
pub const HINT_ALWAYS: u8 = 2;
/// `#[inline(never)]`: no call of the function is inlined.
pub const HINT_NEVER: u8 = 4;
/// `#[cold]`: the function is rarely called.
pub const HINT_COLD: u8 = 8;

impl Linkage {
    /// Whether function `def` is compiled where it is used: `#[inline]` or
    /// `#[inline(always)]`, and not `#[cold]`.
    pub fn inlined(&self, def: u32) -> bool {
        let hints = self.hints.get(&def).copied().unwrap_or(0);
        hints & (HINT_INLINE | HINT_ALWAYS) != 0 && hints & (HINT_NEVER | HINT_COLD) == 0
    }

    /// The linker name of exported definition or foreign declaration
    /// `def`: its selected spelling, or its identifier.
    pub fn symbol<'a>(&'a self, k: &'a crate::names::Crate, def: u32) -> &'a str {
        match self.names.get(&def) {
            Some(name) => name,
            None => k.names.get(k.defs[def as usize].name),
        }
    }

    /// Whether `def` is an exported definition.
    pub fn is_exported(&self, def: u32) -> bool {
        self.exported.binary_search(&def).is_ok()
    }
}

/// The linkage attribute kinds.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Attr {
    NoMangle,
    ExportName,
    LinkName,
}

/// Checks one linkage attribute of `def` (a function or static when
/// `item_owner`) at `at` and records its spelling. Precedence: owner,
/// wrapper, then the value.
pub fn attribute(
    linter: &mut Linter<'_>,
    (file, at): (u32, u32),
    def: u32,
    item_owner: bool,
    (kind, safety, input): (Attr, Safety, AttrInput),
    src: &str,
) -> LResult<()> {
    let error = |message| Err(LintError::new(file, at, message));
    if kind != Attr::LinkName && !item_owner {
        return error(OWNER);
    }
    // `#[unsafe(..)]` export attributes are permitted in every edition and
    // required from 2024 (rustc's attribute safety by the attribute path's
    // edition); `link_name` is never unsafe.
    let wrapped = safety == Safety::Unsafe;
    let edition = linter.expanded.state.edition_at(linter.k, file, at);
    let required = kind != Attr::LinkName && edition.at_least_2024();
    if wrapped && kind == Attr::LinkName || !wrapped && required {
        return error(UNSAFE_WRAPPER);
    }
    if def == NONE {
        return Ok(());
    }
    let spelling = match (kind, input) {
        (Attr::NoMangle, _) => None,
        // The value may have expanded.
        (_, AttrInput::Value { first, after }) => {
            let ast = &linter.k.files[file as usize].ast;
            let state = &linter.expanded.state;
            match state.attr_string(ast, src, file, (first, after)) {
                Some(value) => Some(value),
                None => return error(STRING),
            }
        }
        _ => return error(STRING),
    };
    if spelling
        .as_ref()
        .is_some_and(|s| s.is_empty() || s.contains('\0'))
    {
        return error(SPELLING);
    }
    let foreign = linter.k.foreign.contains_key(&def);
    let linkage = &mut linter.linkage;
    match kind {
        Attr::LinkName => {
            if foreign && let Some(name) = spelling {
                linkage.names.entry(def).or_insert_with(|| name.into());
            }
        }
        Attr::NoMangle | Attr::ExportName => {
            if linkage.exported.last() != Some(&def) {
                linkage.exported.push(def);
            }
            if let Some(name) = spelling {
                linkage.names.entry(def).or_insert_with(|| name.into());
            }
        }
    }
    Ok(())
}

/// Checks a `#[link_section]` of `def` (a function or static when
/// `item_owner`) at `at` and records its name. Elsewhere, as on a foreign
/// declaration, it is inert (rustc's `unused_attributes`).
pub fn section(
    linter: &mut Linter<'_>,
    (file, at): (u32, u32),
    (def, item_owner): (u32, bool),
    (safety, input): (Safety, AttrInput),
    src: &str,
) -> LResult<()> {
    let error = |message| Err(LintError::new(file, at, message));
    let edition = linter.expanded.state.edition_at(linter.k, file, at);
    if safety != Safety::Unsafe && edition.at_least_2024() {
        return error(UNSAFE_WRAPPER);
    }
    let AttrInput::Value { first, after } = input else {
        return error(STRING);
    };
    let ast = &linter.k.files[file as usize].ast;
    let state = &linter.expanded.state;
    let Some(name) = state.attr_string(ast, src, file, (first, after)) else {
        return error(STRING);
    };
    // What an object section's name can be in the public program text.
    let spelled = |c: u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.');
    if name.is_empty() || !name.bytes().all(spelled) {
        return error(SECTION);
    }
    if item_owner && !linter.k.foreign.contains_key(&def) {
        let sections = &mut linter.linkage.sections;
        sections.entry(def).or_insert_with(|| name.into());
    }
    Ok(())
}

/// Checks a `#[used]` of `def` at `at` and records it.
pub fn used(
    linter: &mut Linter<'_>,
    (file, at): (u32, u32),
    def: u32,
    input: AttrInput,
    (forest, src): (&Forest, &str),
) -> LResult<()> {
    let error = |message| Err(LintError::new(file, at, message));
    let k = linter.k;
    if def == NONE || k.defs[def as usize].kind != DefKind::Static || k.foreign.contains_key(&def) {
        return error(USED_OWNER);
    }
    match input {
        AttrInput::Word => {}
        AttrInput::Group(group) => {
            let words: Vec<&str> = (forest.children(group))
                .map(|id| &src[forest.node(id).span.range()])
                .collect();
            if !matches!(words[..], ["compiler" | "linker"]) {
                return error(USED_FORM);
            }
            if !linter.requests(file, "used_with_arg") {
                return error(USED_GATE);
            }
        }
        AttrInput::Value { .. } => return error(USED_FORM),
    }
    let used = &mut linter.linkage.used;
    if used.last() != Some(&def) {
        used.push(def);
    }
    Ok(())
}

/// Records foreign static `def`'s `#[linkage = "extern_weak"]` (std's
/// `weak!` and thread-local destructor registration). Other linkages,
/// and the attribute elsewhere, stay inert.
pub fn import_linkage(linter: &mut Linter<'_>, file: u32, def: u32, input: AttrInput, src: &str) {
    let k = linter.k;
    if def == NONE || k.defs[def as usize].kind != DefKind::Static || !k.foreign.contains_key(&def)
    {
        return;
    }
    let ast = &k.files[file as usize].ast;
    if let AttrInput::Value { first, after } = input
        && linter
            .expanded
            .state
            .attr_string(ast, src, file, (first, after))
            .as_deref()
            == Some("extern_weak")
    {
        linter.linkage.weak.insert(def, ());
    }
}

/// Exports function `def`, a `#[panic_handler]`, under the name of the
/// weak language item `panic_impl` a source core declares in its extern
/// blocks: rustc binds those declarations to the handler.
pub fn panic_handler(linter: &mut Linter<'_>, def: u32) {
    let linkage = &mut linter.linkage;
    if linkage.exported.last() != Some(&def) {
        linkage.exported.push(def);
    }
    linkage
        .names
        .entry(def)
        .or_insert_with(|| "panic_impl".into());
}

/// Exports function definition `def`, a `#[rustc_std_internal_symbol]`,
/// under its identifier: the allocator shims a `#[global_allocator]`
/// expansion defines and alloc's `__rdl_alloc_error_handler`, which
/// alloc's extern blocks declare by the same names. A declaration in an
/// extern block exports nothing.
pub fn internal_symbol(linter: &mut Linter<'_>, def: u32) {
    let Some((file, _, item)) = item_of(linter.k, def) else {
        return;
    };
    if !matches!(item.kind, ItemKind::Function(sig) if sig.body.is_some())
        || unlinked_runtime(linter, file)
    {
        return;
    }
    let linkage = &mut linter.linkage;
    if linkage.exported.last() != Some(&def) {
        linkage.exported.push(def);
    }
}

/// Whether unit `file` belongs to a panic runtime the session's strategy
/// does not link: rustc injects `panic_unwind` under `--panic=unwind` and
/// `panic_abort` otherwise, so the other `#![panic_runtime]` crate of a
/// whole graph (std's dependency, never loaded) exports nothing (macro
/// hosts).
fn unlinked_runtime(linter: &Linter<'_>, file: u32) -> bool {
    let k = linter.k;
    let krate = k.crate_of_file(file);
    if krate == 0 {
        return false;
    }
    let guest = &k.guests[krate as usize - 1];
    let selected = if linter.expanded.state.config.unwind {
        "panic_unwind"
    } else {
        "panic_abort"
    };
    let name = k.name(guest.key);
    if name == selected || !matches!(name, "panic_unwind" | "panic_abort") {
        return false;
    }
    let root = k.modules[guest.module as usize].file;
    linter
        .node_attrs(root, k.files[root as usize].ast.root())
        .is_ok_and(|attrs| {
            let source = &k.files[root as usize];
            walk::has_word_attr(&source.ast, &source.text, &attrs, "panic_runtime")
        })
}

/// The item of definition `def`, with its unit and offset.
fn item_of(k: &crate::names::Crate, def: u32) -> Option<(u32, u32, &Item)> {
    let d = &k.defs[def as usize];
    if d.file == NONE {
        return None;
    }
    let ast = &k.files[d.file as usize].ast;
    let node = ast.node(NodeId::from_index(d.node));
    match node.kind {
        Kind::Item(id) => Some((d.file, node.span.lo, ast.item(id))),
        _ => None,
    }
}

/// A function signature's variadic tail: its last parameter.
fn variadic(k: &crate::names::Crate, file: u32, sig: crate::syntax::FnSig) -> Option<NodeId> {
    let ast = &k.files[file as usize].ast;
    let last = NodeId::from_index(*ast.list(sig.params).last()?);
    crate::types::foreign::is_variadic_param(ast, last).then_some(last)
}

/// The rules of a function defined with the variadic `tail`: a feature,
/// `extern "C"` or `extern "C-unwind"`, no coroutine, no constant
/// evaluation without another feature, and `unsafe`, as the callee reads
/// what the caller says it passed.
fn variadic_definition(
    linter: &Linter<'_>,
    (file, at): (u32, u32),
    (sig, tail): (crate::syntax::FnSig, NodeId),
) -> LResult<()> {
    let source = &linter.k.files[file as usize];
    let ast = &source.ast;
    let tail = ast.node(tail).span.lo;
    let of_c = match sig.abi.map(|abi| ast.node(abi).kind) {
        Some(Kind::Literal(lit)) => matches!(
            ast.literal_value(&source.text, lit),
            Literal::Str("C" | "C-unwind")
        ),
        _ => sig.is_extern,
    };
    let state = &linter.expanded.state;
    let requests =
        |feature| linter.requests(file, feature) || state.allows_internal(file, at, feature);
    let (at, message) = if !requests("c_variadic") {
        (at, crate::types::foreign::VARIADIC_DEFINITION)
    } else if !of_c {
        (tail, crate::types::foreign::VARIADIC_CONVENTION)
    } else if sig.is_async {
        (at, VARIADIC_ASYNC)
    } else if sig.is_const && !requests("const_c_variadic") {
        (at, VARIADIC_CONST)
    } else if sig.safety != crate::syntax::Safety::Unsafe {
        (tail, VARIADIC_SAFE)
    } else {
        return Ok(());
    };
    Err(LintError::new(file, at, message))
}

/// Whether an item's active generics include a type or const parameter.
fn has_type_params(k: &crate::names::Crate, file: u32, item: &Item) -> bool {
    let source = &k.files[file as usize];
    let ast = &source.ast;
    ast.list(item.generics).iter().any(|&raw| {
        walk::active(ast, &source.configured, NodeId::from_index(raw)).is_some_and(|node| {
            matches!(ast.node(node).kind, Kind::Generic(g) if ast.generic(g).kind != GenericKind::Lifetime)
        })
    })
}

/// Whether the external block of foreign declaration `def` (in `file`)
/// is written without `unsafe`.
fn plain_block(k: &crate::names::Crate, file: u32, def: u32) -> bool {
    let Some(&block) = k.foreign.get(&def) else {
        return false;
    };
    let ast = &k.files[file as usize].ast;
    let node = ast.node(NodeId::from_index(block));
    matches!(node.kind, Kind::Item(id) if matches!(ast.item(id).kind, ItemKind::ExternBlock { is_unsafe: false, .. }))
}

/// The foreign item checking item rules, after the attribute contracts
/// and before typing. From edition 2024 every external block is
/// `unsafe`; before it, only a block whose declarations carry a safety
/// qualifier must be (rustc's `check_item_safety`).
pub fn check_items(linter: &mut Linter<'_>) -> LResult<()> {
    let k = linter.k;
    for &(file, node, _) in &k.extern_blocks {
        let ast = &k.files[file as usize].ast;
        let node = ast.node(NodeId::from_index(node));
        if let Kind::Item(id) = node.kind
            && let ItemKind::ExternBlock {
                is_unsafe: false, ..
            } = ast.item(id).kind
            && (linter.expanded.state)
                .edition_at(k, file, node.span.lo)
                .at_least_2024()
        {
            return Err(LintError::new(file, node.span.lo, EXTERN_UNSAFE));
        }
    }
    let linkage = &linter.linkage;
    let mut symbols: FxMap<&str, ()> = FxMap::default();
    let mut unnamed = Vec::new();
    for def in k.own_defs() {
        let kind = k.defs[def as usize].kind;
        if !matches!(kind, DefKind::Function | DefKind::Static) {
            continue;
        }
        let Some((file, at, item)) = item_of(k, def) else {
            continue;
        };
        let error = |message| Err(LintError::new(file, at, message));
        let foreign = k.foreign.contains_key(&def);
        let exported = linkage.is_exported(def);
        let qualified = match item.kind {
            ItemKind::Function(sig) => sig.safety != crate::syntax::Safety::Default,
            ItemKind::Static { safety, .. } => safety != crate::syntax::Safety::Default,
            _ => false,
        };
        if foreign && qualified && plain_block(k, file, def) {
            return error(FOREIGN_SAFETY);
        }
        if let ItemKind::Function(sig) = item.kind {
            if foreign {
                if sig.is_const || sig.is_async || sig.is_extern {
                    return error(FOREIGN_QUALIFIER);
                }
                if has_type_params(k, file, item) {
                    return error(FOREIGN_GENERICS);
                }
            } else if sig.safety == crate::syntax::Safety::Safe
                && k.scopes[k.defs[def as usize].scope as usize].kind != ScopeKind::Trait
            {
                // A trait member's qualifiers are its header's.
                return error(SAFE_QUALIFIER);
            } else if let Some(tail) = variadic(k, file, sig) {
                variadic_definition(linter, (file, at), (sig, tail))?;
                if matches!(k.files[file as usize].ast.node(tail).kind, Kind::Variadic) {
                    unnamed.push((def, file, tail));
                }
            }
        }
        if !exported {
            continue;
        }
        if foreign {
            return error(OWNERSHIP);
        }
        if kind == DefKind::Function && generic_function(linter, def, file, item) {
            return error(GENERIC_EXPORT);
        }
        if symbols.insert(linkage.symbol(k, def), ()).is_some() {
            return error(COLLISION);
        }
    }
    for (def, file, tail) in unnamed {
        let levels = linter.levels(def)?;
        let at = k.files[file as usize].ast.node(tail).span.lo;
        let error = LintError::new(file, at, VARIADIC_UNNAMED);
        linter.report(&levels, Lint::VarargsWithoutPattern, error)?;
    }
    Ok(())
}

/// Whether function `def` (`item` in `file`) or its impl or trait has a
/// type or const parameter.
fn generic_function(linter: &Linter<'_>, def: u32, file: u32, item: &Item) -> bool {
    let k = linter.k;
    if has_type_params(k, file, item) {
        return true;
    }
    let scope = k.defs[def as usize].scope;
    if !matches!(
        k.scopes[scope as usize].kind,
        ScopeKind::Impl | ScopeKind::Trait
    ) {
        return false;
    }
    linter
        .blocks
        .get(&scope)
        .and_then(|&block| item_of(k, block))
        .is_some_and(|(file, _, item)| has_type_params(k, file, item))
}

/// One `#[link(name = "..", kind = "..")]` native library of an
/// external block (the native link manifest).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeLibrary {
    pub name: Box<str>,
    /// `kind = "static"`; otherwise a dynamic library.
    pub is_static: bool,
}

/// The native libraries the crate's external blocks link, in collection
/// order, each name and kind once.
pub fn native_libraries(linter: &Linter<'_>) -> LResult<Vec<NativeLibrary>> {
    let k = linter.k;
    let mut found: Vec<NativeLibrary> = Vec::new();
    for &(file, node, _) in &k.extern_blocks {
        for effect in linter.wrapper_attrs(file, node)?.iter() {
            let (mut name, mut is_static) = (None, false);
            let (mut library, mut module) = (false, false);
            link_arguments(linter, file, &effect.attr, |key, value| match key {
                "name" => (name, library) = (Some(value), true),
                "kind" => (is_static, library) = (value == "static", true),
                "wasm_import_module" => module = true,
                _ => {}
            });
            if library && module {
                let at = linter.k.files[file as usize]
                    .ast
                    .node(NodeId::from_index(node));
                return Err(LintError::new(file, at.span.lo, IMPORT_MODULE));
            }
            let Some(name) = name.filter(|name| !name.is_empty()) else {
                continue;
            };
            if !link_selected(linter, file, &effect.attr) {
                continue;
            }
            let library = NativeLibrary {
                name: name.into_boxed_str(),
                is_static,
            };
            if !found.contains(&library) {
                found.push(library);
            }
        }
    }
    Ok(found)
}

/// Gives `each` the `key = "value"` arguments of `attr` of unit `file`, if it
/// is a `#[link(..)]`.
fn link_arguments(
    linter: &Linter<'_>,
    file: u32,
    attr: &crate::attr::Attr,
    mut each: impl FnMut(&str, String),
) {
    let source = &linter.k.files[file as usize];
    let forest = source.ast.attr_forest();
    let src = &source.text;
    let crate::attr::AttrKind::Normal(item) = attr.kind else {
        return;
    };
    let AttrInput::Group(group) = item.input else {
        return;
    };
    if !item.path.is_word(forest, src, "link") {
        return;
    }
    let children = forest.children(group);
    let mut start = children.start;
    while start < children.end {
        let end = forest.find_sibling(start, children.end, crate::lexer::Punct::Comma);
        let key = crate::tree::ident_name(src, forest.node(start)).map(|(key, _)| key);
        let value = (end > start + 2 && forest.node(start + 1).is_punct(crate::lexer::Punct::Eq))
            .then(|| {
                linter
                    .expanded
                    .state
                    .attr_string(&source.ast, src, file, (start + 2, end))
            })
            .flatten();
        if let (Some(key), Some(value)) = (key, value) {
            each(key, value);
        }
        start = end + 1;
    }
}

/// Names the functions of each external block that a WebAssembly module
/// imports from the module `#[link(wasm_import_module = "..")]` states
/// ([`hostimport`]). Another platform ignores the argument.
pub fn name_host_imports(linter: &mut Linter<'_>) -> LResult<()> {
    let k = linter.k;
    if linter.expanded.state.config.platform != Platform::Wasm32Wasi {
        return Ok(());
    }
    let mut modules: FxMap<(u32, u32), String> = FxMap::default();
    for &(file, node, _) in &k.extern_blocks {
        for effect in linter.wrapper_attrs(file, node)?.iter() {
            link_arguments(linter, file, &effect.attr, |key, value| {
                if key == "wasm_import_module" {
                    modules.entry((file, node)).or_insert(value);
                }
            });
        }
    }
    if modules.is_empty() {
        return Ok(());
    }
    for (&def, &block) in &k.foreign {
        let d = &k.defs[def as usize];
        if d.kind == DefKind::Function
            && let Some(module) = modules.get(&(d.file, block))
        {
            let name = hostimport::symbol(module, linter.linkage.symbol(k, def));
            linter.linkage.names.insert(def, name.into_boxed_str());
        }
    }
    Ok(())
}

/// The configuration of whole-graph crate `krate` (0 or `1 + i`): a
/// guest's own while it expanded, else the root's.
pub(super) fn crate_config(
    state: &crate::expand::State,
    krate: u32,
) -> &crate::configuration::Config {
    match krate {
        0 => &state.config,
        g => &state.guest_configs[g as usize - 1],
    }
}

/// Whether `#[link(..)]` attribute `attr` of unit `file` selects its
/// library: it has no `cfg(..)` argument, or the predicate holds in the
/// configuration of the attribute's crate. Configuration checked the
/// argument.
fn link_selected(linter: &Linter<'_>, file: u32, attr: &crate::attr::Attr) -> bool {
    let source = &linter.k.files[file as usize];
    let forest = source.ast.attr_forest();
    let Ok(Some(operands)) = crate::configuration::link_operands(forest, &source.text, attr) else {
        return true;
    };
    let config = crate_config(&linter.expanded.state, linter.k.crate_of_file(file));
    let allowance = |_, _: &str| true;
    let mut ext = linter.expanded.state.cfg_ext(file, 0, &allowance);
    if let Some(captured) = &mut ext.captured {
        captured.unit = Some(&source.ast);
    }
    crate::configuration::Evaluator::new(forest, &source.text, config)
        .with_ext(ext)
        .predicate(operands.start, operands.end, 1)
        .is_ok_and(|(value, _)| value)
}

/// Rejects a `#[link(.., cfg(..))]` among `attrs` of unit `file` when
/// its crate does not enable `#![feature(link_cfg)]`, at the attribute.
pub fn check_link_cfg(
    linter: &Linter<'_>,
    file: u32,
    attrs: &[crate::configuration::AttrEffect],
) -> LResult<()> {
    let k = linter.k;
    let source = &k.files[file as usize];
    let forest = source.ast.attr_forest();
    for effect in attrs {
        if !crate::configuration::is_link(forest, &source.text, &effect.attr)
            || !matches!(
                crate::configuration::link_operands(forest, &source.text, &effect.attr),
                Ok(Some(_))
            )
        {
            continue;
        }
        if !linter.requests(file, "link_cfg") {
            return Err(LintError::new(file, effect.attr.span.lo, LINK_CFG_GATE));
        }
    }
    Ok(())
}

/// `(unit, offset)` of every `#[link(.., cfg(..))]` that configuration
/// kept on a still enabled owner of a crate without `link_cfg`, by unit
/// and offset. The reference gates every attribute owner: fields,
/// parameters, generics, statements and expressions as well as items
/// and external blocks.
pub fn ungated_link_cfgs(linter: &Linter<'_>) -> Vec<(u32, u32)> {
    let k = linter.k;
    let mut found = Vec::new();
    for (file, source) in k.files.iter().enumerate() {
        let file = file as u32;
        for &(node, at) in &source.configured.link_cfgs {
            if !linter.requests(file, "link_cfg")
                && !walk::is_disabled(&source.configured, NodeId::from_index(node))
            {
                found.push((file, at));
            }
        }
    }
    found.sort_unstable();
    found
}

/// The native link manifest of `libraries`: schema 1, or schema 2 with
/// the original Rust personality under `--panic=unwind` (hosts).
pub fn native_manifest(libraries: &[NativeLibrary], unwind: bool) -> String {
    let mut out = String::from(if unwind {
        "{\"schema\":2,\"target\":\"x86_64-linux\",\"panic\":\"unwind\",\
         \"personality\":\"rust_eh_personality\",\"libraries\":["
    } else {
        "{\"schema\":1,\"target\":\"x86_64-linux\",\"libraries\":["
    });
    for (n, library) in libraries.iter().enumerate() {
        if n > 0 {
            out.push(',');
        }
        out.push_str(if library.is_static {
            "{\"kind\":\"static\",\"name\":\""
        } else {
            "{\"kind\":\"dylib\",\"name\":\""
        });
        for c in library.name.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out.push_str("\"}");
    }
    out.push_str("]}\n");
    out
}
