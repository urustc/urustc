//! Promoted borrows: a shared borrow of constant storage that the region
//! check promoted (rustc's `promote_consts`) still evaluates its
//! temporary for the source's effects and checks, but its address is a
//! read-only data global holding the value, evaluated over the body's
//! operand graph ([`super::consteval`]); references inside it address
//! their own objects. A value whose evaluation fails keeps its temporary's
//! address; a zero-sized one needs no evaluation. A promoted borrow of a
//! field or element of the temporary (rustc validates only the
//! candidate's base) forms those projections over the data global.

use super::aggr::{Addr, At};
use super::func::Frame;
use super::{LResult, Lower};
use crate::bodies::{Place, ProjKind, Rvalue, StmtKind};
use crate::lowered::{Inst, Operand};
use crate::names::node_key;

impl Lower<'_> {
    /// The data address of promoted borrow `node` of `place`, when the
    /// borrowed temporary's value evaluates.
    pub(super) fn promoted_address(
        &mut self,
        frame: Frame,
        place: Place,
        node: u32,
    ) -> LResult<Option<Operand>> {
        let Place::Temporary(t) = place else {
            return Ok(None);
        };
        if !self.promoted.contains_key(&node_key(frame.file, node)) {
            return Ok(None);
        }
        let Some(data) = self.promoted_data(frame, (t, node))? else {
            return Ok(None);
        };
        let dst = self.temp();
        self.emit(Inst::DataAddr { dst, data });
        Ok(Some(Operand::Temp(dst)))
    }

    /// The address of temporary `t` as the base of a promoted borrow's
    /// field and index projections (`thin-native/promoted-bounds`:
    /// `&[1,2][i]` checks `i`, then indexes the data global), when its
    /// value evaluates.
    pub(super) fn promoted_base(
        &mut self,
        frame: Frame,
        (t, node): (u32, u32),
    ) -> LResult<Option<At>> {
        if !self.f.promoted_bases[t as usize] {
            return Ok(None);
        }
        let ty = self.b.values[frame.values + t as usize].ty;
        let align = self.typed.layouts.get(ty).align;
        Ok(self.promoted_data(frame, (t, node))?.map(|data| At {
            addr: Addr::Global(data),
            align,
        }))
    }

    /// The read-only data global holding the value of temporary `t`,
    /// borrowed at `node`.
    fn promoted_data(&mut self, frame: Frame, (t, node): (u32, u32)) -> LResult<Option<u32>> {
        let ty = self.b.values[frame.values + t as usize].ty;
        let layout = self.typed.layouts.get(ty);
        if !layout.is_sized() {
            return Ok(None);
        }
        // A zero-sized value's backing holds nothing to evaluate (its
        // operands still ran for their effects).
        let value = if layout.size == 0 {
            super::consteval::Value::default()
        } else {
            match self.promoted_value(frame, (t, node))? {
                Some(value) => value,
                None => return Ok(None),
            }
        };
        Ok(Some(self.shared_global(value, ty)))
    }

    /// The temporaries at the root of a promoted borrow's field and index
    /// projections, among the body's executable statements.
    pub(super) fn mark_promoted_bases(&mut self, frame: Frame, values: usize) {
        let mut bases = std::mem::take(&mut self.f.promoted_bases);
        bases.clear();
        bases.resize(values, false);
        for &block in &self.f.order {
            let b = self.b.blocks[frame.blocks + block as usize];
            for stmt in &self.b.stmts[b.first as usize..b.end as usize] {
                let StmtKind::Value(v) = stmt.kind else {
                    continue;
                };
                let Rvalue::Borrow(mut place) = self.b.values[frame.values + v as usize].rvalue
                else {
                    continue;
                };
                if !matches!(place, Place::Projection(_))
                    || !self
                        .promoted
                        .contains_key(&node_key(frame.file, stmt.source))
                {
                    continue;
                }
                while let Place::Projection(p) = place {
                    let proj = self.b.projections[frame.projections + p as usize];
                    if matches!(proj.kind, ProjKind::Deref { .. }) {
                        break;
                    }
                    place = proj.base;
                }
                if let Place::Temporary(t) = place {
                    bases[t as usize] = true;
                }
            }
        }
        self.f.promoted_bases = bases;
    }
}
