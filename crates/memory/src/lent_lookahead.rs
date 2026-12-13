//! Single-token lookahead over producers that lend lifetime-carrying token
//! records.
//!
//! A [`LentRecordCursor`] lends, for each successful demand, a shared
//! [`PackedTokenRecord`] whose spelling bytes and identifier are borrows
//! carrying the lifetime of that demand. Safe code cannot implement it with
//! a record that outlives what it borrows. [`LentLookahead`] is the
//! post-tokenizer's input cursor: it reads the demanded record, may keep it
//! as the one retained lookahead, and hands it back at the next demand
//! without asking the producer again.
//!
//! The cursor keeps the raw identity of the producer it borrows exclusively
//! for 'a, and a raw pointer to the last record the producer lent. That
//! pointer stays valid until the producer is next touched: the producer is
//! reached only through this cursor for 'a, a shared reference returned from
//! `next_lent(&mut self)` may not be changed through any other path (the
//! record is `Copy`, so it holds no `UnsafeCell`, and every other access to
//! its storage needs the producer itself), and the storage cannot be freed
//! while the producer is borrowed. Every record view the cursor gives out is
//! bounded by a borrow of the cursor (or of one demand), so it ends before
//! the next producer demand.
//!
//! [`RawTokenRecord::lend_within`] turns a raw C++-layout record into a lent
//! record after checking its spelling against live byte regions.
//!
//! ```
//! use urc_memory::arena_slice::{PackedBytes, PackedFlatHead, PackedFlatTail, PackedTokenRecord};
//! use urc_memory::lent_lookahead::{LentLookahead, LentRecordCursor};
//!
//! type Rec<'a> = PackedTokenRecord<'a, PackedFlatHead<u8>, u32, PackedFlatTail>;
//! fn rec(kind: u8, bytes: &[u8]) -> Rec<'_> {
//!     let head = PackedFlatHead { kind, flags: 0, punctuator: 0, spelling_flags: 0, begin: 0, end: 0 };
//!     PackedTokenRecord {
//!         span: PackedBytes::new(head, bytes),
//!         identifier: None,
//!         tail: PackedFlatTail { hide_set: 0, origin: 0 },
//!     }
//! }
//! // Each demand overwrites the producer's one current record.
//! struct Scratch { words: Vec<&'static [u8]>, next: usize, demands: u32, current: Rec<'static> }
//! impl LentRecordCursor for Scratch {
//!     type Head = PackedFlatHead<u8>;
//!     type Id = u32;
//!     type Tail = PackedFlatTail;
//!     type Failure = ();
//!     fn next_lent(&mut self) -> Result<&Rec<'_>, ()> {
//!         self.demands += 1;
//!         let word = *self.words.get(self.next).ok_or(())?;
//!         self.next += 1;
//!         self.current = rec(if word == b" " { 1 } else { 0 }, word);
//!         Ok(&self.current)
//!     }
//! }
//! let mut producer = Scratch { words: vec![b"a", b" ", b"b", b"c"], next: 0, demands: 0, current: rec(0, b"") };
//! let mut cursor = LentLookahead::new(&mut producer);
//! let skip = |r: &Rec<'_>| r.span.head.kind == 1;
//! let first = cursor.demand_skipping(skip, |e| e).unwrap();
//! assert_eq!(first.read().span.bytes(), b"a");
//! let sequence = first.into_sequence().advance_skipping(skip, |e| e).unwrap();
//! assert_eq!(sequence.read().span.bytes(), b"b");
//! sequence.retain_lookahead();
//! // The retained record comes back without another producer demand.
//! assert_eq!(cursor.demand_skipping(skip, |e| e).unwrap().read().span.bytes(), b"b");
//! assert_eq!(cursor.demand_skipping(skip, |e| e).unwrap().read().span.bytes(), b"c");
//! assert!(cursor.demand_skipping(skip, |e| e).is_err());
//! drop(cursor);
//! assert_eq!(producer.demands, 5);
//! ```
//!
//! A producer cannot lend a record that borrows a buffer it frees:
//!
//! ```compile_fail,E0597
//! use urc_memory::arena_slice::{PackedBytes, PackedFlatHead, PackedFlatTail, PackedTokenRecord};
//! use urc_memory::lent_lookahead::LentRecordCursor;
//! type Rec<'a> = PackedTokenRecord<'a, PackedFlatHead<u8>, u32, PackedFlatTail>;
//! struct P<'a> { current: Rec<'a> }
//! impl<'a> LentRecordCursor for P<'a> {
//!     type Head = PackedFlatHead<u8>;
//!     type Id = u32;
//!     type Tail = PackedFlatTail;
//!     type Failure = ();
//!     fn next_lent(&mut self) -> Result<&Rec<'_>, ()> {
//!         let local = vec![b'x'];
//!         self.current.span = PackedBytes::new(self.current.span.head, &local);
//!         Ok(&self.current)
//!     }
//! }
//! ```
//!
//! A read cannot outlive its demand: the next demand needs the cursor back.
//!
//! ```compile_fail,E0499
//! use urc_memory::arena_slice::{PackedBytes, PackedFlatHead, PackedFlatTail, PackedTokenRecord};
//! use urc_memory::lent_lookahead::{LentLookahead, LentRecordCursor};
//! type Rec<'a> = PackedTokenRecord<'a, PackedFlatHead<u8>, u32, PackedFlatTail>;
//! struct P(Rec<'static>);
//! impl LentRecordCursor for P {
//!     type Head = PackedFlatHead<u8>;
//!     type Id = u32;
//!     type Tail = PackedFlatTail;
//!     type Failure = ();
//!     fn next_lent(&mut self) -> Result<&Rec<'_>, ()> { Ok(&self.0) }
//! }
//! fn run(p: &mut P) {
//!     let mut cursor = LentLookahead::new(p);
//!     let first = cursor.demand_skipping(|_| false, |e| e).unwrap();
//!     let bytes = first.read().span.bytes();
//!     let _second = cursor.demand_skipping(|_| false, |e| e);
//!     assert_eq!(bytes, b"");
//! }
//! ```
//!
//! A demand's record kept with `into_read` still blocks the next demand:
//!
//! ```compile_fail,E0499
//! use urc_memory::arena_slice::{PackedBytes, PackedFlatHead, PackedFlatTail, PackedTokenRecord};
//! use urc_memory::lent_lookahead::{LentLookahead, LentRecordCursor};
//! type Rec<'a> = PackedTokenRecord<'a, PackedFlatHead<u8>, u32, PackedFlatTail>;
//! struct P(Rec<'static>);
//! impl LentRecordCursor for P {
//!     type Head = PackedFlatHead<u8>;
//!     type Id = u32;
//!     type Tail = PackedFlatTail;
//!     type Failure = ();
//!     fn next_lent(&mut self) -> Result<&Rec<'_>, ()> { Ok(&self.0) }
//! }
//! fn run(p: &mut P) {
//!     let mut cursor = LentLookahead::new(p);
//!     let kept = cursor.demand_skipping(|_| false, |e| e).unwrap().into_read();
//!     let _second = cursor.demand_skipping(|_| false, |e| e);
//!     assert_eq!(kept.span.bytes(), b"");
//! }
//! ```
//!
//! After a failed advance nothing is left to read:
//!
//! ```compile_fail,E0382
//! use urc_memory::arena_slice::{PackedBytes, PackedFlatHead, PackedFlatTail, PackedTokenRecord};
//! use urc_memory::lent_lookahead::{LentLookahead, LentRecordCursor};
//! type Rec<'a> = PackedTokenRecord<'a, PackedFlatHead<u8>, u32, PackedFlatTail>;
//! struct P(Rec<'static>);
//! impl LentRecordCursor for P {
//!     type Head = PackedFlatHead<u8>;
//!     type Id = u32;
//!     type Tail = PackedFlatTail;
//!     type Failure = ();
//!     fn next_lent(&mut self) -> Result<&Rec<'_>, ()> { Err(()) }
//! }
//! fn run(p: &mut P) {
//!     let mut cursor = LentLookahead::new(p);
//!     let sequence = cursor.demand_skipping(|_| false, |e| e).unwrap().into_sequence();
//!     let _ = sequence.advance_skipping(|_| false, |e| e);
//!     let _stale = sequence.read();
//! }
//! ```
//!
//! The producer stays exclusively lent to its cursor:
//!
//! ```compile_fail,E0499
//! use urc_memory::arena_slice::{PackedBytes, PackedFlatHead, PackedFlatTail, PackedTokenRecord};
//! use urc_memory::lent_lookahead::{LentLookahead, LentRecordCursor};
//! type Rec<'a> = PackedTokenRecord<'a, PackedFlatHead<u8>, u32, PackedFlatTail>;
//! struct P(Rec<'static>);
//! impl LentRecordCursor for P {
//!     type Head = PackedFlatHead<u8>;
//!     type Id = u32;
//!     type Tail = PackedFlatTail;
//!     type Failure = ();
//!     fn next_lent(&mut self) -> Result<&Rec<'_>, ()> { Ok(&self.0) }
//! }
//! fn run(p: &mut P) {
//!     let mut cursor = LentLookahead::new(&mut *p);
//!     let _ = p.next_lent();
//!     let _ = cursor.demand_skipping(|_| false, |e| e);
//! }
//! ```
use crate::arena_slice::{PackedFlatHead, PackedFlatTail, PackedTokenRecord, RawTokenRecord};
use std::marker::PhantomData;
use std::ptr::NonNull;

/// A producer of lent token records. Each successful demand lends one
/// record, valid with everything it borrows until the next demand.
pub trait LentRecordCursor {
    type Head: Copy;
    type Id;
    type Tail: Copy;
    type Failure;

    fn next_lent(&mut self) -> Result<&LentRecord<'_, Self>, Self::Failure>;
}

/// The record type lent by `C`, at lifetime `'r`.
pub type LentRecord<'r, C> = PackedTokenRecord<
    'r,
    <C as LentRecordCursor>::Head,
    <C as LentRecordCursor>::Id,
    <C as LentRecordCursor>::Tail,
>;

/// Single-token lookahead over an exclusively borrowed [`LentRecordCursor`]:
/// 24 bytes for a trait-object producer, the size of the raw cursor it
/// replaces.
pub struct LentLookahead<'a, C: LentRecordCursor + ?Sized> {
    input: *mut C,
    lookahead: Option<NonNull<LentRecord<'a, C>>>,
    _loan: PhantomData<&'a mut C>,
}

/// One demanded record of a [`LentLookahead`].
pub struct LentDemand<'s, 'a, C: LentRecordCursor + ?Sized> {
    cursor: &'s mut LentLookahead<'a, C>,
    current: NonNull<LentRecord<'a, C>>,
}

/// A run of demanded records (adjacent string literals) of a
/// [`LentLookahead`]; only the current one is readable.
pub struct LentSequence<'s, 'a, C: LentRecordCursor + ?Sized> {
    cursor: &'s mut LentLookahead<'a, C>,
    current: NonNull<LentRecord<'a, C>>,
}

impl<'a, C: LentRecordCursor + ?Sized> LentLookahead<'a, C> {
    #[inline(always)]
    pub fn new(input: &'a mut C) -> Self {
        Self {
            input: std::ptr::from_mut(input),
            lookahead: None,
            _loan: PhantomData,
        }
    }

    #[inline(always)]
    fn pull_skipping<E>(
        &mut self,
        mut skip: impl FnMut(&LentRecord<'_, C>) -> bool,
        map_err: fn(C::Failure) -> E,
    ) -> Result<NonNull<LentRecord<'a, C>>, E> {
        loop {
            // SAFETY: `input` came from the `&'a mut C` that `new` took, so
            // the producer is live and reached only through this cursor for
            // 'a; nothing else reaches it during this demand. No view of an earlier record is live:
            // every one borrows the cursor or a demand of it, and this call
            // has `&mut self`.
            let record = match unsafe { (&mut *self.input).next_lent() } {
                Ok(record) => record,
                Err(error) => return Err(map_err(error)),
            };
            if !skip(record) {
                return Ok(NonNull::from(record).cast());
            }
        }
    }

    /// Demand the next record that `skip` does not reject, or take the
    /// retained lookahead without a producer demand.
    #[inline(always)]
    pub fn demand_skipping<E>(
        &mut self,
        skip: impl FnMut(&LentRecord<'_, C>) -> bool,
        map_err: fn(C::Failure) -> E,
    ) -> Result<LentDemand<'_, 'a, C>, E> {
        let current = match self.lookahead.take() {
            Some(saved) => saved,
            None => self.pull_skipping(skip, map_err)?,
        };
        Ok(LentDemand {
            cursor: self,
            current,
        })
    }
}

impl<'s, 'a, C: LentRecordCursor + ?Sized> LentDemand<'s, 'a, C> {
    #[inline(always)]
    pub fn read(&self) -> &LentRecord<'_, C> {
        // SAFETY: `current` is the record the producer lent last (a saved
        // lookahead is one, since no demand followed it). The producer is
        // untouched while this demand holds the cursor, and the view is
        // bounded by this borrow of the demand.
        unsafe { self.current.as_ref() }
    }

    /// End the demand and keep its record readable for the rest of the
    /// cursor loan `'s`, during which no other demand can start.
    #[inline(always)]
    pub fn into_read(self) -> &'s LentRecord<'s, C> {
        let Self { cursor, current } = self;
        let _loan: &'s mut LentLookahead<'a, C> = cursor;
        // SAFETY: as `read`, for all of 's: the demand held the cursor's
        // `'s` loan, which ends no earlier than the result, so the producer
        // stays untouched (no demand, retain or drop of the cursor) while
        // the record is readable.
        unsafe { current.as_ref() }
    }

    #[inline(always)]
    pub fn into_sequence(self) -> LentSequence<'s, 'a, C> {
        LentSequence {
            cursor: self.cursor,
            current: self.current,
        }
    }
}

impl<'s, 'a, C: LentRecordCursor + ?Sized> LentSequence<'s, 'a, C> {
    #[inline(always)]
    pub fn read(&self) -> &LentRecord<'_, C> {
        // SAFETY: as `LentDemand::read`: `current` is the last lent record
        // and the producer is untouched while this sequence holds the cursor.
        unsafe { self.current.as_ref() }
    }

    /// Demand the next record that `skip` does not reject. Consumes the
    /// sequence: a failed demand has ended the current record's loan, so
    /// only success hands a readable sequence back.
    #[inline(always)]
    pub fn advance_skipping<E>(
        mut self,
        skip: impl FnMut(&LentRecord<'_, C>) -> bool,
        map_err: fn(C::Failure) -> E,
    ) -> Result<Self, E> {
        self.current = self.cursor.pull_skipping(skip, map_err)?;
        Ok(self)
    }

    /// Keep the current record for the next demand.
    #[inline(always)]
    pub fn retain_lookahead(self) {
        self.cursor.lookahead = Some(self.current);
    }
}

type FlatRecord<'s, Kind, Id> = PackedTokenRecord<'s, PackedFlatHead<Kind>, Id, PackedFlatTail>;

/// The address of `record` as its layout-identical lent form. Reading
/// through it is sound only while the spelling and identifier are what
/// that form requires.
#[inline(always)]
fn flat_view<'r, Kind: Copy, Id>(
    record: &'r RawTokenRecord<Kind, Id>,
) -> *const FlatRecord<'r, Kind, Id> {
    const {
        assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1);
        assert!(size_of::<FlatRecord<'r, Kind, Id>>() == size_of::<RawTokenRecord<Kind, Id>>());
        assert!(align_of::<FlatRecord<'r, Kind, Id>>() == align_of::<RawTokenRecord<Kind, Id>>());
        // PackedBytes is `repr(C)` (head, len: u32, ptr), so with the
        // 12-byte flat head its length is at 12 and its pointer at 16,
        // where the raw record keeps `length` and `spelling`.
        assert!(size_of::<PackedFlatHead<Kind>>() == 12);
        assert!(size_of::<crate::arena_slice::PackedBytes<'r, PackedFlatHead<Kind>>>() == 24);
        assert!(std::mem::offset_of!(RawTokenRecord<Kind, Id>, length) == 12);
        assert!(std::mem::offset_of!(RawTokenRecord<Kind, Id>, spelling) == 16);
        assert!(
            std::mem::offset_of!(RawTokenRecord<Kind, Id>, identifier)
                == std::mem::offset_of!(FlatRecord<'r, Kind, Id>, identifier)
        );
        assert!(
            std::mem::offset_of!(RawTokenRecord<Kind, Id>, hide_set)
                == std::mem::offset_of!(FlatRecord<'r, Kind, Id>, tail)
                    + std::mem::offset_of!(PackedFlatTail, hide_set)
        );
        assert!(
            std::mem::offset_of!(RawTokenRecord<Kind, Id>, origin)
                == std::mem::offset_of!(FlatRecord<'r, Kind, Id>, tail)
                    + std::mem::offset_of!(PackedFlatTail, origin)
        );
    }
    std::ptr::from_ref(record).cast()
}

impl<Kind: Copy, Id> RawTokenRecord<Kind, Id> {
    /// Lend this C++-layout record as a lifetime-carrying record when it
    /// has no identifier and its spelling is null (an empty span that keeps
    /// `length` as a count) or lies inside one of `regions`. A nonnull
    /// spelling pointer is rewritten, at the same address, with the
    /// provenance of the region that contains it. Returns `None` otherwise;
    /// nothing is changed then.
    ///
    /// ```
    /// use urc_memory::arena_slice::RawTokenRecord;
    /// let source = b"int x;".to_vec();
    /// let scratch = b"y".to_vec();
    /// let mut record = RawTokenRecord::<u8, u32> {
    ///     kind: 3, flags: 0, punctuator: 0, spelling_flags: 0, begin: 4, end: 5,
    ///     length: 1, spelling: source[4..].as_ptr(), identifier: std::ptr::null_mut(),
    ///     hide_set: 0, origin: 0,
    /// };
    /// let lent = record.lend_within(&[&scratch, &source]).unwrap();
    /// assert_eq!(lent.span.bytes(), b"x");
    /// record.spelling = b"elsewhere".as_ptr();
    /// assert!(record.lend_within(&[&scratch, &source]).is_none());
    /// ```
    ///
    /// The lent record cannot outlive a region:
    ///
    /// ```compile_fail,E0505
    /// use urc_memory::arena_slice::RawTokenRecord;
    /// let source = b"x".to_vec();
    /// let mut record = RawTokenRecord::<u8, u32> {
    ///     kind: 3, flags: 0, punctuator: 0, spelling_flags: 0, begin: 0, end: 1,
    ///     length: 1, spelling: source.as_ptr(), identifier: std::ptr::null_mut(),
    ///     hide_set: 0, origin: 0,
    /// };
    /// let lent = record.lend_within(&[&source]).unwrap();
    /// drop(source);
    /// assert_eq!(lent.span.bytes(), b"x");
    /// ```
    #[inline]
    pub fn lend_within<'s>(
        &'s mut self,
        regions: &[&'s [u8]],
    ) -> Option<&'s FlatRecord<'s, Kind, Id>> {
        if !self.identifier.is_null() {
            return None;
        }
        if !self.spelling.is_null() {
            let length = self.length as usize;
            let address = self.spelling.addr();
            let (region, offset) = regions.iter().find_map(|region| {
                let offset = address.wrapping_sub(region.as_ptr().addr());
                (offset <= region.len() && length <= region.len() - offset)
                    .then_some((*region, offset))
            })?;
            self.spelling = region.as_ptr().wrapping_add(offset);
        }
        let record: &'s Self = self;
        // SAFETY: the two types have the same size, alignment and field
        // offsets (asserted in `flat_view`; `PackedTokenRecord::as_raw_ref`
        // asserts the same pairing for the opposite view),
        // `Option<NonNull<u8>>` and `Option<&Id>` have the nullable pointer
        // layouts of `*const u8` and `*mut Id`. The identifier is null (`None`). The spelling is either
        // null (an empty `PackedBytes` whose length is a count), or a nonnull
        // pointer with the provenance of a region borrowed for 's, its range
        // inside that region, so its bytes stay readable and unchanged for
        // 's. The record itself is borrowed for 's and only read through.
        Some(unsafe { &*flat_view(record) })
    }
}

#[cfg(test)]
mod tests {
    use super::{LentLookahead, LentRecord, LentRecordCursor};
    use crate::arena_slice::{
        PackedBytes, PackedFlatHead, PackedFlatTail, PackedTokenRecord, RawTokenRecord,
    };

    type Rec<'a> = PackedTokenRecord<'a, PackedFlatHead<u8>, u32, PackedFlatTail>;
    type Dyn<'a> = dyn LentRecordCursor<Head = PackedFlatHead<u8>, Id = u32, Tail = PackedFlatTail, Failure = u8>
        + 'a;

    const _: () = assert!(size_of::<LentLookahead<'static, Dyn<'static>>>() == 24);

    fn head(kind: u8, begin: u32) -> PackedFlatHead<u8> {
        PackedFlatHead {
            kind,
            flags: 0,
            punctuator: 0,
            spelling_flags: 0,
            begin,
            end: begin,
        }
    }

    /// Lends each word from its own scratch buffer, reallocating it on every
    /// demand, so a record read after the next demand would be dangling.
    struct Scratch {
        words: Vec<&'static [u8]>,
        next: usize,
        demands: u32,
        scratch: Vec<u8>,
        id: u32,
        record: RawTokenRecord<u8, u32>,
    }

    impl Scratch {
        fn new(words: Vec<&'static [u8]>) -> Self {
            Self {
                words,
                next: 0,
                demands: 0,
                scratch: Vec::new(),
                id: 7,
                record: RawTokenRecord {
                    kind: 0,
                    flags: 0,
                    punctuator: 0,
                    spelling_flags: 0,
                    begin: 0,
                    end: 0,
                    length: 0,
                    spelling: std::ptr::null(),
                    identifier: std::ptr::null_mut(),
                    hide_set: 0,
                    origin: 0,
                },
            }
        }
    }

    impl LentRecordCursor for Scratch {
        type Head = PackedFlatHead<u8>;
        type Id = u32;
        type Tail = PackedFlatTail;
        type Failure = u8;

        fn next_lent(&mut self) -> Result<&Rec<'_>, u8> {
            self.demands += 1;
            let Some(word) = self.words.get(self.next).copied() else {
                return Err(9);
            };
            self.next += 1;
            self.scratch = word.to_vec();
            self.record.kind = u8::from(word == b" ");
            self.record.begin = self.next as u32;
            self.record.length = word.len() as u32;
            self.record.spelling = self.scratch.as_ptr();
            let _ = self.id;
            Ok(self.record.lend_within(&[&self.scratch]).unwrap())
        }
    }

    fn space(record: &LentRecord<'_, Scratch>) -> bool {
        record.span.head.kind == 1
    }

    #[test]
    fn demand_skip_sequence_and_retained_lookahead() {
        let mut producer = Scratch::new(vec![b"\"a\"", b" ", b"\"b\"", b" ", b"x", b"y"]);
        let begin = {
            let mut cursor = LentLookahead::new(&mut producer);
            let first = cursor.demand_skipping(space, |e| e).unwrap();
            assert_eq!(first.read().span.bytes(), b"\"a\"");
            let begin = first.read().span.head.begin;
            let sequence = first.into_sequence();
            let sequence = sequence.advance_skipping(space, |e| e).unwrap();
            assert_eq!(sequence.read().span.bytes(), b"\"b\"");
            let sequence = sequence.advance_skipping(space, |e| e).unwrap();
            assert_eq!(sequence.read().span.bytes(), b"x");
            sequence.retain_lookahead();
            {
                let again = cursor.demand_skipping(space, |e| e).unwrap();
                assert_eq!(again.read().span.bytes(), b"x");
                assert_eq!(again.read().span.head.begin, 5);
            }
            assert_eq!(
                cursor
                    .demand_skipping(space, |e| e)
                    .unwrap()
                    .read()
                    .span
                    .bytes(),
                b"y"
            );
            assert_eq!(cursor.demand_skipping(space, |e| e).err(), Some(9));
            begin
        };
        assert_eq!((producer.demands, begin), (7, 1));
    }

    #[test]
    fn kept_record_outlives_its_demand() {
        let mut producer = Scratch::new(vec![b"k", b"l"]);
        {
            let mut cursor = LentLookahead::new(&mut producer);
            let kept = cursor.demand_skipping(space, |e| e).unwrap().into_read();
            assert_eq!((kept.span.bytes(), kept.span.head.begin), (&b"k"[..], 1));
            assert_eq!(
                cursor
                    .demand_skipping(space, |e| e)
                    .unwrap()
                    .read()
                    .span
                    .bytes(),
                b"l"
            );
        }
        assert_eq!(producer.demands, 2);
    }

    #[test]
    fn failed_advance_after_retain_free_demand() {
        let mut producer = Scratch::new(vec![b"\"a\""]);
        let mut cursor = LentLookahead::new(&mut producer);
        let sequence = cursor
            .demand_skipping(space, |e| e)
            .unwrap()
            .into_sequence();
        assert_eq!(sequence.advance_skipping(space, u32::from).err(), Some(9));
        assert_eq!(cursor.demand_skipping(space, |e| e).err(), Some(9));
    }

    /// A producer behind a trait object that lends records of a separate,
    /// longer-lived buffer, with identifiers.
    struct Stable<'t> {
        records: &'t [Rec<'t>],
        next: usize,
    }

    impl<'t> LentRecordCursor for Stable<'t> {
        type Head = PackedFlatHead<u8>;
        type Id = u32;
        type Tail = PackedFlatTail;
        type Failure = u8;

        fn next_lent(&mut self) -> Result<&Rec<'_>, u8> {
            let record = self.records.get(self.next).ok_or(3)?;
            self.next += 1;
            Ok(record)
        }
    }

    #[test]
    fn trait_object_producer_lends_identifiers() {
        let ids = [11u32, 12];
        let records = [
            Rec {
                span: PackedBytes::new(head(3, 0), b"x"),
                identifier: Some(&ids[0]),
                tail: PackedFlatTail {
                    hide_set: 0,
                    origin: 0,
                },
            },
            Rec {
                span: PackedBytes::new_count(head(13, 1), 4),
                identifier: None,
                tail: PackedFlatTail {
                    hide_set: 1,
                    origin: 2,
                },
            },
            Rec {
                span: PackedBytes::new(head(3, 2), b"y"),
                identifier: Some(&ids[1]),
                tail: PackedFlatTail {
                    hide_set: 0,
                    origin: 0,
                },
            },
        ];
        let mut producer = Stable {
            records: &records,
            next: 0,
        };
        let input: &mut Dyn<'_> = &mut producer;
        let mut cursor = LentLookahead::new(input);
        let mut seen = Vec::new();
        loop {
            let demand = match cursor.demand_skipping(|r| r.span.head.kind == 13, |e| e) {
                Ok(demand) => demand,
                Err(e) => {
                    assert_eq!(e, 3);
                    break;
                }
            };
            let record = demand.read();
            seen.push((record.span.bytes().to_vec(), record.identifier.copied()));
        }
        assert_eq!(seen, [(b"x".to_vec(), Some(11)), (b"y".to_vec(), Some(12))]);
    }

    #[test]
    fn lend_within_checks_regions_and_identifier() {
        let source = b"ab\0".to_vec();
        let scratch = b"cd".to_vec();
        let mut id = 5u32;
        let mut record = RawTokenRecord::<u8, u32> {
            kind: 3,
            flags: 1,
            punctuator: 2,
            spelling_flags: 4,
            begin: 8,
            end: 9,
            length: 1,
            spelling: source[1..].as_ptr(),
            identifier: std::ptr::null_mut(),
            hide_set: 6,
            origin: 7,
        };
        let lent = record.lend_within(&[&scratch, &source]).unwrap();
        assert_eq!(lent.span.bytes(), b"b");
        assert_eq!(
            (
                lent.span.head.kind,
                lent.span.head.flags,
                lent.span.head.end
            ),
            (3, 1, 9)
        );
        assert_eq!((lent.tail.hide_set, lent.tail.origin), (6, 7));
        assert!(lent.identifier.is_none());
        assert_eq!(lent.as_raw_ref().spelling, source[1..].as_ptr());
        // An empty spelling at the end of a region.
        record.length = 0;
        record.spelling = source.as_ptr().wrapping_add(3);
        assert_eq!(record.lend_within(&[&source]).unwrap().span.bytes(), b"");
        // A range that runs past the region.
        record.length = 3;
        record.spelling = source[1..].as_ptr();
        assert!(record.lend_within(&[&scratch, &source]).is_none());
        // Null and empty.
        record.length = 0;
        record.spelling = std::ptr::null();
        assert_eq!(record.lend_within(&[]).unwrap().span.bytes(), b"");
        // Null with a count.
        record.length = 4;
        let lent = record.lend_within(&[&source]).unwrap();
        assert_eq!((lent.span.bytes(), lent.as_raw_ref().length), (&b""[..], 4));
        record.length = 1;
        // An identifier is never lent.
        record.spelling = scratch.as_ptr();
        record.identifier = &raw mut id;
        assert!(record.lend_within(&[&scratch]).is_none());
        record.identifier = std::ptr::null_mut();
        assert_eq!(record.lend_within(&[&scratch]).unwrap().span.bytes(), b"c");
    }
}
