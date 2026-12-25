//! Instances shared between crates. A unit compiled for little or no
//! optimization calls a generic instance that a library it is linked with
//! has compiled by that library's symbol, instead of compiling it again
//! with all that it calls (rustc's `share-generics`, on for the same
//! levels). An optimized unit compiles its own, to optimize it with its
//! callers.
//!
//! A library lists the instances its object defines in its metadata
//! ([`crate::metadata::instances`]), each under its key, a hash of its
//! function and type arguments that every crate computes alike: a
//! definition enters it as its crate's identity and its number in that
//! crate, as in a shared type identity ([`crate::types::typeid`]). The key
//! ends the instance's symbol too. What the compiling crate numbers itself has
//! no key: a closure, an opaque type, and so an instance that one of them
//! is an argument of. An instance that returns a future is each unit's own,
//! whose walk plans the future's frame.
//!
//! An instance's code depends on nothing else but the overflow checks and
//! the panic strategy of the crate that compiles it. A library's
//! instances serve the units that agree with it in both.

use super::{Instance, Walk};
use crate::lower::LResult;
use crate::lowered::is_closure;
use crate::metadata::asked::Walk as Asked;
use crate::metadata::pack::{Lanes, hash};
use crate::metadata::{DeclKind, ROOT};
use crate::names::{Crate, DefKind, FxMap, NONE};
use crate::types::Typed;
use crate::types::ty::{List, Region, TyId, TyKind};

/// An instance that a library of the graph has compiled.
#[derive(Clone, Copy, Debug)]
pub struct External {
    /// The library, and the instance's key.
    pub krate: u32,
    pub key: u64,
    /// Its type arguments and the signature its procedure takes.
    pub targs: List,
    pub sig: TyId,
}

/// A key, and the last crate of the graph with a definition in it: no
/// crate before that one can have compiled the instance.
#[derive(Clone, Copy)]
struct Key {
    hash: u64,
    last: u32,
}

/// The compiling crate, after every crate of its graph.
const OWN: u32 = u32::MAX;

/// What a unit shares instances by.
pub(super) struct Sharing {
    /// The identities of the graph's crates, and a library's own.
    crates: Vec<u64>,
    own: Option<u64>,
    /// The libraries whose instances the unit calls, dependencies first.
    sources: Vec<u32>,
    /// The first of them that may change under a build.
    open: u32,
    /// The key of each type met, or none.
    types: FxMap<TyId, Option<Key>>,
}

/// A crate's identity in keys.
fn identity(name: &str, disambiguator: &str) -> u64 {
    hash(&[name.as_bytes(), disambiguator.as_bytes()]) as u64
}

/// Adds region `r`: a bound one's place, as rustc keeps it in identities.
fn region(key: &mut Lanes, r: Region) {
    let word = r.as_bound();
    key.add(word.map_or(0, |(depth, index)| {
        u64::from(depth + 1) << 32 | u64::from(index)
    }));
}

impl Sharing {
    /// How the unit shares instances, whose own identity is `library`'s
    /// if it is one, with the libraries of its overflow checks and panic
    /// strategy.
    pub fn new(
        k: &Crate,
        library: Option<(&str, &str)>,
        (checks, unwind): (bool, bool),
    ) -> Sharing {
        let imported = &k.imported;
        let crates = &imported.graph.crates;
        let serves = |&c: &u32| {
            let link = &crates[c as usize].link;
            let agrees = link.checks == checks && link.unwind == unwind;
            imported.is_linked(c) && agrees && crates[c as usize].shares_instances()
        };
        let sources: Vec<u32> = (0..crates.len() as u32).filter(serves).collect();
        let open = (sources.iter()).find(|&&c| !crates[c as usize].fixed);
        Sharing {
            open: open.map_or(NONE, |&c| c),
            crates: (crates.iter())
                .map(|c| identity(&c.name, &c.disambiguator))
                .collect(),
            own: library.map(|(name, disambiguator)| identity(name, disambiguator)),
            sources,
            types: FxMap::default(),
        }
    }

    pub fn sources(&self) -> &[u32] {
        &self.sources
    }

    /// Whether the unit lists its instances for its clients.
    pub fn lists(&self) -> bool {
        self.own.is_some()
    }

    /// Adds definition `def` to `key`; whether it has an identity.
    fn def(&self, k: &Crate, typed: &Typed, (key, last): (&mut Lanes, &mut u32), def: u32) -> bool {
        let (krate, number, c) = match k.imported.origin(def) {
            Some((_, ROOT)) => return false,
            Some((c, ordinal)) => match k.imported.artifact(c).head_at(ordinal) {
                // (A variant's link is its enum's.)
                Some(head) if head.kind != DeclKind::Variant => {
                    (self.crates[c as usize], ordinal, c)
                }
                _ => return false,
            },
            None => match k.defs.get(def as usize) {
                Some(d) if d.kind != DefKind::Variant => match self.own {
                    Some(own) => {
                        let declarations = typed.declarations.as_ref();
                        let number = declarations.map_or(def, |all| all.number(def));
                        (own, number, OWN)
                    }
                    None => return false,
                },
                _ => return false,
            },
        };
        key.add(krate);
        key.add(u64::from(number));
        *last = (*last).max(c);
        true
    }

    /// Adds the keys of `items` and their count; whether each has one.
    fn list(
        &mut self,
        k: &Crate,
        typed: &Typed,
        (key, last): (&mut Lanes, &mut u32),
        items: &[TyId],
    ) -> bool {
        key.add(items.len() as u64);
        items.iter().all(|&item| {
            self.ty(k, typed, item).is_some_and(|part| {
                key.add(part.hash);
                *last = (*last).max(part.last);
                true
            })
        })
    }

    /// The key of erased type `t`.
    fn ty(&mut self, k: &Crate, typed: &Typed, t: TyId) -> Option<Key> {
        if let Some(&known) = self.types.get(&t) {
            return known;
        }
        let (mut key, mut last) = (Lanes::NEW, 0);
        let whole = self.parts(k, typed, (&mut key, &mut last), t);
        let made = whole.then(|| Key {
            hash: key.finish() as u64,
            last,
        });
        self.types.insert(t, made);
        made
    }

    /// Adds the parts of type `t` to `key`; whether each has a key.
    fn parts(
        &mut self,
        k: &Crate,
        typed: &Typed,
        (key, last): (&mut Lanes, &mut u32),
        t: TyId,
    ) -> bool {
        let types = &typed.types;
        let kind = types.kind(t);
        let mut tag = |n: u64, word: u64| key.add(n << 32 | word);
        match kind {
            TyKind::Never => tag(0, 0),
            TyKind::Prim(p) => tag(1, u64::from(p)),
            TyKind::Tuple(items) => {
                tag(2, 0);
                return self.list(k, typed, (key, last), types.list(items));
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                tag(3, 0);
                key.add(u64::from(len_hi) << 32 | u64::from(len_lo));
                return self.list(k, typed, (key, last), &[elem]);
            }
            TyKind::Slice(elem) => {
                tag(4, 0);
                return self.list(k, typed, (key, last), &[elem]);
            }
            TyKind::Pointer { mutable, pointee } => {
                tag(5, u64::from(mutable));
                return self.list(k, typed, (key, last), &[pointee]);
            }
            TyKind::Reference {
                mutable,
                referent,
                region: r,
            } => {
                tag(6, u64::from(mutable));
                region(key, r);
                return self.list(k, typed, (key, last), &[referent]);
            }
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                tag(7, u64::from(is_unsafe) << 8 | c_abi as u64);
                key.add(u64::from(binders));
                return self.list(k, typed, (key, last), types.list(params))
                    && self.list(k, typed, (key, last), &[result]);
            }
            TyKind::FnItem { def, targs, .. } => {
                tag(8, 0);
                return self.def(k, typed, (key, last), def)
                    && self.list(k, typed, (key, last), types.list(targs));
            }
            TyKind::Adt { def, args, targs } => {
                tag(9, 0);
                for &r in types.list(args) {
                    region(key, Region::from_raw(r));
                }
                return self.def(k, typed, (key, last), def)
                    && self.list(k, typed, (key, last), types.list(targs));
            }
            TyKind::Foreign { def } => {
                tag(10, 0);
                return self.def(k, typed, (key, last), def);
            }
            TyKind::Dynamic {
                shape, args, targs, ..
            } => {
                let shape = types.dyn_shape(shape);
                tag(11, u64::from(shape.binders));
                key.add((shape.assoc.len() as u64) << 32 | shape.autos.len() as u64);
                for &r in types.list(args) {
                    region(key, Region::from_raw(r));
                }
                let principal = (shape.principal != NONE).then_some(shape.principal);
                return (principal.iter())
                    .chain(shape.assoc)
                    .chain(shape.autos)
                    .all(|&def| self.def(k, typed, (key, last), def))
                    && self.list(k, typed, (key, last), types.list(targs));
            }
            TyKind::ConstValue { ty, value } if crate::types::ty::is_scalar_param(ty) => {
                let bits = types.value(value);
                tag(12, 0);
                key.add(bits as u64);
                key.add((bits >> 64) as u64);
                return self.list(k, typed, (key, last), &[ty]);
            }
            _ => return false,
        }
        true
    }

    /// The key of the instance of `def` under erased arguments `targs`.
    fn instance(&mut self, k: &Crate, typed: &Typed, def: u32, targs: List) -> Option<Key> {
        if is_closure(def) {
            return None;
        }
        let (mut key, mut last) = (Lanes::NEW, 0);
        let whole = self.def(k, typed, (&mut key, &mut last), def)
            && self.list(k, typed, (&mut key, &mut last), typed.types.list(targs));
        whole.then(|| Key {
            hash: key.finish() as u64,
            last,
        })
    }

    /// The library that has compiled the instance of key `key`. A lookup in
    /// one that may change is listed in `asked`.
    fn find(&self, k: &Crate, asked: &mut Vec<Asked>, key: Key) -> Option<u32> {
        let first = self.sources.partition_point(|&c| c < key.last);
        let sources = &self.sources[first..];
        let found =
            (sources.iter().copied()).find(|&c| k.imported.artifact(c).has_instance(key.hash));
        let last = found.or(sources.last().copied())?;
        if last >= self.open {
            asked.push(Asked {
                key: key.hash,
                first: sources[0],
                last,
                found: found.is_some(),
            });
        }
        found
    }
}

impl Walk<'_> {
    /// Looks for new instance `i`, of `def` under erased arguments
    /// `targs`, among those the unit's libraries have compiled, and lists
    /// it for the unit's clients otherwise.
    pub(super) fn share(&mut self, i: u32, def: u32, targs: List) -> bool {
        let Some(sharing) = &mut self.sharing else {
            return false;
        };
        let Some(key) = sharing.instance(self.k, self.typed, def, targs) else {
            return false;
        };
        let Some(krate) = sharing.find(self.k, &mut self.typed.asked.1, key) else {
            if sharing.lists() {
                self.out.keys.push((key.hash, i));
            }
            return false;
        };
        let Some(sig) = self.instance_signature(def, targs) else {
            return false;
        };
        if self.returns_generated(sig) {
            return false;
        }
        let external = External {
            krate,
            key: key.hash,
            targs,
            sig,
        };
        self.out.external.insert(i, external);
        true
    }

    /// The signature that the procedure of the instance of `def` under
    /// erased arguments `targs` takes.
    fn instance_signature(&mut self, def: u32, targs: List) -> Option<TyId> {
        let item = self.typed.def_type(def)?;
        let TyKind::FnItem { sig, .. } = self.typed.types.kind(item) else {
            return None;
        };
        // A function that only a library's body names was declared after
        // the unit revealed the opaque results of those it knew.
        let sig = self.typed.reveal(sig);
        let args: Vec<TyId> = self.typed.types.list(targs).to_vec();
        Some(self.copied_ty(sig, &args, targs))
    }

    /// Whether the result of signature `sig` holds the value of a generated
    /// body (a future). The unit plans the frame of one as it walks the body
    /// that makes it ([`super::generated`]), and has to know the frame of each
    /// it holds, whether or not it resumes it.
    fn returns_generated(&mut self, sig: TyId) -> bool {
        let types = &mut self.typed.types;
        let TyKind::Function { result, .. } = types.kind(sig) else {
            return false;
        };
        let mut left = vec![result];
        while let Some(t) = left.pop() {
            if types.generated(t).is_some() {
                return true;
            }
            if let TyKind::Closure { id, targs, .. } = types.kind(t) {
                let captured = types.closure_fields(id, targs);
                left.extend_from_slice(types.list(captured));
            }
            types.parts(t, &mut left);
        }
        false
    }

    /// Instance `i`, demanded again: one that a library has compiled gets
    /// its body here too once the constant evaluator may run it.
    pub(super) fn again(&mut self, i: u32) -> LResult<Option<super::Frame>> {
        let Instance { def, body, .. } = self.out.instances[i as usize];
        match self.out.external.get(&i) {
            Some(external) if self.konst && body == NONE => {
                let targs = external.targs;
                self.fill(i, def, targs)
            }
            _ => Ok(None),
        }
    }
}
