//! Lexical lookup shared by import and body resolution: the scope chain
//! with its item and closure barriers, the extern prelude, the standard
//! prelude and the primitive types, plus container members and path
//! starts (`crate`, `self`, `super`, `::`).

use super::intern::NameId;
use super::{Binding, Crate, DefKind, NONE, Ns, Origin, PUBLIC, ScopeKind};

/// How a path's first segment starts.
pub enum PathStart {
    /// `crate`, `self` or `super`: a module of this crate.
    Module(u32),
    SuperEscapes,
    /// `::name`: an extern prelude crate, if one is known.
    External(Option<Binding>),
    /// An ordinary name, looked up lexically.
    Name,
}

/// The outcome of a scope-chain lookup.
pub enum Chain {
    Found(Binding),
    /// The innermost binding is a local, generic or label that a barrier
    /// hides.
    Hidden,
    Missing,
}

/// A synthesized binding of a definition that has no binding of its own
/// at the use (a module path prefix, an ADT's `Self`).
pub fn synthetic(def: u32, name: NameId, ns: Ns) -> Binding {
    Binding {
        scope: NONE,
        name,
        def,
        access: PUBLIC,
        import: NONE,
        ns,
        origin: Origin::Direct,
        ambiguous: false,
        member: false,
    }
}

impl Crate {
    /// Whether the implicit preludes apply in a module: no
    /// `no_implicit_prelude` on it or an ancestor.
    pub fn prelude_enabled(&self, module: u32) -> bool {
        !self.no_core && self.extern_prelude_enabled(module)
    }

    /// Whether the extern prelude applies in a module: no
    /// `no_implicit_prelude` on it or an ancestor. A `no_core` crate keeps
    /// its `--extern` crates (rustc's extern prelude; the reference's
    /// source clients, PA31 `derived-sizing`).
    #[inline]
    pub fn extern_prelude_enabled(&self, module: u32) -> bool {
        module == NONE || !self.modules[module as usize].no_implicit_prelude
    }

    /// Loads the library metadata a type-namespace name may denote: the
    /// crates for `core`/`std` and the trait modules for prelude names.
    /// Loading happens even when a local name shadows them.
    pub fn demand_library(&mut self, scope: u32, name: NameId) {
        let module = self.scopes[scope as usize].module;
        match self.name(name) {
            "core" if !self.no_core => self.ensure_base(),
            "std" if !self.no_std && !self.no_core => self.ensure_base(),
            _ => {
                if self.prelude_module(name).is_some() && self.prelude_enabled(module) {
                    self.prelude_def(name);
                }
            }
        }
    }

    /// The builtin macro prelude's definition of `name` in an expanded
    /// crate: a bang builtin, or the `test` attribute macro, whose
    /// definition is created on this first demand.
    pub fn prelude_macro(&mut self, name: NameId) -> Option<u32> {
        let builtins = 1..=self.builtin_macros;
        if let Some(def) = builtins
            .into_iter()
            .find(|&def| self.defs[def as usize].name == name)
        {
            return Some(def);
        }
        if self.builtin_macros != 0 && self.name(name) == "option_env" {
            return Some(self.ensure_option_env());
        }
        if self.builtin_macros == 0 || self.name(name) != "test" {
            return None;
        }
        if self.test_macro == NONE {
            self.test_macro = self.new_def(
                Ns::Macro,
                DefKind::BuiltinMacro,
                name,
                0,
                PUBLIC,
                None,
                NONE,
            );
        }
        Some(self.test_macro)
    }

    /// What the first segment `name` of a crate-relative path in `module`
    /// of unit `unit` names when its crate root has no such member
    /// (edition 2015's import paths and `::name`, PA41). A 2015 macro's
    /// path in a crate of edition 2018 or later also sees its extern
    /// prelude (rustc's `ModuleAndExternPrelude`). In a 2015 crate it is
    /// the crate rustc injects as a root member (`extern crate std;`, or
    /// `core` under `no_std`): a single crate's library, which a whole
    /// graph's crates and source clients declare as text instead.
    pub fn root_fallback(&mut self, module: u32, unit: u32, name: NameId) -> Option<Binding> {
        if self.edition_of(unit) >= crate::edition::Edition::E2018 {
            return self.extern_crate_binding(module, name);
        }
        let injected = match (self.no_core, self.no_std) {
            (true, _) => return None,
            (false, true) => "core",
            (false, false) => "std",
        };
        let single = self.guests.is_empty() && self.modules[module as usize].krate == 0;
        if !single || self.name(name) != injected {
            return None;
        }
        self.extern_crate_binding(module, name)
    }

    /// An extern prelude crate named `name`, as seen from `scope`.
    pub fn extern_prelude_binding(&mut self, scope: u32, name: NameId) -> Option<Binding> {
        let module = self.scopes[scope as usize].module;
        if !self.extern_prelude_enabled(module) {
            return None;
        }
        self.extern_crate_binding(module, name)
    }

    /// The root module of the procedural macro crate that is the extern
    /// crate `name` of `module`'s crate (PA38).
    pub fn procedural_root(&self, module: u32, name: NameId) -> Option<u32> {
        if self.procedural_externs.is_empty() {
            return None;
        }
        let krate = self.modules.get(module as usize).map_or(0, |m| m.krate);
        let externs = &self.procedural_externs;
        let root = externs.get(&(krate, name));
        root.or_else(|| externs.get(&(NONE, name))).copied()
    }

    /// An extern prelude crate of `module`'s crate, ignoring
    /// `no_implicit_prelude` (`::name`).
    pub fn extern_crate_binding(&mut self, module: u32, name: NameId) -> Option<Binding> {
        match self.name(name) {
            "core" if !self.no_core => self.ensure_base(),
            "std" if !self.no_std && !self.no_core => self.ensure_base(),
            _ => {}
        }
        let prelude = self.extern_prelude_of(module);
        if prelude != NONE
            && let Some(&binding) = self.binding(prelude, Ns::Type, name)
        {
            return Some(binding);
        }
        // A procedural macro crate (PA38).
        if let Some(root) = self.procedural_root(module, name) {
            return Some(Binding {
                scope: self.ensure_extern_prelude_of(module),
                name,
                def: root,
                access: PUBLIC,
                import: NONE,
                ns: Ns::Type,
                origin: super::Origin::Direct,
                ambiguous: false,
                member: false,
            });
        }
        // A whole-graph build's earlier crate, as a cargo `--extern`
        // dependency of every later crate (the reference's whole graph).
        let scope = self.graph_crate(name, module)?;
        let root = self.scopes[scope as usize].module;
        Some(Binding {
            scope: self.ensure_extern_prelude_of(module),
            name,
            def: self.modules[root as usize].def,
            access: PUBLIC,
            import: NONE,
            ns: Ns::Type,
            origin: super::Origin::Direct,
            ambiguous: false,
            member: false,
        })
    }

    /// A member of a container scope (module, enum, trait or library
    /// module), loading library modules on demand. Generic parameters and
    /// `Self` of the container are not members.
    pub fn member(&mut self, scope: u32, ns: Ns, name: NameId) -> Option<Binding> {
        if scope == self.library.core_root && ns == Ns::Type {
            self.library_module(name);
        }
        if scope == self.library.core_root && ns == Ns::Macro && self.name(name) == "option_env" {
            self.ensure_option_env();
        }
        if ns == Ns::Type {
            self.ensure_library_member(scope, name);
        }
        let binding = *self.binding(scope, ns, name)?;
        if self.defs[binding.def as usize].kind.is_local() {
            return None;
        }
        Some(binding)
    }

    /// The language struct a language-item path head names (PA32's
    /// `$format_argument`, rustc's `expr_lang_item_type_relative`): the
    /// crate's own `#[lang]` struct, else its source core's.
    pub fn lang_struct(&self, name: &str) -> Option<u32> {
        (self.lang_structs.iter())
            .find(|(lang, _)| lang == name)
            .map(|&(_, def)| def)
            .or_else(|| self.imported.source_role(crate::metadata::LANG_ROLE, name))
    }

    /// alloc's `Box` (`#[lang = "owned_box"]`, PA33), or [`NONE`]: its
    /// dereference is a builtin place, not `Deref::deref`.
    pub fn owned_box_def(&self) -> u32 {
        self.owned_box
    }

    /// Finds the language struct that typing and the body checks ask for
    /// at every dereference, once the crate's items are collected.
    pub fn index_lang_structs(&mut self) {
        self.owned_box = self.lang_struct("owned_box").unwrap_or(NONE);
    }

    /// The `ManuallyDrop` struct: the crate's or its source core's
    /// `#[lang = "manually_drop"]` struct (core's `mem/manually_drop.rs`),
    /// else the library's (or [`NONE`]).
    pub fn manually_drop_def(&self) -> u32 {
        self.lang_struct("manually_drop")
            .unwrap_or(self.library.manually_drop)
    }

    /// The binding a def-site name of the expansion with `context` has in
    /// `scope` (PA38): an item or import that expansion named at its
    /// definition site.
    pub fn def_site_binding(
        &self,
        scope: u32,
        ns: Ns,
        name: NameId,
        context: u32,
    ) -> Option<Binding> {
        if self.def_site_items.is_empty() {
            return None;
        }
        let key = (super::binding_key(scope, ns, name), context);
        self.def_site_items.get(&key).copied()
    }

    /// Binds `binding` among the def-site names of the expansion with
    /// `context` (PA38, [`Crate::def_site_items`]), replacing an earlier
    /// binding of the key.
    pub fn bind_def_site(&mut self, context: u32, binding: Binding) {
        let key = (
            super::binding_key(binding.scope, binding.ns, binding.name),
            context,
        );
        if self.def_site_items.insert(key, binding).is_none() {
            self.def_site_scopes
                .entry(binding.scope)
                .or_default()
                .push(key);
        }
    }

    /// The def-site bindings of `scope` (PA38), in binding order, with
    /// their expansion contexts.
    pub fn def_site_bindings_of(&self, scope: u32) -> Vec<(Binding, u32)> {
        let keys = self
            .def_site_scopes
            .get(&scope)
            .map_or(&[][..], Vec::as_slice);
        keys.iter()
            .map(|key| (self.def_site_items[key], key.1))
            .collect()
    }

    /// Whether member definition `def`, which a procedural macro named
    /// with a def-site span, is hidden from a use at a def-site span of
    /// the expansion with `context` ([`NONE`]: any other span), as rustc's
    /// hygienic member matching hides it (PA38).
    pub fn hides_member(&self, def: u32, context: u32) -> bool {
        !self.def_site_members.is_empty()
            && self
                .def_site_members
                .get(&def)
                .is_some_and(|&c| c != context)
    }

    /// What a def-site path head of procedural crate `krate` finds past
    /// its expansion's own def-site names (PA38): the macro crate's root,
    /// then the preludes of the crate it expands in, seen from `scope`.
    pub fn def_site_root_lookup(
        &mut self,
        krate: u32,
        scope: u32,
        ns: Ns,
        name: NameId,
    ) -> Option<Binding> {
        if ns == Ns::Type {
            self.demand_library(scope, name);
        }
        if let Some(&root) = self.procedural_crates.get(krate as usize)
            && let Some(&binding) = self.binding(self.defs[root as usize].members, ns, name)
        {
            return Some(binding);
        }
        self.prelude_lookup(scope, ns, name)
    }

    /// Where a def-site `crate`, `self` or `super` (`text`) of the
    /// expansion with `context` of procedural crate `krate` starts in
    /// `module` (PA38). `crate` is the macro crate's root, as in rustc's
    /// `resolve_crate_root`. `self` is the nearest module the expansion
    /// named at its definition site, else the macro crate's root
    /// (`resolve_self`); `super` is the same search from that module's
    /// parent (`resolve_super_in_module`), and has none above the macro
    /// crate's root.
    pub fn def_site_start(
        &self,
        module: u32,
        (krate, context): (u32, u32),
        text: &str,
        name: NameId,
    ) -> PathStart {
        let Some(&root) = self.procedural_crates.get(krate as usize) else {
            return PathStart::External(None);
        };
        let macro_root = PathStart::External(Some(synthetic(root, name, Ns::Type)));
        let own = |mut at: u32| loop {
            if at == NONE {
                break None;
            }
            let def = self.modules[at as usize].def;
            if def != NONE && self.def_site_modules.get(&def) == Some(&context) {
                break Some(at);
            }
            at = self.modules[at as usize].parent;
        };
        match text {
            "self" => own(module).map_or(macro_root, PathStart::Module),
            "super" => match own(module) {
                Some(at) => {
                    own(self.modules[at as usize].parent).map_or(macro_root, PathStart::Module)
                }
                None => PathStart::SuperEscapes,
            },
            _ => macro_root,
        }
    }

    /// What `--extern` left the name of the path at `offset` of unit `file`
    /// with, when it is no one crate's (PA46).
    pub fn unusable_at(&self, file: u32, offset: u32) -> Option<&str> {
        let text = self.files[file as usize].text.get(offset as usize..)?;
        let text = text.strip_prefix("::").unwrap_or(text).trim_start();
        let end = text.find(|c: char| c != '_' && !c.is_alphanumeric());
        self.imported.unusable(&text[..end.unwrap_or(text.len())])
    }

    /// Classifies a path's first segment.
    pub fn path_start(&mut self, scope: u32, text: &str, absolute: bool) -> PathStart {
        let module = self.scopes[scope as usize].module;
        if absolute {
            let name = self.names.intern_ident(text);
            return PathStart::External(self.extern_crate_binding(module, name));
        }
        match text {
            "crate" | "$crate" => PathStart::Module(self.crate_root(module)),
            "self" => PathStart::Module(module),
            "super" => match self.modules[module as usize].parent {
                NONE => PathStart::SuperEscapes,
                parent => PathStart::Module(parent),
            },
            _ => PathStart::Name,
        }
    }

    /// Whether a published library trait declares a method named `name`.
    /// Scans the definitions: a method-lookup failure asks once.
    pub fn library_trait_method(&self, name: NameId) -> bool {
        let traits: Vec<u32> = (self.defs.iter())
            .filter(|d| d.kind == DefKind::BuiltinTrait && d.members != NONE)
            .map(|d| d.members)
            .collect();
        (self.defs.iter()).any(|d| {
            d.kind == DefKind::Function
                && d.file == NONE
                && d.name == name
                && traits.contains(&d.scope)
        })
    }

    /// The scope an import reaches a container definition's members in:
    /// a struct's (`ManuallyDrop`'s `new`) are associated items no `use`
    /// names.
    pub fn import_members_of(&self, def: u32) -> Option<u32> {
        match self.defs.get(def as usize) {
            Some(d) if d.kind == DefKind::Struct => None,
            _ => self.members_of(def),
        }
    }

    /// The scope a container definition's members live in.
    pub fn members_of(&self, def: u32) -> Option<u32> {
        if def == NONE {
            return Some(0);
        }
        let d = &self.defs[def as usize];
        match d.kind {
            DefKind::Module | DefKind::ExternCrate | DefKind::Enum | DefKind::Trait => {
                (d.members != NONE).then_some(d.members)
            }
            DefKind::BuiltinTrait if self.has_trait_members(def) => Some(d.members),
            // `ManuallyDrop::new`, its constructor (PA26).
            DefKind::Struct if def == self.library.manually_drop => Some(d.members),
            // `AtomicU32::new` and its methods (PA28).
            DefKind::Struct if def == self.library.atomic_u32 => Some(d.members),
            _ => None,
        }
    }

    /// The definition of the module with ID `module`, or [`NONE`] for the
    /// crate root.
    pub fn module_def(&self, module: u32) -> u32 {
        self.modules[module as usize].def
    }

    /// Looks `name` up through the scope chain from `scope` and then the
    /// preludes. See [`Crate::chain`] for the barriers.
    pub fn lexical(&mut self, scope: u32, ns: Ns, name: NameId) -> Option<Binding> {
        match self.lexical_chain(scope, ns, name) {
            Chain::Found(binding) => Some(binding),
            Chain::Hidden | Chain::Missing => None,
        }
    }

    /// [`Crate::lexical`], distinguishing a name hidden by a barrier from
    /// a missing one. Only a missing name falls back to the preludes.
    pub fn lexical_chain(&mut self, scope: u32, ns: Ns, name: NameId) -> Chain {
        if ns == Ns::Type {
            self.demand_library(scope, name);
        }
        match self.chain(scope, ns, name) {
            Chain::Missing => match self.prelude_lookup(scope, ns, name) {
                Some(binding) => Chain::Found(binding),
                None => Chain::Missing,
            },
            found => found,
        }
    }

    /// The scope-chain part of [`Crate::lexical`], or `None` when the name
    /// is missing or hidden.
    pub fn chain_lookup(&self, scope: u32, ns: Ns, name: NameId) -> Option<Binding> {
        match self.chain(scope, ns, name) {
            Chain::Found(binding) => Some(binding),
            Chain::Hidden | Chain::Missing => None,
        }
    }

    /// The `Self` a value path `Self` names from `scope`: the innermost
    /// impl's or trait's, across item boundaries (PA19's typer rejects a
    /// trait's), and whether a nested item reaches it from a generic
    /// owner (rustc's E0401: it cannot capture the owner's parameters;
    /// a trait's `Self` is one).
    pub fn self_ctor_lookup(&self, scope: u32, name: NameId) -> Option<(u32, bool)> {
        let mut at = scope;
        let mut nested = false;
        loop {
            let sc = self.scopes[at as usize];
            if matches!(sc.kind, ScopeKind::Impl | ScopeKind::Trait)
                && let Some(binding) = self.binding(at, Ns::Type, name)
                && self.defs[binding.def as usize].kind == DefKind::SelfType
            {
                let generic = sc.kind == ScopeKind::Trait || self.binds_generics(at);
                return Some((binding.def, nested && generic));
            }
            if matches!(sc.kind, ScopeKind::Module | ScopeKind::Library) || sc.parent == NONE {
                return None;
            }
            nested |= sc.kind == ScopeKind::Item;
            at = sc.parent;
        }
    }

    /// Whether scope `scope` binds a generic type, const or lifetime
    /// parameter.
    fn binds_generics(&self, scope: u32) -> bool {
        let first = self
            .scope_bindings
            .get(scope as usize)
            .map_or(NONE, |&(f, _)| f);
        if first == NONE {
            return false;
        }
        let mut at = first;
        while at != NONE {
            let def = self.bindings[at as usize].def;
            if matches!(
                self.defs[def as usize].kind,
                DefKind::Generic | DefKind::Lifetime
            ) {
                return true;
            }
            at = self.binding_next[at as usize];
        }
        false
    }

    /// The innermost binding of `name` on the scope chain from `scope`.
    /// Item boundaries hide the locals, generics and labels of enclosing
    /// items; closures and async blocks hide labels; module scopes end
    /// the chain. As in rustc's rib walk, a hidden binding is still the
    /// innermost one: it is an error, and outer items or preludes of the
    /// same name do not replace it.
    pub fn chain(&self, scope: u32, ns: Ns, name: NameId) -> Chain {
        let self_name = (ns == Ns::Type && self.name(name) == "Self").then_some(());
        let mut at = scope;
        let mut hide_locals = false;
        let mut hide_labels = false;
        loop {
            let sc = self.scopes[at as usize];
            if self_name.is_some() && sc.kind == ScopeKind::Adt && !hide_locals {
                return Chain::Found(synthetic(sc.owner, name, Ns::Type));
            }
            if let Some(binding) = self.binding(at, ns, name)
                && !binding.member
            {
                let kind = self.defs[binding.def as usize].kind;
                let hidden = (hide_locals && kind.is_local()) || (hide_labels && ns == Ns::Label);
                return if hidden {
                    Chain::Hidden
                } else {
                    Chain::Found(*binding)
                };
            }
            match sc.kind {
                ScopeKind::Module | ScopeKind::Library => return Chain::Missing,
                ScopeKind::Item | ScopeKind::Adt | ScopeKind::Trait | ScopeKind::Impl => {
                    hide_locals = true
                }
                ScopeKind::Closure | ScopeKind::Async => hide_labels = true,
                ScopeKind::AssocItem | ScopeKind::Block | ScopeKind::Rib => {}
            }
            if sc.parent == NONE {
                return Chain::Missing;
            }
            at = sc.parent;
        }
    }

    /// The extern prelude, the standard prelude and the primitive types.
    pub fn prelude_lookup(&mut self, scope: u32, ns: Ns, name: NameId) -> Option<Binding> {
        let module = self.scopes[scope as usize].module;
        // A `no_core` crate's source prelude (PA32) follows its extern
        // prelude.
        let source_prelude = self.source_prelude_of(module);
        if source_prelude != NONE && self.extern_prelude_enabled(module) {
            if ns == Ns::Type
                && let Some(binding) = self.extern_prelude_binding(scope, name)
            {
                return Some(binding);
            }
            if let Some(&binding) = self.binding(source_prelude, ns, name) {
                return Some(binding);
            }
            return if ns == Ns::Type {
                self.primitive(name)
                    .map(|def| synthetic(def, name, Ns::Type))
            } else {
                None
            };
        }
        if ns == Ns::Value {
            // The standard prelude's values: `Option`'s and `Result`'s
            // variants.
            let variant = matches!(self.names.bytes(name), b"Some" | b"None" | b"Ok" | b"Err");
            if variant && self.prelude_enabled(module) {
                return self
                    .prelude_def_in(Ns::Value, name)
                    .map(|def| synthetic(def, name, Ns::Value));
            }
            return None;
        }
        if ns != Ns::Type {
            return None;
        }
        if let Some(binding) = self.extern_prelude_binding(scope, name) {
            return Some(binding);
        }
        if self.prelude_enabled(module)
            && self.prelude_module(name).is_some()
            && let Some(def) = self.prelude_def(name)
        {
            return Some(synthetic(def, name, Ns::Type));
        }
        self.primitive(name)
            .map(|def| synthetic(def, name, Ns::Type))
    }

    /// The primitive type named `name`. During expansion (PA8) the
    /// primitives are not defined yet, so a macro path's first segment
    /// never finds one; a primitive is never a module anyway.
    pub fn primitive(&self, name: NameId) -> Option<u32> {
        self.primitives
            .iter()
            .copied()
            .find(|&def| def != NONE && self.defs[def as usize].name == name)
    }
}
