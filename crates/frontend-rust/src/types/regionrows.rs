//! A body's region-var rows among the crate's (PA20): the reference
//! lists the rows of a body checked during another's trait constant
//! path proof (a definition elaborated on demand, its const argument's
//! body) in creation order, between the open body's region-vars made
//! before and after it (`definition-readiness/paid-early-other-first`:
//! the path's `quantified-proof` region `'1`, the definition's const
//! argument's `'1`, then the member goal's `'2`; `loop114/q2`: with a
//! borrow's `'1` first). A body checked otherwise while another is open
//! (a constant's initializer an evaluation reads, `[0u8; K]`) lists its
//! rows first, as every nested body did before loop 114
//! (`audit/review117/rows_*`). The other kinds stay in body order.

use super::RegionRecord;
use super::body::Body;
use crate::names::FxMap;

impl Body<'_, '_> {
    /// Records region-var `record` of the body, with the number of the
    /// crate's rows when it was made.
    pub(super) fn push_var(&mut self, record: RegionRecord) {
        if let RegionRecord::Var { id, .. } = record {
            self.var_marks.push((id, self.cx.out.regions.len() as u32));
        }
        self.regions.push(record);
    }

    /// Makes the `inference` regions recorded from `first` on
    /// `annotation` ones: a known type instantiated rather than inferred.
    pub(super) fn annotated_from(&mut self, first: usize) {
        for record in &mut self.regions[first..] {
            if let RegionRecord::Var { origin, .. } = record {
                *origin = "annotation";
            }
        }
    }

    /// Appends the body's sorted rows to the crate's: the rows other
    /// bodies added during its path proofs ([`Body::proof_rows`]) each
    /// after the region-vars made before them, the other bodies' rows
    /// first. A body without such rows is appended as is.
    pub(super) fn publish_regions(&mut self) {
        let marks = std::mem::take(&mut self.var_marks);
        let mut proofs = std::mem::take(&mut self.proof_rows);
        // A proof inside another records its range first.
        proofs.sort_unstable();
        let out = &mut self.cx.out.regions;
        let len = out.len();
        let start = proofs.first().map_or(len, |&(from, _)| from as usize);
        if start >= len {
            out.append(&mut self.regions);
            return;
        }
        // Rows at or past `start`: those of a proof range in order
        // (`woven`, with their positions), the others kept first.
        let tail = out.split_off(start);
        let mut woven: Vec<(usize, RegionRecord)> = Vec::new();
        let mut ranges = proofs
            .iter()
            .map(|&(from, to)| (from as usize, to as usize))
            .peekable();
        for (k, row) in tail.into_iter().enumerate() {
            let at = start + k;
            while ranges.peek().is_some_and(|&(_, to)| to <= at) {
                ranges.next();
            }
            match ranges.peek() {
                Some(&(from, _)) if from <= at => woven.push((at, row)),
                _ => out.push(row),
            }
        }
        // A region remade after a rollback keeps its last mark.
        let at: FxMap<u32, usize> = marks.into_iter().map(|(id, m)| (id, m as usize)).collect();
        let mut woven = woven.into_iter().peekable();
        let mut rest = Vec::new();
        for record in std::mem::take(&mut self.regions) {
            let RegionRecord::Var { id, .. } = record else {
                rest.push(record);
                continue;
            };
            let mark = at.get(&id).copied().unwrap_or(len);
            while let Some((_, row)) = woven.next_if(|&(p, _)| p < mark) {
                out.push(row);
            }
            out.push(record);
        }
        out.extend(woven.map(|(_, row)| row));
        out.extend(rest);
    }
}
