//! A source core's template closures in a client (PA32, metadata
//! version 26).
//!
//! A closure type a body template names decodes its closures section
//! entry once into a closure of the client's tables: its enclosing
//! definition, its provider's symbol number ([`ClosureRec::index`]), its
//! kind, `Copy` flag and shape over its enclosing generics, and its body,
//! a template of its own the client instantiates as it calls it. An
//! imported closure has no source: its record's file is [`IMPORTED`] and
//! its captures are only counted (an empty environment takes no
//! receiver). The client's own closures follow every provider's in
//! symbol order (the reference's `closure.4` after a provider's four).

use super::asyncclosure::Futures;
use super::closure::{Capture, CaptureMode, ClosureRec};
use super::generated::Generated;
use super::imported::{TemplateMap, bad_import};
use super::ty::{ClosureShape, List, TyKind};
use super::{Cx, TResult};
use crate::metadata::wire::Reader;
use crate::names::NONE;

/// The language items of each kind of generated body's protocol: a
/// future's, a generator's and a coroutine's ([`Cx::import_protocol`]).
pub(super) const PROTOCOLS: [&[&str]; 3] = [
    &["future_trait", "into_future", "Ready", "Pending"],
    &["iterator", "fused_iterator", "Some", "None"],
    &["coroutine", "coroutine_state"],
];

/// An imported closure record's file.
pub const IMPORTED: u32 = NONE;

/// A closure whose body template waits: its crate, entry and client
/// closure, and the template's offset in the entry.
pub(super) struct Pending {
    c: u32,
    entry: u32,
    id: u32,
    at: usize,
}

impl ClosureRec {
    /// Whether the closure is a provider's ([`IMPORTED`]).
    pub fn is_imported(&self) -> bool {
        self.file == IMPORTED
    }
}

impl Cx<'_> {
    /// The client closure of crate `c`'s closure entry `entry`, decoded
    /// at its first record; its body template waits in `state`. A
    /// refused entry stops the client (its enclosing template, refused
    /// too, names it alone).
    pub(super) fn import_closure(&mut self, c: u32, entry: u32) -> TResult<u32> {
        if let Some(&id) = self.out.decoding.closures.get(&(c, entry)) {
            return Ok(id);
        }
        let k = self.k;
        let mut r = k
            .imported
            .artifact(c)
            .closure(entry)
            .map_err(|_| bad_import())?;
        if read(&mut r, Reader::u8)? != 1 {
            crate::diag::give_up(read(&mut r, Reader::str)?);
        }
        let (krate, ordinal) = (read(&mut r, Reader::u32)?, read(&mut r, Reader::u32)?);
        let def = k.imported.def_in(c, krate, ordinal);
        let index = read(&mut r, Reader::u32)?;
        let depth = read(&mut r, Reader::u32)?;
        let kind = read(&mut r, Reader::u8)?;
        let copy_fields = read(&mut r, Reader::bool)?;
        let flavor = read(&mut r, Reader::u8)?;
        let of_fn = flavor & super::generated::FUNCTION_BODY != 0;
        let inherits = flavor & super::generated::INHERITS != 0;
        let flavor = flavor & !(super::generated::FUNCTION_BODY | super::generated::INHERITS);
        let is_async = flavor == super::generated::ASYNC_CLOSURE;
        let generated = Generated::of_flavor(if is_async { 0 } else { flavor });
        let generated = generated.ok_or_else(bad_import)?;
        let yields = read(&mut r, Reader::u32)?;
        let mut futures = [0; 2];
        for future in futures.iter_mut().filter(|_| is_async) {
            *future = read(&mut r, Reader::u32)?;
        }
        let captures = r.count(1).map_err(|_| bad_import())?;
        if kind > 2 {
            return Err(bad_import());
        }
        if let Some(kind) = generated {
            self.import_protocol(kind)?;
        }
        let id = self.out.closures.recs.len() as u32;
        self.out.decoding.closures.insert((c, entry), id);
        self.out.closures.recs.push(ClosureRec {
            file: IMPORTED,
            node: NONE,
            body: NONE,
            def,
            is_move: false,
            is_const: false,
            captures: (0..captures).map(|_| counted()).collect(),
            fake_reads: Vec::new(),
            index,
            depth,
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
            of_fn,
            inherits,
            written: NONE,
        });
        let mut shape = ClosureShape {
            sig: NONE,
            fields: List::EMPTY,
            identity: List::EMPTY,
            kind,
            ty: NONE,
            call: NONE,
            copy_fields,
            generated,
            yields: NONE,
            futures: None,
            maker: NONE,
            witnesses: None,
        };
        self.out.types.closures.push(shape);
        shape.sig = self.import_type(c, read(&mut r, Reader::u32)?)?;
        shape.fields = self.import_list(c, &mut r)?;
        shape.identity = self.import_list(c, &mut r)?;
        shape.ty = self.import_type(c, read(&mut r, Reader::u32)?)?;
        shape.call = self.import_type(c, read(&mut r, Reader::u32)?)?;
        if generated.is_some() {
            shape.witnesses = Some(self.import_list(c, &mut r)?);
        }
        if yields != crate::metadata::template::NO_DEF {
            shape.yields = self.import_type(c, yields)?;
        }
        if is_async {
            shape.futures = Some(self.import_futures(c, id, futures)?);
        }
        shape.maker = self.out.types.closures[id as usize].maker;
        self.out.types.closures[id as usize] = shape;
        self.out.decoding.closure_templates.push(Pending {
            c,
            entry,
            id,
            at: r.pos(),
        });
        Ok(id)
    }

    /// A counted list of crate `c`'s type records.
    fn import_list(&mut self, c: u32, r: &mut Reader<'_>) -> TResult<List> {
        let n = r.count(4).map_err(|_| bad_import())?;
        let mut items = Vec::with_capacity(n as usize);
        for _ in 0..n {
            items.push(self.import_type(c, read(r, Reader::u32)?)?);
        }
        Ok(self.out.types.intern_list(&items))
    }

    /// The futures of crate `c`'s async closure `id`, whose types are
    /// entries `types` (PA44).
    fn import_futures(&mut self, c: u32, id: u32, types: [u32; 2]) -> TResult<Futures> {
        let mut made = [NONE; 2];
        for (future, ty) in made.iter_mut().zip(types) {
            let ty = self.import_type(c, ty)?;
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
    /// answers with that trait's result enum (PA43).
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
        let k = self.k;
        let mut r = k
            .imported
            .artifact(p.c)
            .closure(p.entry)
            .map_err(|_| bad_import())?;
        r.advance_to(p.at).map_err(|_| bad_import())?;
        let def = self.out.closures.recs[p.id as usize].def;
        let mut d = TemplateMap { cx: self, c: p.c };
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

fn read<'a, T>(
    r: &mut Reader<'a>,
    f: fn(&mut Reader<'a>) -> crate::metadata::wire::WResult<T>,
) -> TResult<T> {
    f(r).map_err(|_| bad_import())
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
