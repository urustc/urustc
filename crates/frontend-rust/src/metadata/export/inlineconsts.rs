//! The inline constants (`const { .. }`) of a crate's templates: a client
//! evaluates each at compile time for its own instances, so each travels
//! as a constant declaration of its own, nameless, after the published
//! ones ([`crate::metadata::HEAD_INLINE_CONST`]): over its holder's
//! parameters, its value if the provider evaluated it, else its block's
//! template. A providing crate writes one when a template names it, so none
//! of a body that no client sees.

use super::discovery::{INLINE, Stale};
use super::{Encoder, Refused, scalar_const};
use crate::metadata::wire::Writer;
use crate::metadata::{DeclKind, HEAD_INLINE_CONST, HEAD_VALUE, Head, ROOT};
use crate::names::{DefKind, NONE};

/// What one says until it is written.
const UNBUILT: Refused = "inline constants outside body templates in crate metadata";

impl Encoder<'_> {
    /// Writes all inline constants, in their order, for a crate whose text
    /// numbers them so (the profiles that do not provide). A constant inside
    /// another follows it and is encoded before it: what refuses the inner
    /// one refuses the outer.
    pub(super) fn inline_constants(&mut self) {
        let count = self.bodies.map_or(0, |t| t.bodies.inlines.len()) as u32;
        if self.typed.declarations.is_none() {
            self.inlines = vec![(DeclKind::Opaque, Vec::new()); count as usize];
            self.inline_entry = (0..count).map(|index| (index, index)).collect();
            for index in (0..count).rev() {
                self.inlines[index as usize] = self.inline_record((index, index));
            }
        }
    }

    /// Encodes the `stale` ones again.
    pub(super) fn renew_inlines(&mut self, stale: &Stale) {
        let written = self
            .inline_entry
            .iter()
            .map(|(&index, &entry)| (index, entry));
        let mut again: Vec<(u32, u32)> = written
            .filter(|&(index, _)| stale.contains(INLINE | index))
            .collect();
        again.sort_unstable();
        for (index, entry) in again.into_iter().rev() {
            self.inlines[entry as usize] = self.inline_record((index, entry));
        }
    }

    fn inline_record(&mut self, (index, entry): (u32, u32)) -> (DeclKind, Vec<u8>) {
        let mut w = Writer::default();
        // It is a declaration, wherever it is named.
        let named = self.named.take();
        // Its queries apart from those of the declaration that names it.
        let outer = std::mem::take(&mut *self.queried.borrow_mut());
        let kind = match self.inline_constant(&mut w, (index, entry)) {
            Ok(()) => DeclKind::Const,
            Err(missing) => {
                self.inline_refused.insert(index, missing);
                w.buf.clear();
                w.str(missing);
                DeclKind::Opaque
            }
        };
        let queries = std::mem::replace(&mut *self.queried.borrow_mut(), outer);
        self.note_part(INLINE | index, queries);
        self.named = named;
        (kind, w.buf)
    }

    fn inline_constant(
        &mut self,
        w: &mut Writer,
        (index, entry): (u32, u32),
    ) -> Result<(), Refused> {
        let templates = self.bodies.filter(|_| self.whole).ok_or(UNBUILT)?;
        let inline = templates.bodies.inlines[index as usize];
        if inline.body == NONE {
            return Err(UNBUILT);
        }
        let lowered = self.lowered;
        let ty = templates.bodies.bodies[inline.body as usize].result;
        let def = self.k.defs.len() as u32 + index;
        let value = lowered.constants.get(&def);
        let value = value.filter(|_| scalar_const(ty));
        if value.is_none() {
            let key = (self.published.ordinal.count + entry, 0);
            self.body(key, |e, w| {
                e.body_template(w, templates, inline.body as usize)
            })?;
        }
        // A body's type: its regions are erased, as its template's.
        let erase = std::mem::replace(&mut self.erase, true);
        let encoded = self.encode(ty);
        self.erase = false;
        w.u32(encoded?);
        match value {
            Some(value) => {
                w.u8(1);
                w.bytes(value);
            }
            None => w.u8(0),
        }
        w.u8(u8::from(value.is_none()));
        let params = self.type_params(inline.holder, lowered);
        self.erase = erase;
        crate::metadata::write_params(w, &params?);
        crate::metadata::nominal::write_item_regions(w, &Default::default());
        w.u8(0);
        Ok(())
    }

    /// Inline constant `index`'s declaration, for the templates, written when
    /// the first one names it.
    pub(super) fn inline_const(&mut self, index: u32) -> Result<(u32, u32), Refused> {
        self.ask_part(INLINE | index);
        if let Some(&missing) = self.inline_refused.get(&index) {
            return Err(missing);
        }
        let first = self.published.ordinal.count;
        if let Some(&entry) = self.inline_entry.get(&index) {
            return Ok((0, first + entry));
        }
        let entry = self.inlines.len() as u32;
        if self.whole {
            self.inline_entry.insert(index, entry);
            self.inlines.push((DeclKind::Opaque, Vec::new()));
            self.inlines[entry as usize] = self.inline_record((index, entry));
            if let Some(&missing) = self.inline_refused.get(&index) {
                return Err(missing);
            }
        }
        Ok((0, first + entry))
    }

    /// The head of inline constant declaration `at` ([`Encoder::heads`]).
    pub(super) fn inline_head(&self, (kind, payload): (DeclKind, u32), name: u32) -> Head {
        let mut head = Head::new(kind, name, ROOT, payload);
        head.flags = HEAD_VALUE;
        head.sub = match kind {
            DeclKind::Opaque => super::listed(&crate::metadata::OPAQUE_KINDS, DefKind::Const),
            _ => HEAD_INLINE_CONST,
        };
        head
    }
}
