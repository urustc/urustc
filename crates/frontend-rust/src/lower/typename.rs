//! The `type_name` intrinsic: a concrete type's name as a static string,
//! as rustc's `type_name` printer spells it. Primitives print by name;
//! references, pointers, slices, arrays, tuples, function pointers and
//! trait objects by their syntax; a type with an identity (a nominal
//! type, a function item, a closure) by its definition's path and
//! arguments ([`Names::path`]). Lifetimes are omitted but where an
//! argument list or a quantified reference has one, which prints `'_`.
//! `type_id` is a type's identity hash ([`crate::types::typeid`]).

use super::func::Frame;
use super::{LResult, Lower};
use crate::lowered::Operand;
use crate::metadata::marks::Within;
use crate::metadata::{DeclKind, ROOT};
use crate::names::{Crate, DefKind, NONE, PRIMITIVES, ScopeKind};
use crate::types::Typed;
use crate::types::ty::{Conv, NEVER, TyId, TyKind};

/// The printer of one name.
struct Names<'a> {
    k: &'a Crate,
    typed: &'a Typed,
    out: String,
}

/// What a scope's definitions are declared in.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Place {
    Module(u32),
    /// A place in another crate.
    Imported(u32, Within),
    /// A function's body (its blocks are no definitions), so many
    /// closures deep.
    Function(u32, u32),
    /// An enum, its variants'.
    Type(u32),
    /// The trait or impl of this scope, its members'.
    Members(u32),
}

/// Where `def`, an own definition, is written, an impl's member with its
/// impl; `None` for a trait's or an enum's, whose paths begin with it.
pub fn place(k: &Crate, typed: &Typed, def: u32) -> Option<Place> {
    let names = Names::of(k, typed);
    match names.parent(k.defs[def as usize].scope) {
        Place::Type(_) => None,
        Place::Members(_) if typed.traits.trait_of_member(def).is_some() => None,
        Place::Members(scope) => Some(names.parent(k.scopes[scope as usize].parent)),
        place => Some(place),
    }
}

/// The path of what is declared in `place` up to its own name.
pub fn place_name(k: &Crate, typed: &Typed, place: Place) -> String {
    Names::of(k, typed).rendered(|names| names.place(place))
}

/// Concrete type `t`'s name.
pub fn type_name(k: &Crate, typed: &Typed, t: TyId) -> String {
    Names::of(k, typed).rendered(|names| names.ty(t, &[]))
}

impl Names<'_> {
    /// Appends `t`'s name, its parameters given by `env`; one that is
    /// not prints `_`.
    fn ty(&mut self, t: TyId, env: &[TyId]) {
        let (k, typed) = (self.k, self.typed);
        let types = &typed.types;
        match types.kind(t) {
            TyKind::Prim(p) => self.out.push_str(PRIMITIVES[p as usize]),
            TyKind::Never => self.out.push('!'),
            TyKind::Reference {
                mutable,
                referent,
                region,
            } => {
                self.out.push('&');
                if region.as_bound().is_some() {
                    self.out.push_str("'_ ");
                }
                self.out.push_str(if mutable { "mut " } else { "" });
                self.ty(referent, env);
            }
            TyKind::Pointer { mutable, pointee } => {
                (self.out).push_str(if mutable { "*mut " } else { "*const " });
                self.ty(pointee, env);
            }
            TyKind::Slice(elem) => {
                self.out.push('[');
                self.ty(elem, env);
                self.out.push(']');
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                self.out.push('[');
                self.ty(elem, env);
                let len = u64::from(len_hi) << 32 | u64::from(len_lo);
                self.out.push_str(&format!("; {len}]"));
            }
            TyKind::ArrayN { elem, len } => {
                self.out.push('[');
                self.ty(elem, env);
                self.out.push_str("; ");
                self.ty(len, env);
                self.out.push(']');
            }
            TyKind::Tuple(items) => {
                let items = types.list(items);
                self.out.push('(');
                self.list(items, env);
                self.out.push_str(if items.len() == 1 { ",)" } else { ")" });
            }
            TyKind::Function {
                is_unsafe,
                c_abi,
                params,
                result,
                ..
            } => {
                (self.out).push_str(if is_unsafe { "unsafe " } else { "" });
                (self.out).push_str(match c_abi {
                    Conv::Rust => "",
                    Conv::C | Conv::CVariadic => "extern \"C\" ",
                    Conv::CUnwind | Conv::CUnwindVariadic => "extern \"C-unwind\" ",
                    Conv::Sysv64 | Conv::Sysv64Variadic => "extern \"sysv64\" ",
                    Conv::Sysv64Unwind | Conv::Sysv64UnwindVariadic => "extern \"sysv64-unwind\" ",
                    Conv::RustCall => "extern \"rust-call\" ",
                    Conv::System => "extern \"system\" ",
                    Conv::SystemUnwind => "extern \"system-unwind\" ",
                    Conv::Cdecl | Conv::CdeclVariadic => "extern \"cdecl\" ",
                    Conv::CdeclUnwind | Conv::CdeclUnwindVariadic => "extern \"cdecl-unwind\" ",
                    Conv::Win64 => "extern \"win64\" ",
                    Conv::Win64Unwind => "extern \"win64-unwind\" ",
                    Conv::Efiapi => "extern \"efiapi\" ",
                });
                self.out.push_str("fn(");
                self.list(types.list(params), env);
                (self.out).push_str(if c_abi.is_variadic() { ", ...)" } else { ")" });
                self.result(result, env);
            }
            TyKind::Dynamic {
                shape, args, targs, ..
            } => {
                self.out.push_str("dyn ");
                let shape = types.dyn_shape(shape);
                let regions = types.list(args).len();
                let (principal, targs) = (shape.principal, types.list(targs));
                self.object(principal, shape.assoc, (regions, targs), env);
                let mut autos: Vec<String> = (shape.autos.iter())
                    .map(|&def| Names::of(k, typed).rendered(|n| n.path(def, 0, &[], env)))
                    .collect();
                autos.sort_unstable();
                for (at, name) in autos.iter().enumerate() {
                    if at > 0 || shape.principal != NONE {
                        self.out.push_str(" + ");
                    }
                    self.out.push_str(name);
                }
            }
            TyKind::Adt { def, targs, .. } => {
                let regions = typed.generics_of(def).0.len();
                self.path(def, regions, types.list(targs), env);
            }
            TyKind::Foreign { def } => self.path(def, 0, &[], env),
            TyKind::FnItem { def, targs, .. } if def != NONE => {
                self.path(def, 0, types.list(targs), env);
                let kind = k.defs[def as usize].kind;
                if matches!(
                    kind,
                    DefKind::Constructor | DefKind::Variant | DefKind::Struct
                ) {
                    self.out.push_str("::{{constructor}}");
                }
            }
            TyKind::Closure { id, targs, .. } => self.closure(id, types.list(targs), env),
            TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } => {
                match env.get(index as usize) {
                    Some(&t) => self.ty(t, &[]),
                    None => self.out.push('_'),
                }
            }
            TyKind::ConstValue { ty, value } => {
                let text = self.constant(ty, types.value(value));
                self.out.push_str(&text);
            }
            TyKind::Pattern { base, .. } => self.ty(base, env),
            _ => self.out.push('_'),
        }
    }

    fn of<'a>(k: &'a Crate, typed: &'a Typed) -> Names<'a> {
        Names {
            k,
            typed,
            out: String::new(),
        }
    }

    /// What `print` appends to an empty name.
    fn rendered(mut self, print: impl FnOnce(&mut Self)) -> String {
        print(&mut self);
        self.out
    }

    fn list(&mut self, items: &[TyId], env: &[TyId]) {
        for (at, &item) in items.iter().enumerate() {
            if at > 0 {
                self.out.push_str(", ");
            }
            self.ty(item, env);
        }
    }

    /// ` -> T`, unless `T` is `()`.
    fn result(&mut self, result: TyId, env: &[TyId]) {
        let types = &self.typed.types;
        if !matches!(types.kind(result), TyKind::Tuple(items) if types.list(items).is_empty()) {
            self.out.push_str(" -> ");
            self.ty(result, env);
        }
    }

    /// A trait object's principal trait with its arguments, then the
    /// equated values `targs` ends with; a callable trait's in its
    /// parenthesized form.
    fn object(
        &mut self,
        principal: u32,
        assoc: &[u32],
        (regions, targs): (usize, &[TyId]),
        env: &[TyId],
    ) {
        if principal == NONE {
            return;
        }
        let types = &self.typed.types;
        let (targs, values) = targs.split_at(targs.len() - assoc.len().min(targs.len()));
        let lang = self.typed.traits.lang_of(principal);
        if lang.is_some_and(|l| l.callable_kind().is_some())
            && let (&[inputs], &[output]) = (targs, values)
            && let TyKind::Tuple(inputs) = types.kind(inputs)
        {
            self.path(principal, 0, &[], env);
            self.out.push('(');
            self.list(types.list(inputs), env);
            self.out.push(')');
            return self.result(output, env);
        }
        let constraints: Vec<(u32, TyId)> = (assoc.iter().copied())
            .zip(values.iter().copied())
            .collect();
        self.path(principal, 0, &[], env);
        // (An object's `Self` is no argument's default.)
        let args: Vec<TyId> = std::iter::once(NEVER)
            .chain(targs.iter().copied())
            .collect();
        self.arguments(principal, regions, (&args, 1), &constraints, env);
    }

    /// `<..>` of the lifetime count `regions` of `def`, its arguments
    /// `args` after the first `skip` (its parent's, a trait's `Self`)
    /// without the trailing ones equal to their defaults, and the
    /// equated associated types `assoc`; nothing for none.
    fn arguments(
        &mut self,
        def: u32,
        regions: usize,
        (args, skip): (&[TyId], usize),
        assoc: &[(u32, TyId)],
        env: &[TyId],
    ) {
        let args: Vec<TyId> = args.iter().map(|&t| self.given(t, env)).collect();
        let name = |t: TyId| Names::of(self.k, self.typed).rendered(|n| n.ty(t, env));
        let mut items = vec!["'_".to_owned(); regions];
        items.extend(args[skip..].iter().map(|&t| name(t)));
        let params = self.typed.generics.get(&def).map_or((0, 0), |g| g.params);
        for at in (skip..args.len()).rev() {
            let at = params.0 as usize + at;
            let default = match self.typed.param_defaults.get(at) {
                Some(&t) if at < params.1 as usize && t < NONE - 1 => t,
                _ => break,
            };
            // (A default may name the parameters before it.)
            let given = Names::of(self.k, self.typed).rendered(|n| n.ty(default, &args));
            if self.typed.params[at].default == NONE || items.last() != Some(&given) {
                break;
            }
            items.pop();
        }
        for &(def, value) in assoc {
            let of = self.k.name(self.k.defs[def as usize].name);
            items.push(format!("{of} = {}", name(value)));
        }
        if !items.is_empty() {
            self.out.push('<');
            self.out.push_str(&items.join(", "));
            self.out.push('>');
        }
    }

    /// A constant argument's value of type `ty`.
    fn constant(&self, ty: TyId, bits: u128) -> String {
        let name = match self.typed.types.kind(ty) {
            TyKind::Prim(p) => PRIMITIVES[p as usize],
            _ => return "_".to_owned(),
        };
        match name {
            "bool" => (bits != 0).to_string(),
            "char" => match char::from_u32(bits as u32) {
                Some(c) => format!("{c:?}"),
                None => "_".to_owned(),
            },
            _ if name.starts_with('i') => {
                let unused = 128 - 8 * self.typed.layouts.get(ty).size as u32;
                ((bits << unused) as i128 >> unused).to_string()
            }
            _ => bits.to_string(),
        }
    }

    /// Closure `id`'s path: its body's owner's with the arguments
    /// `targs` it captures, and a `{{closure}}` per closure down to it.
    fn closure(&mut self, id: u32, targs: &[TyId], env: &[TyId]) {
        let recs = &self.typed.closures.recs;
        let Some(rec) = recs.get(id as usize) else {
            return self.out.push('_');
        };
        let depth = match rec.is_imported() {
            true => rec.depth,
            false => crate::types::closure::nesting(self.k, self.typed)[id as usize],
        };
        let env: Vec<TyId> = targs.to_vec().iter().map(|&t| self.given(t, env)).collect();
        self.path(rec.def, 0, &env, &[]);
        self.out
            .push_str(&"::{{closure}}".repeat(depth as usize + 1));
    }

    /// `t`, or the argument `env` gives it when it is a parameter.
    fn given(&self, t: TyId, env: &[TyId]) -> TyId {
        match self.typed.types.kind(t) {
            TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } => {
                env.get(index as usize).copied().unwrap_or(t)
            }
            _ => t,
        }
    }

    /// The path of `def` with the arguments `args` (its parents' first, a
    /// trait's `Self`), over `env`, and so many lifetime ones: rustc's
    /// `print_def_path`.
    fn path(&mut self, def: u32, regions: usize, args: &[TyId], env: &[TyId]) {
        let d = &self.k.defs[def as usize];
        let mut inherited = 0;
        match self.container(def) {
            Place::Type(owner) => {
                inherited = args.len();
                self.path(owner, 0, args, env);
            }
            Place::Members(scope) => {
                let around = self.parent(self.k.scopes[scope as usize].parent);
                inherited = self.holder(def, around, args, env);
            }
            place @ Place::Imported(..) if self.is_member(def) => {
                inherited = self.holder(def, place, args, env);
            }
            place => self.place(place),
        }
        self.out.push_str("::");
        self.out.push_str(self.k.name(d.name));
        if d.kind == DefKind::Trait {
            inherited = args.len().min(1);
        }
        self.arguments(def, regions, (args, inherited), &[], env);
    }

    /// The path of what is declared in `place`, no trait's or impl's
    /// member, up to its own name.
    fn place(&mut self, place: Place) {
        match place {
            Place::Module(module) => self.module(module),
            Place::Function(owner, closures) => {
                self.path(owner, 0, &[], &[]);
                self.out
                    .push_str(&"::{{closure}}".repeat(closures as usize));
            }
            Place::Imported(c, within) => {
                let artifact = self.k.imported.artifact(c);
                match within {
                    Within::Named(path) => self.out.push_str(artifact.place(path)),
                    Within::Module(ROOT) => self.out.push_str(&artifact.name),
                    Within::Module(module) => {
                        self.place(Place::Imported(c, artifact.within(module)));
                        self.out.push_str("::");
                        (self.out).push_str(artifact.name(artifact.head(module).name));
                    }
                }
            }
            Place::Type(_) | Place::Members(_) => self.out.push('_'),
        }
    }

    /// Whether imported `def` is a member of a trait or an impl.
    fn is_member(&self, def: u32) -> bool {
        let typed = self.typed;
        typed.traits.trait_of_member(def).is_some()
            || typed.traits.impl_member.contains_key(&def)
            || typed.inherent_headers.contains_key(&def)
    }

    /// What `def` is declared in.
    fn container(&self, def: u32) -> Place {
        let imported = &self.k.imported;
        match imported.origin(def) {
            None => self.parent(self.k.defs[def as usize].scope),
            Some((c, ROOT)) => Place::Imported(c, Within::Module(ROOT)),
            Some((c, ordinal)) => match imported.artifact(c).head(ordinal) {
                head if head.kind == DeclKind::Variant => {
                    Place::Type(imported.def_of(c, head.link))
                }
                _ => Place::Imported(c, imported.artifact(c).within(ordinal)),
            },
        }
    }

    /// What the definitions of own scope `scope` are declared in.
    fn parent(&self, mut scope: u32) -> Place {
        let mut closures = 0;
        loop {
            let s = &self.k.scopes[scope as usize];
            match s.kind {
                ScopeKind::Trait | ScopeKind::Impl => return Place::Members(scope),
                ScopeKind::Adt if s.owner != NONE => return Place::Type(s.owner),
                ScopeKind::Item | ScopeKind::AssocItem if s.owner != NONE => {
                    return Place::Function(s.owner, closures);
                }
                ScopeKind::Closure | ScopeKind::Async => closures += 1,
                _ => {}
            }
            if s.kind == ScopeKind::Module || s.parent == NONE {
                return Place::Module(s.module);
            }
            scope = s.parent;
        }
    }

    /// The module's path from its crate's name.
    fn module(&mut self, module: u32) {
        let mut names = Vec::new();
        let mut at = module;
        loop {
            let m = &self.k.modules[at as usize];
            if m.parent == NONE {
                let krate = match m.krate {
                    0 => &self.k.root_name,
                    _ => self.k.name(m.name),
                };
                names.push(krate);
                break;
            }
            names.push(self.k.name(m.name));
            at = m.parent;
        }
        names.reverse();
        self.out.push_str(&names.join("::"));
    }

    /// The trait or impl (written in `around`) member `def`'s path begins with,
    /// and how many of its arguments `args` are that holder's: `<T as
    /// Trait>`, an inherent impl's type alone, or a path of the impl
    /// itself (`m::<impl Trait for T>`) where neither the type nor the
    /// trait is declared beside it.
    fn holder(&mut self, def: u32, around: Place, args: &[TyId], env: &[TyId]) -> usize {
        let typed = self.typed;
        let traits = &typed.traits;
        if let Some(decl) = traits.trait_of_member(def) {
            let Some(&subject) = args.first() else {
                self.path(decl.def, 0, &[], &[]);
                return 0;
            };
            let own = typed.params_of(decl.def).len().min(args.len());
            self.out.push('<');
            self.ty(subject, env);
            self.out.push_str(" as ");
            let regions = typed.generics_of(decl.def).0.len();
            self.path(decl.def, regions, &args[..own], env);
            self.out.push('>');
            return own;
        }
        let (subject, tref, owner) = match traits.impl_member.get(&def) {
            Some(&imp) => {
                let imp = &traits.impls[imp as usize];
                let targs = typed.types.list(imp.tref.targs);
                let tref = Some((imp.tref.def, targs));
                (targs.first().copied(), tref, imp.self_def)
            }
            None => (
                typed.inherent_headers.get(&def).copied(),
                None,
                typed.inherent_impls.get(&def).copied().unwrap_or(NONE),
            ),
        };
        let own = typed.params_of(owner).len().min(args.len());
        let given: Vec<TyId> = args[..own].iter().map(|&t| self.given(t, env)).collect();
        let Some(subject) = subject else {
            self.out.push('_');
            return own;
        };
        let trait_path = |this: &mut Self| {
            if let Some((def, targs)) = tref {
                this.path(def, typed.generics_of(def).0.len(), targs, &given);
            }
        };
        let beside = |def: u32| self.container(def) == around;
        if self.characteristic(subject).is_none_or(|d| !beside(d))
            && tref.is_none_or(|(def, _)| !beside(def))
        {
            match around {
                Place::Function(owner, _) => self.path(owner, 0, &[], &[]),
                place => self.place(place),
            }
            self.out.push_str("::<impl ");
            if tref.is_some() {
                trait_path(self);
                self.out.push_str(" for ");
            }
            self.ty(subject, &given);
            self.out.push('>');
            return own;
        }
        let named = matches!(
            typed.types.kind(subject),
            TyKind::Adt { .. } | TyKind::Foreign { .. } | TyKind::Prim(_)
        );
        if tref.is_none() && named {
            self.ty(subject, &given);
            return own;
        }
        self.out.push('<');
        self.ty(subject, &given);
        if tref.is_some() {
            self.out.push_str(" as ");
            trait_path(self);
        }
        self.out.push('>');
        own
    }

    /// The definition that characterizes `t` (rustc's
    /// `characteristic_def_id_of_type`).
    fn characteristic(&self, t: TyId) -> Option<u32> {
        let types = &self.typed.types;
        match types.kind(t) {
            TyKind::Adt { def, .. } | TyKind::Foreign { def } => Some(def),
            TyKind::FnItem { def, .. } => (def != NONE).then_some(def),
            TyKind::Dynamic { shape, .. } => {
                Some(types.dyn_shape(shape).principal).filter(|&d| d != NONE)
            }
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                self.characteristic(elem)
            }
            TyKind::Pointer { pointee, .. } => self.characteristic(pointee),
            TyKind::Reference { referent, .. } => self.characteristic(referent),
            TyKind::Tuple(items) => {
                (types.list(items).iter()).find_map(|&t| self.characteristic(t))
            }
            _ => None,
        }
    }
}

impl Lower<'_> {
    /// `type_name::<t>()` as a `result` value.
    pub(super) fn type_name_value(
        &mut self,
        frame: Frame,
        t: TyId,
        result: TyId,
    ) -> LResult<(Option<Operand>, u32)> {
        let name = self.type_name(t);
        self.text_value(frame, result, name.as_bytes())
    }

    /// Concrete type `t`'s name.
    pub(super) fn type_name(&self, t: TyId) -> String {
        type_name(self.k, self.typed, t)
    }

    /// `type_id::<t>()`'s bits for callee value `callee` (by value
    /// index): its identity's hash, which [`crate::monomorphization`] records under
    /// an instance's identity arguments, else `t`'s
    /// ([`crate::types::typeid`]).
    pub(super) fn type_id_bits(&self, callee: u32, t: TyId) -> u128 {
        match self.mono.type_ids.get(&callee) {
            Some(&hash) => hash,
            None => {
                let scope = crate::types::typeid::Scope::new(self.k, self.typed);
                crate::types::typeid::identity_hash(&self.typed.types, t, scope)
            }
        }
    }
}
