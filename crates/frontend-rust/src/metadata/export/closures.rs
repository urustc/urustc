//! The closures section (version 26): each closure's shape and body
//! template, written as its type is first encoded.

use super::discovery::CLOSURE;
use super::{Encoder, Refused, Templates};
use crate::metadata::wire::Writer;
use crate::names::NONE;
use crate::types::generated::Generated;

/// What an entry that a later one replaced says.
pub(super) const STALE: Refused = "closures of undeclared items in crate metadata";

/// The entry of a closure that needs capability `missing`.
pub(super) fn refused(missing: Refused) -> Vec<u8> {
    let mut w = Writer::default();
    w.u8(0);
    w.str(missing);
    w.buf
}

impl Encoder<'_> {
    /// The closures section entry of closure `id` (version 26), written
    /// as its type is first encoded (its own records name it): its
    /// shape's records and its body template, else the capability it
    /// needs.
    pub(super) fn closure_entry(&mut self, id: u32) -> Result<u32, Refused> {
        self.ask_part(CLOSURE | id);
        if let Some(&missing) = self.closure_refused.get(&id) {
            return Err(missing);
        }
        if let Some(&entry) = self.closure_entry.get(&id) {
            return Ok(entry);
        }
        let (Some(t), Some(&at)) = (self.bodies, self.closure_body.get(&id)) else {
            return Err("closures outside body templates in crate metadata");
        };
        let entry = self.closures.len() as u32;
        self.closure_entry.insert(id, entry);
        self.closures.push(Vec::new());
        let erase = std::mem::replace(&mut self.erase, true);
        let mut w = Writer::default();
        // Its queries apart from those of the type being encoded.
        let outer = std::mem::take(&mut *self.queried.borrow_mut());
        let written = self.closure_record(&mut w, t, id, at as usize);
        let inner = std::mem::replace(&mut *self.queried.borrow_mut(), outer);
        self.note_part(CLOSURE | id, inner);
        self.erase = erase;
        if let Err(missing) = written {
            self.closure_refused.insert(id, missing);
            self.closures[entry as usize] = refused(missing);
            return Err(missing);
        }
        self.closures[entry as usize] = w.buf;
        Ok(entry)
    }

    fn closure_record(
        &mut self,
        w: &mut Writer,
        t: &Templates<'_>,
        id: u32,
        at: usize,
    ) -> Result<(), Refused> {
        let typed = self.typed;
        let rec = &typed.closures.recs[id as usize];
        let shape = typed.types.closures[id as usize];
        let (krate, ordinal) = self
            .identity_of(rec.def)
            .ok_or("closures of unpublished bodies in body templates")?;
        let sig = self.encode(shape.sig)?;
        let mut lists = [Vec::new(), Vec::new()];
        for (list, items) in lists.iter_mut().zip([shape.fields, shape.identity]) {
            for &t in typed.types.list(items) {
                list.push(self.encode(t)?);
            }
        }
        let (ty, call) = (self.encode(shape.ty)?, self.encode(shape.call)?);
        let yields = match shape.yields {
            NONE => crate::metadata::template::NO_DEF,
            yields => self.encode(yields)?,
        };
        let futures = match shape.futures {
            None => Vec::new(),
            Some(both) => {
                let both = [both.called, both.owning].map(|f| typed.types.closures[f as usize].ty);
                both.iter()
                    .map(|&t| self.encode(t))
                    .collect::<Result<Vec<u32>, _>>()?
            }
        };
        // What its suspensions hold, a generated body's (version 36).
        let mut held = Vec::new();
        if shape.generated.is_some() {
            let witnesses = shape.witnesses;
            let witnesses = witnesses.ok_or("unplanned suspensions in crate metadata")?;
            for &t in typed.types.list(witnesses) {
                held.push(self.encode(t)?);
            }
        }
        w.u8(1);
        w.u32(krate);
        w.u32(ordinal);
        w.u32(rec.index);
        let depths = (self.depths).get_or_init(|| crate::types::closure::nesting(self.k, typed));
        w.u32(depths[id as usize]);
        w.u8(shape.kind);
        w.u8(u8::from(shape.copy_fields));
        let flavor = match futures.is_empty() {
            true => Generated::flavor(shape.generated),
            false => crate::types::generated::ASYNC_CLOSURE,
        };
        let inherits = self.inherits(rec.file, rec.node);
        w.u8(flavor
            | (u8::from(rec.of_fn) * crate::types::generated::FUNCTION_BODY)
            | (u8::from(inherits) * crate::types::generated::INHERITS));
        w.u32(yields);
        futures.iter().for_each(|&t| w.u32(t));
        w.u32(rec.captures.len() as u32);
        w.u32(sig);
        for list in &lists {
            w.u32(list.len() as u32);
            list.iter().for_each(|&t| w.u32(t));
        }
        w.u32(ty);
        w.u32(call);
        if shape.generated.is_some() {
            w.u32(held.len() as u32);
            held.iter().for_each(|&t| w.u32(t));
        }
        self.body_template(w, t, at)
    }

    /// Whether the closure at `node` of `file` checks overflow as its
    /// client does.
    pub(super) fn inherits(&self, file: u32, node: u32) -> bool {
        let node = crate::syntax::NodeId::from_index(node);
        self.inheriting.is_some_and(|marked| {
            let source = self.k.files.get(file as usize);
            source.is_some_and(|s| marked.contains_key(&(file, s.ast.node(node).span.lo)))
        })
    }
}
