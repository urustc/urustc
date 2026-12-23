//! The inline constants (`const { .. }`) of a crate's templates: a client
//! evaluates each at compile time for its own instances, so each travels
//! as a constant declaration of its own, nameless, after the published
//! ones ([`crate::metadata::HEAD_INLINE_CONST`]): over its holder's
//! parameters, its value if the provider evaluated it, else its block's
//! template.

use super::discovery::{INLINE, Stale};
use super::{DeclCtx, Encoder, Refused, scalar_const};
use crate::metadata::wire::Writer;
use crate::metadata::{DeclKind, HEAD_INLINE_CONST, HEAD_VALUE, Head, ROOT};
use crate::names::{DefKind, NONE};

impl Encoder<'_> {
    /// The inline constants' kinds and payloads, in their order. A
    /// constant inside another follows it and is encoded before it: what
    /// refuses the inner one refuses the outer.
    pub(super) fn inline_constants(&mut self, ctx: &DeclCtx<'_>) -> Vec<(DeclKind, Vec<u8>)> {
        let count = self.bodies.map_or(0, |t| t.bodies.inlines.len());
        let mut out: Vec<_> = (0..count as u32)
            .rev()
            .map(|index| self.inline_record(index, ctx))
            .collect();
        out.reverse();
        out
    }

    /// Encodes the `stale` ones of the `inlines` again.
    pub(super) fn renew_inlines(
        &mut self,
        ctx: &DeclCtx<'_>,
        stale: &Stale,
        inlines: &mut [(DeclKind, Vec<u8>)],
    ) {
        for (index, record) in inlines.iter_mut().enumerate().rev() {
            if stale.contains(INLINE | index as u32) {
                *record = self.inline_record(index as u32, ctx);
            }
        }
    }

    fn inline_record(&mut self, index: u32, ctx: &DeclCtx<'_>) -> (DeclKind, Vec<u8>) {
        let mut w = Writer::default();
        self.queried.borrow_mut().clear();
        let kind = match self.inline_constant(&mut w, index, ctx) {
            Ok(()) => DeclKind::Const,
            Err(missing) => {
                self.inline_refused.insert(index, missing);
                w.buf.clear();
                w.str(missing);
                DeclKind::Opaque
            }
        };
        let queries = std::mem::take(&mut *self.queried.borrow_mut());
        self.note_part(INLINE | index, queries);
        (kind, w.buf)
    }

    fn inline_constant(
        &mut self,
        w: &mut Writer,
        index: u32,
        ctx: &DeclCtx<'_>,
    ) -> Result<(), Refused> {
        const UNBUILT: Refused = "inline constants outside body templates in crate metadata";
        let templates = self.bodies.filter(|_| self.whole).ok_or(UNBUILT)?;
        let inline = templates.bodies.inlines[index as usize];
        if inline.body == NONE {
            return Err(UNBUILT);
        }
        let ty = templates.bodies.bodies[inline.body as usize].result;
        let def = self.k.defs.len() as u32 + index;
        let value = ctx.lowered.constants.get(&def);
        let value = value.filter(|_| scalar_const(ty));
        let init = match value {
            Some(_) => None,
            None => Some(self.const_template(templates, inline.body)?),
        };
        // A body's type: its regions are erased, as its template's.
        self.erase = true;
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
        match init {
            Some(at) => {
                w.u8(1);
                w.u32(at);
            }
            None => w.u8(0),
        }
        let params = self.type_params(inline.holder, ctx.lowered)?;
        crate::metadata::write_params(w, &params);
        crate::metadata::nominal::write_item_regions(w, &Default::default());
        w.u8(0);
        Ok(())
    }

    /// Inline constant `index`'s declaration, for the templates.
    pub(super) fn inline_const(&self, index: usize) -> Result<(u32, u32), Refused> {
        self.ask_part(INLINE | index as u32);
        match self.inline_refused.get(&(index as u32)) {
            Some(&missing) => Err(missing),
            None => Ok((0, (self.published.decls.len() + index) as u32)),
        }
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
