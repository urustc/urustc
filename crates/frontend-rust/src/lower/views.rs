//! The vtables of a crate compiled apart: one for each concrete type
//! and trait application, in the fixed form [`crate::monomorphization::views`]
//! describes, so that every crate reads a table alike.

use super::object::HEADER;
use super::{Lower, UNSUPPORTED};
use crate::lowered::{DataItem, Inst, Operand, TABLE, Ty};
use crate::types::ty::TyId;

impl Lower<'_> {
    /// The table an upcast from object `from` to `to` reads from vtable
    /// `table`, or `table` itself when it serves `to` too.
    pub(super) fn view_upcast(&mut self, table: Operand, (from, to): (TyId, TyId)) -> Operand {
        let entry = match self.mono.upcast_view(from, to) {
            Some(0) => return table,
            Some(view) => self.mono.view_entry(from, view),
            None => None,
        };
        let Some(entry) = entry else {
            let error = self.first_body_error(UNSUPPORTED);
            self.link_error.get_or_insert(error);
            return table;
        };
        let at = self.temp();
        let offset = self.p.int(u128::from(self.word_size() * (HEADER + entry)));
        self.emit(Inst::Index {
            dst: at,
            base: table,
            offset,
        });
        let dst = self.temp();
        self.emit(Inst::LoadPtr {
            dst,
            ty: Ty::Ptr,
            ptr: Operand::Temp(at),
        });
        Operand::Temp(dst)
    }

    /// The view of selected table `source` that is its concrete type's
    /// table for `object`.
    pub(super) fn view_for(&self, source: u32, object: TyId) -> u32 {
        let from = self.mono.tables[source as usize].object;
        self.mono.upcast_view(from, object).unwrap_or(0)
    }

    /// The table of view `view` of selected table `source`, queued to be
    /// built if new.
    pub(super) fn view_table(&mut self, source: u32, view: u32) -> u32 {
        let selected = &self.mono.tables[source as usize];
        let (concrete, object) = (selected.concrete, selected.object);
        let of = &self.mono.views[&object][view as usize];
        let key = (concrete, of.trait_def, of.args);
        if let Some(&id) = self.objects.views.get(&key) {
            return id;
        }
        let id = self.push_table((concrete, object), source, view);
        self.objects.views.insert(key, id);
        id
    }

    /// The upcast tables' entries of view `view` of selected table
    /// `source`.
    pub(super) fn push_views(&mut self, source: u32, view: u32) {
        let object = self.mono.tables[source as usize].object;
        for held in self.mono.views[&object][view as usize].supers.clone() {
            let global = TABLE + self.view_table(source, held);
            self.p.data.push(DataItem::Addr { global, addend: 0 });
        }
    }
}
