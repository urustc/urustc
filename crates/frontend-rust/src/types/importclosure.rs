//! A source core's template closures in a client (metadata version 26).
//!
//! A closure type a body template names decodes its record among the
//! provider's bodies once into a closure of the client's tables: its enclosing
//! definition, its provider's symbol number ([`ClosureRec::index`]), its
//! kind, `Copy` flag and shape over its enclosing generics, and its body,
//! a template of its own the client instantiates as it calls it. An
//! imported closure has no source: its record names its key
//! ([`ClosureRec::origin`]), as the client's own metadata then does, and
//! its captures are only counted (an empty environment takes no
//! receiver). The client's own closures follow every provider's in
//! symbol order (the reference's `closure.4` after a provider's four).

use super::asyncclosure::Futures;
use super::closure::{Capture, CaptureMode, ClosureRec};
use super::generated::Generated;
use super::imported::{TemplateMap, bad_import};
use super::ty::{ClosureShape, List, TyId, TyKind};
use super::{Cx, TResult};
use crate::metadata::bodies::{Body, Key};
use crate::metadata::closure::ClosureRecord;
use crate::metadata::wire::Reader;
use crate::names::NONE;

/// The language items of each kind of generated body's protocol: a
/// future's, a generator's and a coroutine's ([`Cx::import_protocol`]).
pub(super) const PROTOCOLS: [&[&str]; 3] = [
    &["future_trait", "into_future", "Ready", "Pending"],
    &["iterator", "fused_iterator", "Some", "None"],
    &["coroutine", "coroutine_state"],
];

/// A closure whose body template waits: its crate, record and client
/// closure, and the template's offset in the record.
pub(super) struct Pending {
    c: u32,
    record: Body,
    id: u32,
    at: usize,
}

impl ClosureRec {
    /// Whether the closure is a provider's.
    pub fn is_imported(&self) -> bool {
        self.origin.is_some()
    }
}

impl Cx<'_> {
    /// The client closure of crate `c`'s closure `key`, decoded
    /// at its first record; its body template waits in `state`. A
    /// refused entry stops the client (its enclosing template, refused
    /// too, names it alone).
    pub(super) fn import_closure(&mut self, c: u32, key: Key) -> TResult<u32> {
        if let Some(&id) = self.out.decoding.closures.get(&(c, key)) {
            return Ok(id);
        }
        let k = self.k;
        let record = (k.imported.artifact(c).body(key)).map_err(|_| bad_import())?;
        let types = &record.types;
        let rec = match ClosureRecord::read(&record).map_err(|_| bad_import())? {
            Ok(rec) => rec,
            Err(missing) => crate::diagnostics::give_up(missing),
        };
        let def = k.imported.def_in(c, rec.owner.0, rec.owner.1);
        if let Some(kind) = rec.generated {
            self.import_protocol(kind)?;
        }
        let id = self.out.closures.recs.len() as u32;
        self.out.decoding.closures.insert((c, key), id);
        self.out.closures.recs.push(ClosureRec {
            file: NONE,
            origin: Some((c, key)),
            node: NONE,
            body: NONE,
            def,
            is_move: false,
            is_const: false,
            captures: (0..rec.captures).map(|_| counted()).collect(),
            fake_reads: Vec::new(),
            index: rec.index,
            depth: rec.depth,
            open_result: false,
            stated_result: false,
            inferred_result: false,
            unexpected: false,
            annotated: 0,
            expected: NONE,
            expected_kind: 0,
            bound_sig: false,
            goal_sig: false,
            bound_use: NONE,
            of_fn: rec.of_fn,
            inherits: rec.inherits,
            written: NONE,
        });
        let mut shape = ClosureShape {
            sig: NONE,
            fields: List::EMPTY,
            identity: List::EMPTY,
            kind: rec.kind,
            ty: NONE,
            call: NONE,
            copy_fields: rec.copy_fields,
            generated: rec.generated,
            yields: NONE,
            futures: None,
            maker: NONE,
            witnesses: None,
        };
        self.out.types.closures.push(shape);
        shape.sig = self.import_named((c, types), rec.sig)?;
        shape.fields = self.import_list((c, types), &rec.fields)?;
        shape.identity = self.import_list((c, types), &rec.identity)?;
        shape.ty = self.import_named((c, types), rec.ty)?;
        shape.call = self.import_named((c, types), rec.call)?;
        if let Some(held) = &rec.witnesses {
            shape.witnesses = Some(self.import_list((c, types), held)?);
        }
        if rec.yields != crate::metadata::template::NO_DEF {
            shape.yields = self.import_named((c, types), rec.yields)?;
        }
        if let Some(futures) = rec.futures {
            shape.futures = Some(self.import_futures((c, types), id, futures)?);
        }
        shape.maker = self.out.types.closures[id as usize].maker;
        self.out.types.closures[id as usize] = shape;
        let at = rec.template;
        self.out
            .decoding
            .closure_templates
            .push(Pending { c, record, id, at });
        Ok(id)
    }

    /// The type that a record of crate `c` naming `types` names as `at`.
    fn import_named(&mut self, (c, types): (u32, &[u32]), at: u32) -> TResult<TyId> {
        self.import_type(c, *types.get(at as usize).ok_or_else(bad_import)?)
    }

    /// The types that such a record names as `items`.
    fn import_list(&mut self, named: (u32, &[u32]), items: &[u32]) -> TResult<List> {
        let items = items.iter().map(|&at| self.import_named(named, at));
        let items = items.collect::<TResult<Vec<TyId>>>()?;
        Ok(self.out.types.intern_list(&items))
    }

    /// The futures of async closure `id`, whose types its record names as
    /// `types`.
    fn import_futures(
        &mut self,
        named: (u32, &[u32]),
        id: u32,
        types: [u32; 2],
    ) -> TResult<Futures> {
        let mut made = [NONE; 2];
        for (future, ty) in made.iter_mut().zip(types) {
            let ty = self.import_named(named, ty)?;
            let TyKind::Closure { id: own, .. } = self.out.types.kind(ty) else {
                return Err(bad_import());
            };
            self.out.types.closures[own as usize].maker = id;
            *future = own;
        }
        let [called, owning] = made;
        Ok(Futures { called, owning })
    }

    /// Declares what a generated body of kind `kind` resumes by: its type
    /// implements the source core's own trait, and its resume procedure
    /// answers with that trait's result enum.
    fn import_protocol(&mut self, kind: Generated) -> TResult<()> {
        let names = match kind {
            Generated::Async => PROTOCOLS[0],
            Generated::Gen => PROTOCOLS[1],
            Generated::Coroutine { .. } => PROTOCOLS[2],
        };
        for name in names {
            let role = (self.k.imported).source_role(crate::metadata::LANG_ROLE, name);
            if let Some(def) = role {
                self.declare_import(def)?;
            }
        }
        Ok(())
    }

    /// Decodes closure `p`'s body template, a template of the closure.
    pub(super) fn import_closure_template(&mut self, p: Pending) -> TResult<()> {
        let mut r = Reader::new(&p.record.bytes, p.at);
        let def = self.out.closures.recs[p.id as usize].def;
        let mut d = TemplateMap {
            cx: self,
            c: p.c,
            names: (&p.record.types, &p.record.files),
        };
        let mut template =
            crate::metadata::template::read(&mut r, def, &mut d).map_err(|_| bad_import())?;
        template.origin.0 = p.c;
        template.closure = p.id;
        self.out.imported_templates.push(template);
        Ok(())
    }

    /// The symbol number of the client's first own closure: every source
    /// provider's closures come first.
    pub(super) fn provider_closures(&self) -> u32 {
        let crates = &self.k.imported.graph.crates;
        crates
            .iter()
            .filter(|a| a.source.is_some())
            .map(|a| a.closure_count)
            .sum()
    }
}

/// A counted capture: an imported closure's environment is its fields.
fn counted() -> Capture {
    Capture {
        root: NONE,
        root_ty: NONE,
        path: Box::default(),
        tys: Box::default(),
        mode: CaptureMode::ByValue,
        ty: NONE,
        node: NONE,
    }
}
