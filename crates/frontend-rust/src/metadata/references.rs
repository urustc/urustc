//! That what an artifact names is there: a check that only
//! `URUSTC_VERIFY_METADATA` asks for.
//!
//! A crate publishes what its clients reach ([`super::reach`]). A record that
//! names something else would stop a client, or tell it of another
//! declaration.

use super::closure::ClosureRecord;
use super::graph::Graph;
use super::template::{self, Decode};
use super::wire::{Malformed, Reader, WResult};
use super::{Artifact, BAD_TYPE, Decl, DeclKind, PRIMITIVE, PredRecord, ROOT, TypeRecord};
use crate::types::asm::AsmRecord;
use crate::types::ty::{List, TyId};

const BAD_BODY: Malformed = Malformed("a metadata body names an unpublished declaration");

impl Graph {
    /// Checks the cross-crate references of `c`: each binding names a
    /// declaration of its namespace and each nominal type a struct.
    pub(super) fn check_references(&self, c: &Artifact) -> WResult<()> {
        {
            for b in c.bindings().filter(|b| b.krate != PRIMITIVE) {
                let target = self.target(c, b.krate);
                // A variant is one declaration in both namespaces.
                let value_ns = match b.ordinal {
                    ROOT => false,
                    o => {
                        let head = target
                            .published(o)
                            .ok_or(Malformed("invalid metadata binding"))?;
                        head.value_ns || (b.value_ns && head.kind == DeclKind::Variant)
                    }
                };
                if value_ns != b.value_ns {
                    return Err(Malformed("invalid metadata binding"));
                }
            }
        }
        for index in 0..c.type_count() {
            self.check_named(c, c.type_record(index)?)?;
        }
        self.check_body_references(c)?;
        // Each trait predicate names a trait or, as an equality, an
        // associated type (version 12).
        let names = |p: &PredRecord, kinds: &[DeclKind]| {
            let ok = p.krate as usize <= c.deps.len()
                && self
                    .target(c, p.krate)
                    .published(p.ordinal)
                    .is_some_and(|h| kinds.contains(&h.kind));
            if ok {
                Ok(())
            } else {
                Err(Malformed("invalid metadata trait predicate"))
            }
        };
        let trait_ok = |p: &PredRecord| {
            names(
                p,
                &[DeclKind::Trait, DeclKind::TraitAlias, DeclKind::AssocType],
            )
        };
        for head in c.heads() {
            match c.decode(&head)? {
                Decl::Function { preds, results, .. } => (preds.iter())
                    .chain(results.iter().flat_map(|r| &r.preds))
                    .try_for_each(trait_ok)?,
                Decl::AssocType { preds, .. } => preds.iter().try_for_each(trait_ok)?,
                Decl::Trait { supers, wheres, .. } => {
                    supers.iter().chain(&wheres).try_for_each(trait_ok)?
                }
                Decl::Struct { regions, .. } | Decl::Enum { regions, .. } => {
                    regions.preds.iter().try_for_each(trait_ok)?
                }
                Decl::Impl {
                    tref,
                    preds,
                    members,
                    assoc,
                    consts,
                    parent,
                    ..
                } => {
                    names(&tref, &[DeclKind::Trait])?;
                    preds.iter().try_for_each(trait_ok)?;
                    let count = self.target(c, tref.krate).decl_count();
                    let decls = (members.iter().map(|m| m.0))
                        .chain(assoc.iter().map(|a| a.0))
                        .chain(consts.iter().map(|c| c.0));
                    let parent_ok = parent.is_none_or(|(krate, ordinal)| {
                        krate as usize <= c.deps.len()
                            && (self.target(c, krate).published(ordinal))
                                .is_some_and(|h| h.kind == DeclKind::Impl)
                    });
                    if !parent_ok || decls.into_iter().any(|d| d >= count) {
                        return Err(Malformed("invalid metadata impl"));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Checks what the type `record` of `c` names.
    fn check_named(&self, c: &Artifact, record: TypeRecord) -> WResult<()> {
        // A parameter names its own artifact's hidden generic (or a
        // trait's `Self`).
        if let TypeRecord::Param { ordinal, .. } = record {
            if c.published(ordinal)
                .is_none_or(|h| h.kind != DeclKind::Hidden)
            {
                return Err(BAD_TYPE);
            }
            return Ok(());
        }
        let (krate, ordinal, kinds) = match record {
            TypeRecord::Adt { krate, ordinal, .. } => {
                (krate, ordinal, &[DeclKind::Struct, DeclKind::Enum][..])
            }
            TypeRecord::Foreign { krate, ordinal } => (krate, ordinal, &[DeclKind::Foreign][..]),
            // A body template's callee: a function or a constructor.
            TypeRecord::FnItem { krate, ordinal, .. } => (
                krate,
                ordinal,
                &[DeclKind::Function, DeclKind::Constructor, DeclKind::Variant][..],
            ),
            // A function's opaque result (version 41).
            TypeRecord::Opaque {
                krate,
                ordinal,
                index,
                ..
            } => {
                let target = self.target(c, krate);
                let ok = matches!(target.published(ordinal).map(|h| target.decode(&h)), Some(Ok(Decl::Function { results, .. })) if (index as usize) < results.len());
                if !ok {
                    return Err(BAD_TYPE);
                }
                return Ok(());
            }
            // An object's traits (version 11) and its equated
            // associated types (version 12).
            TypeRecord::Dyn {
                principal,
                assoc,
                autos,
                ..
            } => {
                let named = |&(krate, ordinal): &(u32, u32), kind: DeclKind| {
                    self.target(c, krate)
                        .published(ordinal)
                        .is_some_and(|h| h.kind == kind)
                };
                if !assoc.iter().all(|a| named(a, DeclKind::AssocType))
                    || !principal
                        .iter()
                        .chain(&autos)
                        .all(|t| named(t, DeclKind::Trait))
                {
                    return Err(BAD_TYPE);
                }
                return Ok(());
            }
            // A projection's declaration and its trait (version 12).
            TypeRecord::Projection { assoc, owner, .. } => {
                let target = self.target(c, assoc.0);
                let ok = matches!(target.published(assoc.1).map(|h| target.decode(&h)), Some(Ok(Decl::AssocType { owner: o, .. })) if o == owner.1);
                if !ok {
                    return Err(BAD_TYPE);
                }
                return Ok(());
            }
            _ => return Ok(()),
        };
        let target = self.target(c, krate);
        if target
            .published(ordinal)
            .is_none_or(|h| !kinds.contains(&h.kind))
        {
            return Err(BAD_TYPE);
        }
        Ok(())
    }

    /// Checks what the bodies of `c` and their types name.
    fn check_body_references(&self, c: &Artifact) -> WResult<()> {
        for index in 0..c.body_type_count() {
            self.check_named(c, c.body_type_record(index)?)?;
        }
        for key in c.bodies() {
            let body = c.body(key)?;
            let start = match key.1 {
                0 => body.start,
                _ => match ClosureRecord::read(&body)? {
                    Ok(record) => record.template,
                    Err(_) => continue,
                },
            };
            let mut names = Names {
                graph: self,
                c,
                types: body.types.len() as u32,
            };
            template::read(&mut Reader::new(&body.bytes, start), key.0, &mut names)?;
        }
        Ok(())
    }
}

/// Reads a template for what it names.
struct Names<'a> {
    graph: &'a Graph,
    c: &'a Artifact,
    types: u32,
}

impl Names<'_> {
    fn published(&self, krate: u32, ordinal: u32, kinds: &[DeclKind]) -> WResult<u32> {
        if krate as usize > self.c.deps.len() {
            return Err(BAD_BODY);
        }
        let head = self.graph.target(self.c, krate).published(ordinal);
        match head.is_some_and(|head| kinds.is_empty() || kinds.contains(&head.kind)) {
            true => Ok(0),
            false => Err(BAD_BODY),
        }
    }
}

impl Decode for Names<'_> {
    fn ty(&mut self, index: u32) -> WResult<TyId> {
        match index < self.types {
            true => Ok(0),
            false => Err(BAD_TYPE),
        }
    }

    fn def(&mut self, krate: u32, ordinal: u32) -> WResult<u32> {
        self.published(krate, ordinal, &[])
    }

    fn variant(&mut self, krate: u32, ordinal: u32, _: u32) -> WResult<u32> {
        self.published(krate, ordinal, &[DeclKind::Struct, DeclKind::Enum])
    }

    fn const_param(&mut self, krate: u32, ordinal: u32) -> WResult<u32> {
        self.published(krate, ordinal, &[DeclKind::Hidden])
    }

    fn site_file(&self, _: u32) -> Option<u32> {
        Some(0)
    }

    fn text(&mut self, _: &[u8]) -> u32 {
        0
    }

    fn constant(&mut self, krate: u32, ordinal: u32) -> WResult<u32> {
        self.published(krate, ordinal, &[DeclKind::Const])
    }

    fn static_item(&mut self, krate: u32, ordinal: u32) -> WResult<u32> {
        self.published(krate, ordinal, &[DeclKind::Static])
    }

    fn list(&mut self, _: &[TyId]) -> List {
        List::EMPTY
    }

    fn asm(&mut self, _: AsmRecord) -> u32 {
        0
    }
}
