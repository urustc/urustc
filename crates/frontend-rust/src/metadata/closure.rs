//! The record of a closure among its crate's bodies ([`super::bodies`]).

use super::bodies::Body;
use super::wire::{Malformed, Reader, WResult};
use crate::types::generated::{ASYNC_CLOSURE, FUNCTION_BODY, Generated, INHERITS};

const BAD: Malformed = Malformed("invalid metadata closure");

/// A closure's record. The types are the body's.
pub struct ClosureRecord {
    /// The declaration that holds it.
    pub owner: (u32, u32),
    pub index: u32,
    pub depth: u32,
    pub kind: u8,
    pub copy_fields: bool,
    pub of_fn: bool,
    pub inherits: bool,
    pub generated: Option<Generated>,
    /// What it yields, or [`super::template::NO_DEF`].
    pub yields: u32,
    /// An async closure's futures.
    pub futures: Option<[u32; 2]>,
    pub captures: u32,
    pub sig: u32,
    pub fields: Vec<u32>,
    pub identity: Vec<u32>,
    pub ty: u32,
    pub call: u32,
    /// What a generated body's suspensions hold.
    pub witnesses: Option<Vec<u32>>,
    /// Where its template starts.
    pub template: usize,
}

impl ClosureRecord {
    /// The record that `body` is, or why there is none.
    pub fn read(body: &Body) -> WResult<Result<ClosureRecord, &str>> {
        let mut r = Reader::new(&body.bytes, body.start);
        if r.u8()? != 1 {
            return r.str().map(Err);
        }
        let types = |r: &mut Reader<'_>| {
            let n = r.count(4)?;
            r.list(n, Reader::u32)
        };
        let owner = (r.u32()?, r.u32()?);
        let (index, depth) = (r.u32()?, r.u32()?);
        let (kind, copy_fields, flavor) = (r.u8()?, r.bool()?, r.u8()?);
        let is_async = flavor & !(FUNCTION_BODY | INHERITS) == ASYNC_CLOSURE;
        let generated = match flavor & !(FUNCTION_BODY | INHERITS) {
            ASYNC_CLOSURE => None,
            flavor => Generated::of_flavor(flavor).ok_or(BAD)?,
        };
        if kind > 2 {
            return Err(BAD);
        }
        Ok(Ok(ClosureRecord {
            owner,
            index,
            depth,
            kind,
            copy_fields,
            of_fn: flavor & FUNCTION_BODY != 0,
            inherits: flavor & INHERITS != 0,
            generated,
            yields: r.u32()?,
            futures: match is_async {
                true => Some([r.u32()?, r.u32()?]),
                false => None,
            },
            captures: r.count(1)?,
            sig: r.u32()?,
            fields: types(&mut r)?,
            identity: types(&mut r)?,
            ty: r.u32()?,
            call: r.u32()?,
            witnesses: match generated {
                Some(_) => Some(types(&mut r)?),
                None => None,
            },
            template: r.pos(),
        }))
    }
}
