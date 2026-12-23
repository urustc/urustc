//! Modules that `use` leaves name, resolved on demand while expanding
//! (PA32).
//!
//! Imports resolve after expansion, but a macro path may pass through an
//! imported module (stdarch's `ptr::addr_of_mut!(..)` under `use
//! crate::{.., ptr};`). Such a segment looks for a single `use` leaf of
//! its name in the scopes up to the module (only the scope itself for a
//! later segment), then for a glob whose module binds the name. The
//! first segments of a scope's globs may themselves need its other globs
//! (libc's `mod new`, whose `use linux::pidfd::*` leaves name modules no
//! expansion made yet), so one search answers each question once
//! ([`ModuleSearch`]).

use super::{ExpandError, NONE, Session, order};
use crate::lexer::Span;
use crate::names::intern::NameId;
use crate::names::{self, FxMap, Ns};
use crate::syntax::NodeId;

/// One search for a module that `use` leaves name, with the searches it
/// starts for the segments of those leaves.
#[derive(Default)]
pub(super) struct ModuleSearch {
    /// By scope, name and user, the module found, or [`None`] while the
    /// question is open and once nothing answers it.
    found: FxMap<(u32, NameId, u32), Option<(u32, u32)>>,
    depth: u32,
    /// An open or unanswered question was asked again.
    cut: bool,
    /// A question was answered.
    gained: bool,
}

impl Session<'_> {
    /// The members scope and module (`NONE` for a library module) that
    /// `name` names as a module through the `use` leaves of `scope` (and
    /// its enclosing scopes up to the module when `lexical`) module
    /// `user` can see.
    pub(super) fn imported_module(
        &mut self,
        (mut scope, lexical): (u32, bool),
        name: NameId,
        user: u32,
        blocked: &mut bool,
    ) -> Option<(u32, u32)> {
        loop {
            if let Some(found) = self.scope_module(scope, name, user, blocked) {
                return Some(found);
            }
            let s = self.c.krate.scopes[scope as usize];
            if !lexical || s.kind == names::ScopeKind::Module || s.parent == NONE {
                return None;
            }
            scope = s.parent;
        }
    }

    /// [`Session::imported_module`] in `scope` itself.
    fn scope_module(
        &mut self,
        scope: u32,
        name: NameId,
        user: u32,
        blocked: &mut bool,
    ) -> Option<(u32, u32)> {
        if let Some(binding) = self.c.krate.binding(scope, Ns::Type, name) {
            let def = self.c.krate.defs[binding.def as usize];
            if !matches!(
                def.kind,
                names::DefKind::Module | names::DefKind::ExternCrate
            ) || def.members == NONE
                || !self.c.krate.accessible(binding.access, user)
            {
                return None;
            }
            let members = &self.c.krate.scopes[def.members as usize];
            return Some(match members.kind {
                names::ScopeKind::Library => (def.members, NONE),
                _ => (def.members, members.module),
            });
        }
        let state = self.state();
        let single = state.single_import_head(scope, name);
        let glob = state.glob_import_head(scope);
        if single == NONE && glob == NONE {
            return None;
        }
        let question = (scope, name, user);
        let search = &mut self.module_search;
        if search.depth == 0 {
            search.found.clear();
        } else if let Some(&found) = search.found.get(&question) {
            search.cut |= found.is_none();
            return found;
        }
        loop {
            let search = &mut self.module_search;
            search.found.insert(question, None);
            if search.depth == 0 {
                (search.cut, search.gained) = (false, false);
            }
            search.depth += 1;
            let found = self.leaf_module(question, (single, glob), blocked);
            let search = &mut self.module_search;
            search.depth -= 1;
            if found.is_some() {
                search.found.insert(question, found);
                search.gained = true;
                return found;
            }
            // A question asked while it was open may have an answer now.
            if search.depth != 0 || !search.cut || !search.gained {
                return None;
            }
            search.found.retain(|_, found| found.is_some());
        }
    }

    /// The module the `use` leaves of a scope name: the single leaves of
    /// the name from `single` on, then the globs from `glob` on.
    fn leaf_module(
        &mut self,
        (scope, name, user): (u32, NameId, u32),
        (single, glob): (u32, u32),
        blocked: &mut bool,
    ) -> Option<(u32, u32)> {
        let mut at = single;
        while at != NONE {
            let id = at;
            at = self.state().import_next[id as usize];
            if self.importing.contains(&id) || !self.imports_for(id, user) {
                continue;
            }
            self.importing.push(id);
            let found = self.import_module(id, blocked);
            self.importing.pop();
            if let Some((members, module)) = found {
                return Some((members, module));
            }
        }
        let mut at = glob;
        while at != NONE {
            let id = at;
            at = self.state().import_next[id as usize];
            if id == self.c.krate.prelude_import
                || self.importing.contains(&id)
                || !self.imports_for(id, user)
            {
                continue;
            }
            self.importing.push(id);
            let source = self.import_module(id, blocked);
            let found = match source {
                Some((source, _)) if source != scope => {
                    let importer = self.c.krate.imports[id as usize].module;
                    self.scope_module(source, name, importer, blocked)
                }
                _ => None,
            };
            self.importing.pop();
            if found.is_some() {
                return found;
            }
        }
        None
    }

    /// The module the whole path of `use` leaf `id` names
    /// ([`Self::path_module`]), kept once found directly.
    pub(super) fn import_module(&mut self, id: u32, blocked: &mut bool) -> Option<(u32, u32)> {
        if self.import_modules_at != self.c.krate.rebound {
            self.import_modules.clear();
            self.import_modules_at = self.c.krate.rebound;
        }
        if let Some(&found) = self.import_modules.get(&id) {
            return Some(found);
        }
        let import = self.c.krate.imports[id as usize];
        let segments = self.import_segments(id);
        let found =
            self.path_module(import.file, import.module, import.scope, &segments, blocked)?;
        if self.direct {
            self.import_modules.insert(id, found);
        }
        Some(found)
    }

    /// Resolves every import of the expanded crate, in the order the view
    /// numbers them when the crate is only listed.
    pub(super) fn resolve_imports(&mut self) -> Result<(), ExpandError> {
        let (k, state) = self.parts();
        let listed = match state.config.lists_definitions {
            true => order::order(k, state),
            false => None,
        };
        let resolved = match listed {
            Some(order) => names::imports::resolve_imports_in(k, order.all(order::IMPORTS)),
            None => names::imports::resolve_imports(k),
        };
        resolved.map_err(|e| self.name_error(e))
    }

    /// The path segments of `use` leaf `id`.
    pub(super) fn import_segments(&self, id: u32) -> Vec<(Span, bool)> {
        let k = &self.c.krate;
        let import = &k.imports[id as usize];
        let ast = &k.files[import.file as usize].ast;
        k.import_segs[import.segs.0 as usize..(import.segs.0 + import.segs.1) as usize]
            .iter()
            .map(|&node| (ast.node(NodeId::from_index(node)).span, false))
            .collect()
    }

    /// The scope and module the module path `segments` names from
    /// `module` (and lexical scope `scope` for its first segment): an
    /// imported crate's module is a library scope without a module
    /// ([`NONE`], PA31), which an imported macro's `$crate` names too.
    fn path_module(
        &mut self,
        file: u32,
        module: u32,
        scope: u32,
        segments: &[(Span, bool)],
        blocked: &mut bool,
    ) -> Option<(u32, u32)> {
        self.rooted_path_module(file, (module, scope), false, segments, blocked)
    }

    /// [`Self::path_module`] of a path that is `absolute` (`::`-rooted):
    /// its first segment names a crate of the extern prelude of
    /// `module`'s crate, as for any other `::name` path. One of edition
    /// 2015 is a `crate::` path instead (PA41), whose first segment also
    /// names what [`names::Crate::root_fallback`] adds to the root; so is
    /// one without a module.
    pub(super) fn rooted_path_module(
        &mut self,
        file: u32,
        (module, scope): (u32, u32),
        absolute: bool,
        segments: &[(Span, bool)],
        blocked: &mut bool,
    ) -> Option<(u32, u32)> {
        let rooted =
            absolute && (segments.first()).is_none_or(|&(span, _)| self.c.legacy_at(file, span.lo));
        let mut target = match rooted {
            true => self.c.krate.crate_root(module),
            false => module,
        };
        let mut library = NONE;
        // Whether each segment is a path word or names its module through
        // a binding of the first scope searched.
        let mut direct = !absolute;
        for (i, &(span, _)) in (usize::from(rooted)..).zip(segments) {
            let is_dollar =
                i == 0 && &self.c.krate.files[file as usize].text[span.range()] == "$crate";
            let dollar = if is_dollar {
                self.state().dollar_crate(file, span.lo)
            } else {
                None
            };
            let text = &self.c.krate.files[file as usize].text[span.range()];
            (target, library) = match (i, text) {
                (0, _) if absolute => {
                    let name = self.c.krate.names.intern_ident(text);
                    let def = self.c.krate.extern_crate_binding(module, name)?.def;
                    let d = self.c.krate.defs[def as usize];
                    if !matches!(d.kind, names::DefKind::Module | names::DefKind::ExternCrate)
                        || d.members == NONE
                    {
                        return None;
                    }
                    let members = &self.c.krate.scopes[d.members as usize];
                    match members.kind {
                        names::ScopeKind::Library => (NONE, d.members),
                        _ => (members.module, NONE),
                    }
                }
                (0, "$crate") if let Some(c) = dollar => {
                    let root = self.c.krate.imported.roots[c as usize];
                    (NONE, self.c.krate.defs[root as usize].members)
                }
                // A whole-graph crate's macro names its own crate (PA33).
                (0, "$crate") if !self.c.krate.guests.is_empty() => {
                    let (k, state) = self.parts();
                    (state.dollar_module(k, file, span.lo), NONE)
                }
                (0, "crate" | "$crate") => (self.c.krate.crate_root(module), NONE),
                (0, "self") => (module, NONE),
                (_, "super") => {
                    if target == NONE {
                        return None;
                    }
                    let parent = self.c.krate.modules[target as usize].parent;
                    if parent == NONE {
                        return None;
                    }
                    (parent, NONE)
                }
                _ => {
                    let name = self.c.krate.names.intern_ident(text);
                    let def = if i == 0 {
                        let def = self.c.krate.lexical(scope, Ns::Type, name).map(|b| b.def);
                        let own = self.c.krate.binding(scope, Ns::Type, name).map(|b| b.def);
                        direct &= def.is_some() && own == def;
                        def
                    } else {
                        let from = match target {
                            NONE => library,
                            target => self.c.krate.modules[target as usize].scope,
                        };
                        let mut b = self.c.krate.binding(from, Ns::Type, name).copied();
                        if b.is_none() && rooted && i == 1 {
                            b = self.c.krate.root_fallback(module, file, name);
                        }
                        if b.is_some_and(|b| !self.c.krate.accessible(b.access, module)) {
                            return None;
                        }
                        b.map(|b| b.def)
                    };
                    // A module a `use` leaf names (PA32).
                    if def.is_none() {
                        direct = false;
                        let from = match (i, target) {
                            (0, _) => Some(scope),
                            (_, NONE) => None,
                            (_, target) => Some(self.c.krate.modules[target as usize].scope),
                        };
                        if let Some((members, module)) = from.and_then(|from| {
                            self.imported_module((from, i == 0), name, module, blocked)
                        }) {
                            (target, library) = if module == NONE {
                                (NONE, members)
                            } else {
                                (module, NONE)
                            };
                            continue;
                        }
                    }
                    let Some(def) = def else {
                        if target != NONE && self.module_blocked(target) {
                            *blocked = true;
                        }
                        return None;
                    };
                    let d = self.c.krate.defs[def as usize];
                    if !matches!(d.kind, names::DefKind::Module | names::DefKind::ExternCrate)
                        || d.members == NONE
                    {
                        return None;
                    }
                    let members = &self.c.krate.scopes[d.members as usize];
                    match members.kind {
                        names::ScopeKind::Library => (NONE, d.members),
                        _ => (members.module, NONE),
                    }
                }
            };
        }
        self.direct = direct;
        Some(match target {
            NONE => (library, NONE),
            target => (self.c.krate.modules[target as usize].scope, target),
        })
    }

    /// Whether module `user` can see what `use` leaf `id` names.
    fn imports_for(&self, id: u32, user: u32) -> bool {
        let access = self.c.krate.imports[id as usize].access;
        self.c.krate.accessible(access, user)
    }
}
