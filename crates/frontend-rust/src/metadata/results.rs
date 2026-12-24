//! Functions' opaque results (version 41 trait methods', 46 any's).
//!
//! An opaque result is an interface: a client may use the bounds and the
//! captures that `fn items(&self) -> impl Iterator<Item = u8>` declares,
//! and what its body returns only where a caller in the same crate could
//! (its auto traits, its layout). So the record keeps the declaration
//! beside the hidden type. A trait method has no hidden type until an
//! implementation is selected. A client states each declaration again as
//! its own ([`crate::types::Cx`]'s import) and uses it as one it wrote.

use super::wire::{Malformed, Reader, WResult, Writer};
use super::{Artifact, BAD_TYPE, PredRecord, TypeRecord};

/// A function's `impl Trait` (or `async fn`) result: a use reads its
/// bounds. A trait method's is refined by its implementations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultRecord {
    /// Its application over the function's lifetimes and parameters, a
    /// [`TypeRecord::Opaque`].
    pub app: u32,
    /// Its built-in bounds ([`crate::types::adt::COPY`] and the others).
    pub bits: u8,
    /// Its trait bounds, each followed by its equalities.
    pub preds: Vec<PredRecord>,
    /// Its quantified bounds: each one's lifetime count and range of
    /// `preds`.
    pub quantified: Vec<(u32, u32, u32)>,
    /// Its lifetime bounds (raw regions).
    pub outlives: Vec<u32>,
    /// The body's result in its place, with its lifetimes and naming no
    /// other function's: a trait method's default body's.
    pub hidden: Option<u32>,
}

/// Reads a function's opaque results.
pub(super) fn read(r: &mut Reader<'_>) -> WResult<Vec<ResultRecord>> {
    let n = r.count(22)?;
    let result = |r: &mut Reader<'_>| -> WResult<ResultRecord> {
        let (app, bits) = (r.u32()?, r.u8()?);
        let preds = super::read_preds(r)?;
        let count = r.count(12)?;
        let quantified = (0..count)
            .map(|_| Ok((r.u32()?, r.u32()?, r.u32()?)))
            .collect::<WResult<Vec<_>>>()?;
        let within = |&(_, from, to): &(u32, u32, u32)| from <= to && to as usize <= preds.len();
        if !quantified.iter().all(within) {
            return Err(Malformed("invalid metadata opaque result"));
        }
        Ok(ResultRecord {
            app,
            bits,
            preds,
            quantified,
            outlives: super::read_regions(r)?,
            hidden: if r.bool()? { Some(r.u32()?) } else { None },
        })
    };
    (0..n).map(|_| result(r)).collect()
}

/// Writes a function's opaque results as [`read`] reads them.
pub fn write(w: &mut Writer, results: &[ResultRecord]) {
    w.u32(results.len() as u32);
    for result in results {
        w.u32(result.app);
        w.u8(result.bits);
        super::write_preds(w, &result.preds);
        w.u32(result.quantified.len() as u32);
        for &(count, from, to) in &result.quantified {
            [count, from, to].into_iter().for_each(|word| w.u32(word));
        }
        super::write_regions(w, &result.outlives);
        w.u8(u8::from(result.hidden.is_some()));
        result.hidden.into_iter().for_each(|t| w.u32(t));
    }
}

impl Artifact {
    /// Checks the opaque results of the function at `ordinal`: each
    /// one's application names it, and its types are records.
    pub(super) fn check_results(&self, ordinal: u32, results: &[ResultRecord]) -> WResult<()> {
        let ntypes = self.type_count();
        for (at, result) in (0u32..).zip(results) {
            let own = matches!(
                self.type_record(result.app),
                Ok(TypeRecord::Opaque { krate: 0, ordinal: o, index, .. })
                    if (o, index) == (ordinal, at)
            );
            let types = (result.preds.iter().flat_map(|p| p.targs.iter()))
                .chain(&result.hidden)
                .all(|&t| t < ntypes);
            if !own || !types {
                return Err(BAD_TYPE);
            }
        }
        Ok(())
    }
}
