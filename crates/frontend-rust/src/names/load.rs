//! Module loading: parsing each source once, interning its parse names
//! and discovering the configured module tree.
//!
//! The traversal is depth-first in configured source order with an
//! explicit stack, so module, file and unit IDs follow source order and
//! deep nesting does not consume the call stack. A file module's path
//! follows rustc's directory ownership rules (`name/mod.rs`, `#[path]`
//! acting like a `mod.rs` owner, no default paths in blocks); child
//! directories follow the requested path, while the provider's canonical
//! identity keys the parse cache and the inclusion cycle check.

use std::path::{Path, PathBuf};

use super::intern::{Interner, NameId};
use super::walk::{self, PathAttr};
use super::{FxMap, NONE, NameError, RootSource, SourceFile, SourceProvider};
use crate::configuration::Config;
use crate::lexer::Span;
use crate::syntax::{self, Ast, ItemKind, Kind, NodeId};

/// How a module's body is reached.
#[derive(Clone, Copy, Debug)]
pub enum Body {
    /// The root items of the module's file.
    FileRoot,
    /// The items of an inline `mod` item in the module's file.
    Inline(u32),
}

/// One module instance found by loading, in traversal order.
#[derive(Clone, Copy, Debug)]
pub struct ModPlan {
    pub name: NameId,
    pub file: u32,
    pub unit: u32,
    pub parent: u32,
    pub body: Body,
    pub no_implicit_prelude: bool,
}

pub struct Loaded {
    pub names: Interner,
    pub files: Vec<SourceFile>,
    pub plans: Vec<ModPlan>,
    /// `(unit, mod item node)` of a parent to the module it declares.
    pub plan_of: FxMap<u64, u32>,
    /// `(parent module, name)` to child modules, for visibility paths.
    pub children: FxMap<(u32, NameId), u32>,
    pub no_std: bool,
    /// `#![no_core]`: the crate has no library, preludes or builtin
    /// macros (source cores).
    pub no_core: bool,
    /// Whether the crate root enables `cfg_target_has_atomic`.
    pub atomic_feature: bool,
    /// Whether the crate root enables
    /// `cfg_target_has_reliable_f16_f128`.
    pub reliable_floats_feature: bool,
    /// The crate's edition.
    pub edition: crate::edition::Edition,
    /// What loading the modules of generated syntax resumes from.
    pub resume: LoadResume,
}

/// Where a module's `mod name;` children are found.
#[derive(Clone, Debug, Default)]
pub struct ModDir {
    pub dir: PathBuf,
    /// `Some(name)` for a non-`mod.rs` file: children live in `dir/name`.
    pub relative: Option<String>,
}

/// The loader state that loading generated modules resumes.
#[derive(Debug, Default)]
pub struct LoadResume {
    identities: FxMap<PathBuf, u32>,
    units: u32,
    /// Per module plan.
    pub dirs: Vec<ModDir>,
    /// The requested path of each file, by file ID.
    pub paths: Vec<PathBuf>,
}

/// Where generated syntax declares modules: the receiving module and unit,
/// and the directory its `mod name;` items resolve against.
pub struct GeneratedAt {
    pub module: u32,
    pub file: u32,
    pub unit: u32,
    pub dir: ModDir,
    pub in_block: bool,
}

/// The collection state loading generated modules extends.
pub struct LoadParts<'a> {
    pub names: &'a mut Interner,
    pub files: &'a mut Vec<SourceFile>,
    pub plans: &'a mut Vec<ModPlan>,
    pub plan_of: &'a mut FxMap<u64, u32>,
    pub children: &'a mut FxMap<(u32, NameId), u32>,
    pub resume: &'a mut LoadResume,
}

/// Plans the modules that the generated syntax `root` declares and loads
/// their files (and their files' modules) through `provider`, as loading
/// does for source modules. Module names and the parse names of loaded
/// files are left for collection to intern in walk order.
pub fn load_generated(
    parts: LoadParts<'_>,
    provider: &mut dyn SourceProvider,
    config: &Config,
    at: GeneratedAt,
    root: NodeId,
    ext: crate::configuration::Ext<'_>,
) -> Result<(), NameError> {
    let resume = parts.resume;
    let mut active = vec![0; parts.files.len()];
    active[at.file as usize] = 1;
    let mut loader = Loader {
        provider,
        names: std::mem::take(parts.names),
        files: std::mem::take(parts.files),
        identities: std::mem::take(&mut resume.identities),
        plans: std::mem::take(parts.plans),
        plan_of: std::mem::take(parts.plan_of),
        children: std::mem::take(parts.children),
        units: resume.units,
        active,
        config: std::borrow::Cow::Borrowed(config),
        dirs: std::mem::take(&mut resume.dirs),
        paths: std::mem::take(&mut resume.paths),
        defer_names: true,
        generated: Some((at.file, ext)),
        expanding: true,
        owners: Vec::new(),
    };
    let ctx = Ctx {
        module: at.module,
        file: at.file,
        unit: at.unit,
        dir: at.dir.dir,
        relative: at.dir.relative,
        in_block: at.in_block,
    };
    let result = loader.walk_from(ctx, root);
    *parts.names = loader.names;
    *parts.files = loader.files;
    *parts.plans = loader.plans;
    *parts.plan_of = loader.plan_of;
    *parts.children = loader.children;
    resume.identities = loader.identities;
    resume.units = loader.units;
    resume.dirs = loader.dirs;
    resume.paths = loader.paths;
    result
}

/// Loads a whole-graph guest crate's root file and module tree after the
/// loaded crates, and returns its root module plan. Its module names and
/// parse names are left for collection, as for generated modules.
pub fn load_guest(
    parts: LoadParts<'_>,
    provider: &mut dyn SourceProvider,
    config: &Config,
    root: RootSource,
) -> Result<u32, NameError> {
    let resume = parts.resume;
    let active = vec![0; parts.files.len()];
    let mut loader = Loader {
        provider,
        names: std::mem::take(parts.names),
        files: std::mem::take(parts.files),
        identities: std::mem::take(&mut resume.identities),
        plans: std::mem::take(parts.plans),
        plan_of: std::mem::take(parts.plan_of),
        children: std::mem::take(parts.children),
        units: resume.units,
        active,
        config: std::borrow::Cow::Borrowed(config),
        dirs: std::mem::take(&mut resume.dirs),
        paths: std::mem::take(&mut resume.paths),
        defer_names: true,
        generated: None,
        expanding: true,
        owners: Vec::new(),
    };
    let result = loader.guest_root(root);
    *parts.names = loader.names;
    *parts.files = loader.files;
    *parts.plans = loader.plans;
    *parts.plan_of = loader.plan_of;
    *parts.children = loader.children;
    resume.identities = loader.identities;
    resume.units = loader.units;
    resume.dirs = loader.dirs;
    resume.paths = loader.paths;
    result
}

#[derive(Clone)]
struct Ctx {
    module: u32,
    file: u32,
    unit: u32,
    dir: PathBuf,
    /// `Some(name)` in a non-`mod.rs` file: children live in `dir/name`.
    relative: Option<String>,
    in_block: bool,
}

/// A step of the loading traversal: a node to visit, the end of a file
/// inclusion, which leaves the inclusion path, or the end of the innermost
/// of [`Loader::owners`].
enum Step {
    Node(NodeId, u32),
    Leave(u32),
    LeaveOwner,
}

struct Loader<'p> {
    provider: &'p mut dyn SourceProvider,
    names: Interner,
    files: Vec<SourceFile>,
    identities: FxMap<PathBuf, u32>,
    plans: Vec<ModPlan>,
    plan_of: FxMap<u64, u32>,
    children: FxMap<(u32, NameId), u32>,
    /// The number of file inclusions (units) so far.
    units: u32,
    /// Per file: how many inclusions of it are on the current inclusion
    /// path, so a circular inclusion is found in constant time.
    active: Vec<u32>,
    config: std::borrow::Cow<'p, Config>,
    /// Per plan: where its `mod name;` children are found.
    dirs: Vec<ModDir>,
    /// Per file: the requested path.
    paths: Vec<PathBuf>,
    /// Loading for generated syntax: collection interns names.
    defer_names: bool,
    /// The generated unit and the opaque fragments its attributes'
    /// predicates may read (substitutions such as a `meta` fragment in
    /// `#[cfg(all($m, ..))] mod name;`).
    generated: Option<(u32, crate::configuration::Ext<'p>)>,
    /// Loading for expansion, whose collection removes an item an
    /// attribute macro applies to.
    expanding: bool,
    /// While expanding: the attributed syntax around the current node, `mod`
    /// items aside, and whether an attribute macro takes it or something
    /// around it, once a module in it asked.
    owners: Vec<(NodeId, Option<bool>)>,
}

/// What the inner attributes of a crate's root say of the crate.
#[derive(Default)]
pub struct RootHead {
    /// Its own `#![cfg]` removes it.
    pub removed: bool,
    pub no_std: bool,
    pub no_core: bool,
    /// rustc's `no_std` injection then names no `compiler_builtins` crate.
    pub compiler_builtins: bool,
}

impl RootHead {
    /// Reads the head of root `text`, not its items; `None` for one with an
    /// error, which loading the root reports.
    pub fn read(text: &str, config: &Config) -> Option<RootHead> {
        let mut ast = syntax::parse_crate_head(text, config.edition).ok()?;
        let mut config = std::borrow::Cow::Borrowed(config);
        authorize_predicates(&mut config, &ast, text).ok()?;
        let configured = syntax::config::configure(&mut ast, text, &config).ok()?;
        if walk::active(&ast, &configured, ast.root()).is_none() {
            return Some(RootHead {
                removed: true,
                ..RootHead::default()
            });
        }
        let attrs = walk::effective_attrs(&ast, text, &config, ast.root()).ok()?;
        let has = |word| walk::has_word_attr(&ast, text, &attrs, word);
        Some(RootHead {
            removed: false,
            no_std: has("no_std"),
            no_core: has("no_core"),
            compiler_builtins: has("compiler_builtins"),
        })
    }
}

/// Lets `config` answer the predicates that the features of crate root `ast`
/// authorize, everywhere in the crate.
fn authorize_predicates(
    config: &mut std::borrow::Cow<'_, Config>,
    ast: &syntax::Ast,
    text: &str,
) -> Result<(), crate::diagnostics::SourceError> {
    if !config.gate_cfgs {
        return Ok(());
    }
    let attrs = walk::effective_attrs(ast, text, config, ast.root())?;
    let enables = |feature| walk::lists_word(ast, text, &attrs, "feature", feature);
    let (atomic, floats) = (
        enables("cfg_target_has_atomic"),
        enables("cfg_target_has_reliable_f16_f128"),
    );
    if (atomic, floats) != (config.atomic_feature, config.reliable_floats_feature) {
        let config = config.to_mut();
        config.atomic_feature = atomic;
        config.reliable_floats_feature = floats;
    }
    Ok(())
}

/// Loads the crate of `root`, whose text is its own up to byte `own` and
/// has appended items after it. `expanding`: loading for expansion.
pub fn load(
    root: RootSource,
    own: Option<usize>,
    provider: &mut dyn SourceProvider,
    config: &Config,
    expanding: bool,
) -> Result<Loaded, NameError> {
    let mut loader = Loader {
        provider,
        names: Interner::new(),
        files: Vec::new(),
        identities: FxMap::default(),
        plans: Vec::new(),
        plan_of: FxMap::default(),
        children: FxMap::default(),
        units: 1,
        active: Vec::new(),
        config: std::borrow::Cow::Owned(config.clone()),
        dirs: Vec::new(),
        paths: vec![PathBuf::new()],
        defer_names: false,
        generated: None,
        expanding,
        owners: Vec::new(),
    };
    let krate = loader.names.intern("crate");
    loader.parse_file(root.text, own)?;
    if let Some(identity) = &root.identity {
        loader.identities.insert(identity.clone(), 0);
    }
    let root_attrs = loader.root_attrs(0)?;
    let no_std = walk::has_word_attr(
        &loader.files[0].ast,
        &loader.files[0].text,
        &root_attrs,
        "no_std",
    );
    let no_implicit_prelude = walk::has_word_attr(
        &loader.files[0].ast,
        &loader.files[0].text,
        &root_attrs,
        "no_implicit_prelude",
    );
    let no_core = walk::has_word_attr(
        &loader.files[0].ast,
        &loader.files[0].text,
        &root_attrs,
        "no_core",
    );
    let feature = walk::lists_word(
        &loader.files[0].ast,
        &loader.files[0].text,
        &root_attrs,
        "feature",
        "no_core",
    );
    (config.source_gate)
        .check(no_core, no_std, feature)
        .map_err(|message| NameError::new(0, 0, message))?;
    if no_core {
        loader.config.to_mut().no_prelude = true;
    }
    loader.plans.push(ModPlan {
        name: krate,
        file: 0,
        unit: 0,
        parent: NONE,
        body: Body::FileRoot,
        no_implicit_prelude,
    });
    loader.active[0] = 1;
    let dir = root
        .path
        .parent()
        .map_or_else(PathBuf::new, Path::to_path_buf);
    loader.dirs.push(ModDir {
        dir: dir.clone(),
        relative: None,
    });
    let ctx = Ctx {
        module: 0,
        file: 0,
        unit: 0,
        dir,
        relative: None,
        in_block: false,
    };
    loader.walk_file(ctx)?;
    let resume = LoadResume {
        identities: loader.identities,
        units: loader.units,
        dirs: loader.dirs,
        paths: loader.paths,
    };
    Ok(Loaded {
        names: loader.names,
        files: loader.files,
        plans: loader.plans,
        plan_of: loader.plan_of,
        children: loader.children,
        no_std,
        no_core,
        atomic_feature: loader.config.atomic_feature,
        reliable_floats_feature: loader.config.reliable_floats_feature,
        edition: config.edition,
        resume,
    })
}

/// The root item list of a file, or `None` when an inner `cfg` disabled
/// the whole file.
pub fn root_items(file: &SourceFile) -> Option<NodeId> {
    let root = file.ast.root();
    walk::active(&file.ast, &file.configured, root)
}

impl Loader<'_> {
    /// Plans a guest root module for `root` and walks its module tree.
    fn guest_root(&mut self, root: RootSource) -> Result<u32, NameError> {
        let file = self.parse_file(root.text, None)?;
        if let Some(identity) = &root.identity {
            self.identities.insert(identity.clone(), file);
        }
        self.paths.resize(file as usize, PathBuf::new());
        self.paths.push(root.path.clone());
        let attrs = self.root_attrs(file)?;
        let source = &self.files[file as usize];
        let no_implicit_prelude =
            walk::has_word_attr(&source.ast, &source.text, &attrs, "no_implicit_prelude");
        let unit = self.units;
        self.units += 1;
        let plan = self.plans.len() as u32;
        self.plans.push(ModPlan {
            name: NameId(0),
            file,
            unit,
            parent: NONE,
            body: Body::FileRoot,
            no_implicit_prelude,
        });
        let dir = root
            .path
            .parent()
            .map_or_else(PathBuf::new, Path::to_path_buf);
        self.dirs.resize(plan as usize, ModDir::default());
        self.dirs.push(ModDir {
            dir: dir.clone(),
            relative: None,
        });
        self.active[file as usize] = 1;
        let ctx = Ctx {
            module: plan,
            file,
            unit,
            dir,
            relative: None,
            in_block: false,
        };
        self.walk_file(ctx)?;
        Ok(plan)
    }

    /// Parses and configures a new file, with items appended to it at byte
    /// `own`, and interns its parse names.
    fn parse_file(&mut self, text: String, own: Option<usize>) -> Result<u32, NameError> {
        let id = self.files.len() as u32;
        let own = own.unwrap_or(text.len());
        let (edition, skip_docs) = (self.config.edition, self.config.skip_docs);
        let mut ast =
            syntax::parse_crate_appended(&text, own, edition, skip_docs).map_err(|error| {
                let error: crate::diagnostics::SourceError = error.into();
                NameError::new(id, error.offset, error.message)
            })?;
        if !self.defer_names {
            intern_parse_names(&mut self.names, &ast, &text);
        }
        if id == 0 {
            authorize_predicates(&mut self.config, &ast, &text)
                .map_err(|error| NameError::new(id, error.offset, error.message))?;
        }
        let configured = syntax::config::configure(&mut ast, &text, &self.config)
            .map_err(|error| NameError::new(id, error.offset, error.message))?;
        self.files.push(SourceFile {
            text,
            ast,
            configured,
        });
        self.active.push(0);
        Ok(id)
    }

    fn root_attrs(&self, file: u32) -> Result<Vec<crate::configuration::AttrEffect>, NameError> {
        let source = &self.files[file as usize];
        walk::effective_attrs(&source.ast, &source.text, &self.config, source.ast.root())
            .map_err(|error| NameError::new(file, error.offset, error.message))
    }

    /// Walks a file inclusion's items depth-first.
    fn walk_file(&mut self, ctx: Ctx) -> Result<(), NameError> {
        let file = &self.files[ctx.file as usize];
        let Some(root) = root_items(file) else {
            return Ok(());
        };
        self.walk_from(ctx, root)
    }

    /// Walks the items under `root` depth-first.
    fn walk_from(&mut self, ctx: Ctx, root: NodeId) -> Result<(), NameError> {
        let mut contexts = vec![ctx];
        let mut stack = vec![Step::Node(root, 0)];
        let mut scratch = Vec::new();
        while let Some(step) = stack.pop() {
            let (node, at) = match step {
                Step::Node(node, at) => (node, at),
                Step::Leave(file) => {
                    self.active[file as usize] -= 1;
                    continue;
                }
                Step::LeaveOwner => {
                    self.owners.pop();
                    continue;
                }
            };
            let file_id = contexts[at as usize].file;
            let source = &self.files[file_id as usize];
            let ast = &source.ast;
            let mut attributed = None;
            let mut owned = node;
            if let Kind::Attributed { .. } = ast.node(node).kind {
                let Some(inner) = walk::active(ast, &source.configured, node) else {
                    continue;
                };
                attributed = Some(node);
                owned = inner;
            }
            let mut next = at;
            match ast.node(owned).kind {
                Kind::Item(id) if matches!(ast.item(id).kind, ItemKind::Module { .. }) => {
                    let Some(child) = self.module_item(&contexts, at, owned, attributed)? else {
                        continue;
                    };
                    match child {
                        Child::Inline(ctx) => {
                            contexts.push(ctx);
                            next = contexts.len() as u32 - 1;
                        }
                        Child::File(ctx) => {
                            let file = &self.files[ctx.file as usize];
                            let Some(root) = root_items(file) else {
                                continue;
                            };
                            self.active[ctx.file as usize] += 1;
                            stack.push(Step::Leave(ctx.file));
                            contexts.push(ctx);
                            stack.push(Step::Node(root, contexts.len() as u32 - 1));
                            continue;
                        }
                    }
                }
                Kind::Block { .. } if !contexts[at as usize].in_block => {
                    let mut ctx = contexts[at as usize].clone();
                    ctx.in_block = true;
                    contexts.push(ctx);
                    next = contexts.len() as u32 - 1;
                }
                _ => {}
            }
            if let Some(attributed) = attributed
                && self.expanding
                && next == at
            {
                self.owners.push((attributed, None));
                stack.push(Step::LeaveOwner);
            }
            let source = &self.files[file_id as usize];
            scratch.clear();
            walk::children(&source.ast, owned, &mut scratch);
            stack.extend(scratch.iter().rev().map(|&child| Step::Node(child, next)));
        }
        Ok(())
    }

    /// The configured attributes of `node` in file `file`.
    fn attrs_of(
        &self,
        file: u32,
        node: NodeId,
    ) -> Result<Vec<crate::configuration::AttrEffect>, NameError> {
        let source = &self.files[file as usize];
        let ast = &source.ast;
        let ext = match self.generated {
            Some((generated, ext)) if generated == file => {
                // A fresh copy, whose unit borrows this file's syntax (a
                // pattern's binding keeps the generated unit's lifetime).
                let mut ext: crate::configuration::Ext<'_> = ext;
                if let Some(captured) = &mut ext.captured {
                    captured.unit = Some(ast);
                }
                Some(ext)
            }
            _ => None,
        };
        walk::effective_attrs_with(ast, &source.text, &self.config, node, ext)
            .map_err(|error| NameError::new(file, error.offset, error.message))
    }

    /// Whether collection removes one of the owners around a module in file
    /// `file`, and the module with it. The owners not asked yet are of that
    /// file: a file's own module asked for those around it.
    fn in_removed(&mut self, file: u32) -> Result<bool, NameError> {
        let mut removed = false;
        let mut at = self.owners.len();
        while at > 0 && !removed {
            let (node, known) = self.owners[at - 1];
            if let Some(known) = known {
                removed = known;
                break;
            }
            let attrs = self.attrs_of(file, node)?;
            let source = &self.files[file as usize];
            let (forest, no_prelude) = (source.ast.attr_forest(), self.config.no_prelude);
            removed = crate::expand::attrs::has_candidate(forest, &source.text, &attrs, no_prelude);
            at -= 1;
        }
        for (_, known) in &mut self.owners[at..] {
            *known = Some(removed);
        }
        Ok(removed)
    }

    /// Declares the module of one `mod` item and returns the context of
    /// its body.
    fn module_item(
        &mut self,
        contexts: &[Ctx],
        at: u32,
        item_node: NodeId,
        attributed: Option<NodeId>,
    ) -> Result<Option<Child>, NameError> {
        let ctx = &contexts[at as usize];
        let file_id = ctx.file;
        if !self.owners.is_empty() && self.in_removed(file_id)? {
            return Ok(None);
        }
        let source = &self.files[file_id as usize];
        let ast = &source.ast;
        let Kind::Item(item_id) = ast.node(item_node).kind else {
            unreachable!("a module item");
        };
        let item = *ast.item(item_id);
        let ItemKind::Module { items } = item.kind else {
            unreachable!("a module item");
        };
        let name_span = item.name.get().expect("a module has a name");
        let spelling = &source.text[name_span.lo as usize..name_span.hi as usize];
        let attrs = match attributed {
            Some(node) => self.attrs_of(file_id, node)?,
            None => Vec::new(),
        };
        // Collection removes an attribute macro's item, and its output
        // declares what replaces it: a module planned for it would never
        // exist and misnumber every module after it.
        let forest = ast.attr_forest();
        let no_prelude = self.config.no_prelude;
        if self.expanding
            && crate::expand::attrs::has_candidate(forest, &source.text, &attrs, no_prelude)
        {
            return Ok(None);
        }
        let path_attr = walk::path_attr(ast, &source.text, &attrs);
        let mut no_implicit_prelude =
            walk::has_word_attr(ast, &source.text, &attrs, "no_implicit_prelude");
        let spelling = spelling.to_owned();
        let name = if self.defer_names {
            NameId(0)
        } else {
            self.names.intern_ident(&spelling)
        };
        let plain = spelling.strip_prefix("r#").unwrap_or(&spelling).to_owned();
        let module = self.plans.len() as u32;
        self.plan_of
            .insert(super::node_key(ctx.unit, item_node.index()), module);
        if !self.defer_names {
            self.children.entry((ctx.module, name)).or_insert(module);
        }
        let parent_plan = self.plans[ctx.module as usize];
        no_implicit_prelude |= parent_plan.no_implicit_prelude;
        if let PathAttr::Invalid(offset) = path_attr {
            return Err(NameError::new(
                file_id,
                offset,
                "path attribute requires a string literal",
            ));
        }
        if let Some(_items) = items {
            // An inline module's `#[path]` names its directory and owns
            // it like a `mod.rs` file, even inside a block or a
            // non-`mod.rs` file. Without one, the module keeps the
            // block's ownership and moves the relative offset into the
            // directory.
            let (dir, relative, in_block) = match &path_attr {
                PathAttr::Value(path) => (ctx.dir.join(path), None, false),
                _ => {
                    let mut dir = ctx.dir.clone();
                    if let Some(relative) = &ctx.relative {
                        dir.push(relative);
                    }
                    dir.push(&plain);
                    (dir, None, ctx.in_block)
                }
            };
            self.plans.push(ModPlan {
                name,
                file: file_id,
                unit: ctx.unit,
                parent: ctx.module,
                body: Body::Inline(item_node.index()),
                no_implicit_prelude,
            });
            self.dirs.push(ModDir {
                dir: dir.clone(),
                relative: relative.clone(),
            });
            return Ok(Some(Child::Inline(Ctx {
                module,
                file: file_id,
                unit: ctx.unit,
                dir,
                relative,
                in_block,
            })));
        }
        let error = |message: &'static str| NameError::new(file_id, name_span.lo, message);
        let (file_path, relative) = match path_attr {
            PathAttr::Invalid(_) => unreachable!("diagnosed above"),
            PathAttr::Value(path) => (ctx.dir.join(path), None),
            PathAttr::None => {
                if !plain.is_ascii() {
                    return Err(error("non-ASCII file module requires #[path]"));
                }
                if ctx.in_block {
                    return Err(error("file module in a block requires #[path]"));
                }
                let mut base = ctx.dir.clone();
                if let Some(relative) = &ctx.relative {
                    base.push(relative);
                }
                let default = base.join(format!("{plain}.rs"));
                let secondary = base.join(&plain).join("mod.rs");
                match (
                    self.provider.exists(&default),
                    self.provider.exists(&secondary),
                ) {
                    (true, false) => (default, Some(plain.clone())),
                    (false, true) => (secondary, None),
                    (true, true) => return Err(error("module has both name.rs and name/mod.rs")),
                    (false, false) => return Err(error("module source file not found")),
                }
            }
        };
        let provided = match self.provider.load(&file_path) {
            Ok(provided) => provided,
            Err(_) => return Err(error("module source file not found")),
        };
        // A file already on the inclusion path is circular.
        if let Some(&file) = self.identities.get(&provided.identity)
            && self.active[file as usize] > 0
        {
            return Err(error("circular module file inclusion"));
        }
        let file = match self.identities.get(&provided.identity) {
            Some(&file) => file,
            None => {
                let text = crate::source::normalize(provided.bytes)
                    .map_err(|_| error("module source file is not UTF-8"))?;
                let file = self.parse_file(text, None)?;
                self.identities.insert(provided.identity.clone(), file);
                self.paths.resize(self.files.len() - 1, PathBuf::new());
                self.paths.push(file_path.clone());
                file
            }
        };
        let file_attrs = self.root_attrs(file)?;
        let source = &self.files[file as usize];
        no_implicit_prelude |= walk::has_word_attr(
            &source.ast,
            &source.text,
            &file_attrs,
            "no_implicit_prelude",
        );
        let unit = self.units;
        self.units += 1;
        self.plans.push(ModPlan {
            name,
            file,
            unit,
            parent: ctx.module,
            body: Body::FileRoot,
            no_implicit_prelude,
        });
        let dir = file_path
            .parent()
            .map_or_else(PathBuf::new, Path::to_path_buf);
        self.dirs.push(ModDir {
            dir: dir.clone(),
            relative: relative.clone(),
        });
        Ok(Some(Child::File(Ctx {
            module,
            file,
            unit,
            dir,
            relative,
            in_block: false,
        })))
    }
}

enum Child {
    Inline(Ctx),
    File(Ctx),
}

/// Interns a file's path, lifetime and binding names in source order,
/// including syntax that configuration later disables. Names are
/// leaves, so node order is source order.
pub(crate) fn intern_parse_names(names: &mut Interner, ast: &Ast, text: &str) {
    for node in ast.nodes() {
        if let Some(name) = parse_name(node) {
            names.intern_ident(&text[name.range()]);
        }
    }
}

/// The path, lifetime or binding name `node` spells.
pub(crate) fn parse_name(node: &crate::syntax::Node) -> Option<Span> {
    match node.kind {
        Kind::Name => Some(node.span),
        Kind::Binding { name, .. } => Some(name),
        Kind::Receiver { lifetime, .. } if lifetime.lo < lifetime.hi => Some(lifetime),
        _ => None,
    }
}
