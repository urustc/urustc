//! Which declarations an artifact publishes, their numbers, and the sections
//! that list them by name.

use super::*;

/// The crate's published declarations and modules.
pub(super) struct Published {
    /// The published local definitions, and each one's ordinal.
    pub(super) ordinal: Places,
    /// The published local modules (module IDs), root first, then in
    /// ordinal order.
    pub(super) modules: Vec<u32>,
    /// A source core's definitions reachable through public bindings,
    /// when it publishes every definition.
    pub(super) public: Option<FxMap<u32, ()>>,
    /// The exported `macro_rules!` definitions, by name (version 17).
    pub(super) macros: Vec<u32>,
    /// Each published module's public macro bindings: `(module, name,
    /// definition)`.
    pub(super) macro_bindings: Vec<(u32, crate::names::intern::NameId, u32)>,
    /// The crate's public unnamed trait re-exports ([`super::super::unnamed`]).
    pub(super) unnamed: Vec<(u32, u32)>,
    /// Whether only the public bindings are written, as an ordinary
    /// library's (row version zero, [`crate::metadata::profiles::ROW_ZERO_PROFILE`]).
    pub(super) row_zero: bool,
}

impl std::ops::Deref for Published {
    type Target = Declarations;

    fn deref(&self) -> &Declarations {
        &self.ordinal.declarations
    }
}

/// The numbers of the published declarations. A record may name another: it
/// is noted, and the encoding starts again with that published too
/// ([`encoded`]).
pub(super) struct Places {
    pub(super) declarations: Arc<Declarations>,
    /// Those published beside the first ones ([`Declarations::published`]),
    /// by number.
    pub(super) later: FxMap<u32, ()>,
    /// One more than the last published number: how many heads there are.
    pub(super) count: u32,
    pub(super) missed: std::cell::RefCell<Vec<u32>>,
}

impl Places {
    pub(super) fn new(declarations: Arc<Declarations>, later: &[u32]) -> Places {
        let place = |def: &u32| declarations.ordinal.get(def).copied();
        let later: FxMap<u32, ()> = (later.iter().filter_map(place))
            .filter(|&place| place >= declarations.published)
            .map(|place| (place, ()))
            .collect();
        let last = later.keys().map(|&place| place + 1).max();
        Places {
            count: last.unwrap_or(declarations.published),
            later,
            missed: Default::default(),
            declarations,
        }
    }

    pub(super) fn has(&self, place: u32) -> bool {
        place < self.declarations.published || self.later.contains_key(&place)
    }

    /// The number of `def`, if it is a declaration of the crate: a record
    /// names it.
    #[inline]
    pub(super) fn get(&self, def: &u32) -> Option<&u32> {
        let place = self.declarations.ordinal.get(def)?;
        if !self.has(*place) {
            self.missed.borrow_mut().push(*def);
        }
        Some(place)
    }

    /// The number of `def`, if it is published: what is said of it goes
    /// without saying otherwise.
    pub(super) fn known(&self, def: &u32) -> Option<u32> {
        let place = self.declarations.ordinal.get(def).copied();
        place.filter(|&place| self.has(place))
    }

    /// The published declarations and their numbers, ascending.
    pub(super) fn published(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        let decls = &self.declarations.decls[..self.count as usize];
        (0..)
            .zip(decls.iter().copied())
            .filter(|&(place, _)| self.has(place))
    }
}

impl std::ops::Index<&u32> for Places {
    type Output = u32;

    fn index(&self, def: &u32) -> &u32 {
        self.get(def).expect("a declaration of the crate")
    }
}

impl Published {
    /// Whether `def` is reachable through public bindings.
    pub(super) fn is_public(&self, def: u32) -> bool {
        self.public
            .as_ref()
            .is_none_or(|public| public.contains_key(&def))
    }

    /// Whether an ordinary library's unit defines function `def` under its
    /// path: a public one of a module without type parameters.
    pub(super) fn defines(&self, k: &Crate, typed: &Typed, def: u32) -> bool {
        self.is_public(def) && typed.params_of(def).is_empty() && crate::lower::module_level(k, def)
    }

    /// Walks the public bindings from the root through the local public
    /// modules; with `all`, every sourced definition is published.
    /// Otherwise the private structs the published ones' fields reach
    /// travel too, unbound (the reference's closed records: a public
    /// record's private field of a private record type).
    pub(super) fn collect(
        k: &Crate,
        typed: &Typed,
        (all, bindings): (bool, bool),
        pointers: &FxMap<u32, Vec<(u64, u32, u64)>>,
        later: &[u32],
    ) -> Result<Published, Refused> {
        let module_of: FxMap<u32, u32> = (0..k.modules.len() as u32)
            .map(|m| (k.modules[m as usize].def, m))
            .collect();
        let mut seen = vec![false; k.modules.len()];
        let mut queue = vec![0u32];
        seen[0] = true;
        let mut decls = Vec::new();
        let mut modules = Vec::new();
        let mut macro_bindings = Vec::new();
        let unnamed = super::super::unnamed::public(k);
        while let Some(module) = queue.pop() {
            modules.push(module);
            for b in k.bindings_of(k.modules[module as usize].scope) {
                if b.access != PUBLIC || b.member || b.ambiguous {
                    continue;
                }
                // An exported `macro_rules!` travels as a macro, not a
                // declaration (version 17).
                if b.ns == Ns::Macro {
                    if k.defs[b.def as usize].kind != DefKind::Macro
                        || k.imported.contains(b.def) && k.imported.macro_origin(b.def).is_none()
                    {
                        return Err("exported builtin macros in crate metadata");
                    }
                    macro_bindings.push((module, b.name, b.def));
                    continue;
                }
                if k.imported.contains(b.def) || extern_root(k, b.def).is_some() {
                    continue;
                }
                let d = &k.defs[b.def as usize];
                // A source core's re-exported primitive type is bound by
                // its index (version 23).
                if all && d.kind == DefKind::Primitive {
                    continue;
                }
                if d.file == NONE && b.def != 0 {
                    return Err("re-exported library items in crate metadata");
                }
                if d.kind == DefKind::Module {
                    let &m = module_of
                        .get(&b.def)
                        .ok_or("re-exported library modules in crate metadata")?;
                    if !std::mem::replace(&mut seen[m as usize], true) {
                        queue.push(m);
                    }
                    if m == 0 {
                        continue;
                    }
                }
                decls.push(b.def);
            }
            let scope = k.modules[module as usize].scope;
            decls.extend(
                (super::super::unnamed::of_scope(&unnamed, scope))
                    .map(|&(_, def)| def)
                    .filter(|&def| !k.imported.contains(def)),
            );
        }
        if !all {
            pointer_statics(k, typed, pointers, &mut decls);
            field_records(k, typed, &mut decls);
        }
        decls.sort_unstable();
        decls.dedup();
        let public = all.then(|| decls.iter().map(|&def| (def, ())).collect());
        let declarations = match all {
            true => typed.declarations.clone(),
            false => Some(Arc::new(Declarations {
                ordinal: Ordinals::new(k, &decls),
                published: decls.len() as u32,
                decls,
                ..Default::default()
            })),
        };
        let declarations =
            declarations.unwrap_or_else(|| Arc::new(Declarations::new(k, bindings, None)));
        let mut macros: Vec<u32> = (macro_bindings.iter())
            .map(|&(_, _, def)| def)
            .filter(|&def| !k.imported.contains(def))
            .collect();
        macros.sort_unstable_by(|&a, &b| {
            k.name(k.defs[a as usize].name)
                .cmp(k.name(k.defs[b as usize].name))
                .then(a.cmp(&b))
        });
        macros.dedup();
        let mut published = Published {
            ordinal: Places::new(declarations, later),
            modules,
            public,
            macros,
            macro_bindings,
            unnamed,
            row_zero: false,
        };
        // Root first, then the modules in ordinal order.
        let order = &published.ordinal;
        let defs: Vec<u32> = published
            .modules
            .iter()
            .map(|&m| k.modules[m as usize].def)
            .collect();
        let mut keyed: Vec<(u32, u32)> = published
            .modules
            .iter()
            .zip(defs)
            .map(|(&m, def)| (if m == 0 { 0 } else { 1 + order[&def] }, m))
            .collect();
        keyed.sort_unstable();
        published.modules = keyed.into_iter().map(|(_, m)| m).collect();
        Ok(published)
    }

    /// The reference's number of a source core's definition `def`: its
    /// own, less the variant value, macro and `extern crate self`
    /// definitions before it.
    pub(super) fn number(&self, def: u32) -> u32 {
        def - self.merged.partition_point(|&m| m < def) as u32
            - self.unnumbered.partition_point(|&m| m < def) as u32
    }

    /// The ordinal of the nearest published module enclosing `def`, or
    /// [`ROOT`].
    pub(super) fn parent(&self, k: &Crate, def: u32) -> u32 {
        let mut module = k.scopes[k.defs[def as usize].scope as usize].module;
        while module != 0 && module != NONE {
            if let Some(o) = self.ordinal.known(&k.modules[module as usize].def) {
                return o;
            }
            module = k.modules[module as usize].parent;
        }
        ROOT
    }

    pub(super) fn published_module(&self, k: &Crate, module: u32) -> bool {
        let def = k.modules[module as usize].def;
        self.ordinal.known(&def).is_some()
    }

    /// The namespace section: each published module's public bindings,
    /// and a source core's private ones (version 18: a client names them
    /// as private, as the reference's does), a fixed record each
    /// ([`super::super::Binding`]).
    pub(super) fn namespace(
        &self,
        k: &Crate,
        names: &mut super::super::pack::Names,
        w: &mut Writer,
    ) {
        for &module in &self.modules {
            let owner = match module {
                0 => ROOT,
                m => self.ordinal[&k.modules[m as usize].def],
            };
            let named = |def: u32| {
                k.imported
                    .origin(extern_root(k, def).unwrap_or(def))
                    .is_some()
                    || self.ordinal.known(&def).is_some()
            };
            let bindings = k
                .each_binding(k.modules[module as usize].scope)
                .filter(|b| !b.member && !b.ambiguous && b.ns != Ns::Macro)
                .filter(|b| {
                    b.access == PUBLIC || self.public.is_some() && !self.row_zero && named(b.def)
                });
            for b in bindings {
                if self.limited && b.access != PUBLIC {
                    continue;
                }
                let value = match b.ns {
                    Ns::Value => super::super::BINDING_VALUE,
                    _ => 0,
                };
                let private = match b.access {
                    PUBLIC => 0,
                    _ => super::super::BINDING_PRIVATE,
                };
                let (krate, ordinal) = self.identity(k, b.def);
                w.u32(owner);
                w.u32(names.id(b.name, k.name(b.name)) | value | private);
                w.u32(krate);
                w.u32(ordinal);
            }
            for &(_, def) in
                super::super::unnamed::of_scope(&self.unnamed, k.modules[module as usize].scope)
            {
                let (krate, ordinal) = self.identity(k, def);
                w.u32(owner);
                w.u32(super::super::BINDING_UNNAMED);
                w.u32(krate);
                w.u32(ordinal);
            }
        }
    }

    /// The private names section of a crate that publishes what its clients
    /// reach: the private bindings of the published modules, and the private
    /// members of published types.
    pub(super) fn private_names(&self, k: &Crate, typed: &Typed, w: &mut Writer) {
        if !self.limited {
            return;
        }
        for &module in &self.modules {
            let owner = match module {
                0 => ROOT,
                m => self.ordinal[&k.modules[m as usize].def],
            };
            for b in k.each_binding(k.modules[module as usize].scope) {
                let kind = match b.ns {
                    Ns::Type => super::super::private::Kind::Type,
                    Ns::Value => super::super::private::Kind::Value,
                    _ => continue,
                };
                if b.access != PUBLIC && !b.member && !b.ambiguous {
                    super::super::private::write(w, owner, kind, k.name(b.name));
                }
            }
        }
        let mut members: Vec<(u32, u32)> = (typed.inherent_headers.iter())
            .filter(|&(member, _)| self.ordinal.known(member).is_none())
            .filter_map(|(&member, &template)| match typed.types.kind(template) {
                TyKind::Adt { def, .. } => Some((self.ordinal.known(&def)?, member)),
                _ => None,
            })
            .collect();
        members.sort_unstable();
        for (owner, member) in members {
            let name = k.name(k.defs[member as usize].name);
            super::super::private::write(w, owner, super::super::private::Kind::Member, name);
        }
    }

    /// The roles section: a source core's diagnostic items, then its
    /// language items, each over a published declaration of its own.
    pub(super) fn roles(&self, roles: Option<&crate::sysroot::roles::Roles>, w: &mut Writer) {
        let Some(roles) = roles else {
            w.u32(0);
            return;
        };
        let diagnostic =
            (roles.diagnostic.iter()).map(|(name, def)| (DIAGNOSTIC_ROLE, name.as_str(), *def));
        let lang = (roles.lang.iter()).map(|&(at, def)| {
            (
                LANG_ROLE,
                crate::sysroot::roles::LANG_ITEMS[usize::from(at)].0,
                def,
            )
        });
        let bound: Vec<_> = diagnostic
            .chain(lang)
            .filter_map(|(tag, spelling, def)| Some((tag, spelling, self.ordinal.known(&def)?)))
            .collect();
        w.u32(bound.len() as u32);
        for (tag, spelling, ordinal) in bound {
            w.u8(tag);
            w.str(spelling);
            w.u32(0);
            w.u32(ordinal);
        }
    }

    /// The legacy const section: each published legacy const function's
    /// ordinal, in ascending order, and its positions (version 30).
    pub(super) fn legacy(&self, legacy: Option<&FxMap<u32, Vec<u32>>>, w: &mut Writer) {
        let mut records: Vec<(u32, &[u32])> = (legacy.into_iter().flatten())
            .filter_map(|(def, positions)| Some((self.ordinal.known(def)?, positions.as_slice())))
            .collect();
        records.sort_unstable();
        super::super::marks::Legacy::write(&records, w);
    }

    /// The places section: where the declarations are that no published
    /// module holds directly.
    pub(super) fn places(&self, k: &Crate, typed: &Typed, w: &mut Writer) {
        let mut places = super::super::marks::Places::default();
        let mut paths: FxMap<Place, u32> = FxMap::default();
        for (ordinal, def) in self.ordinal.published() {
            let place = match typename::place(k, typed, def) {
                None | Some(Place::Module(0)) => continue,
                Some(Place::Module(m)) if self.published_module(k, m) => {
                    continue;
                }
                Some(place) => place,
            };
            let path = *(paths.entry(place))
                .or_insert_with(|| places.path(&typename::place_name(k, typed, place)));
            places.push(ordinal, path);
        }
        places.write(w);
    }

    /// The stability section: the defined library features, then each
    /// published unstable declaration's policy by ordinal, then each
    /// const-unstable one's.
    pub(super) fn stability(
        &self,
        stability: Option<&crate::sysroot::stability::Stability>,
        w: &mut Writer,
    ) {
        let none = Default::default();
        let stability = stability.unwrap_or(&none);
        let policies = [&stability.unstable, &stability.const_unstable].map(|policies| {
            let mut records: Vec<_> = (policies.iter())
                .filter_map(|(def, policy)| Some((self.ordinal.known(def)?, policy)))
                .collect();
            records.sort_unstable_by_key(|&(ordinal, _)| ordinal);
            records.dedup_by_key(|&mut (ordinal, _)| ordinal);
            records
        });
        super::super::marks::Stability::write(&stability.defined, policies, w);
    }

    /// The `(crate, ordinal)` identity of a published or imported
    /// definition.
    pub(super) fn identity(&self, k: &Crate, def: u32) -> (u32, u32) {
        if let Some(index) = k.primitives.iter().position(|&p| p == def) {
            return (super::super::PRIMITIVE, index as u32);
        }
        let def = extern_root(k, def).unwrap_or(def);
        if let Some((c, ordinal)) = k.imported.origin(def) {
            return (c + 1, ordinal);
        }
        if let Some(&o) = self.ordinal.get(&def) {
            return (0, o);
        }
        // The crate root itself (`pub use crate as name;`).
        (0, ROOT)
    }
}
