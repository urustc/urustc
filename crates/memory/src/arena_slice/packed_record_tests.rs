use super::*;
use crate::arena_h::MonotonicArenaStorage;
use crate::arena_link::RequiredLink;

#[repr(C)]
#[derive(Clone, Copy)]
struct Head12 {
    a: u32,
    b: u32,
    c: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Tail8 {
    x: u32,
    y: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Flags5 {
    f: [u8; 5],
}

#[test]
fn packed_token_and_linked_triple_layouts_and_roundtrip() {
    assert_eq!(size_of::<PackedBytes<'static, Head12>>(), 24);
    assert_eq!(
        size_of::<PackedTokenRecord<'static, Head12, u64, Tail8>>(),
        40
    );
    assert_eq!(size_of::<StoredTokenRecord<Head12, u64, Tail8>>(), 40);
    assert_eq!(
        size_of::<
            StoredLinkedTriple<
                u64,
                [u32; 2],
                StoredTokenRecord<Head12, u64, Tail8>,
                u32,
                RequiredLink<u64>,
                u8,
                Flags5,
            >,
        >(),
        56
    );

    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let name = arena.alloc_node(77u64).unwrap();
    let p0 = arena.alloc_node(11u64).unwrap();
    let text = arena.copy_bytes_slice(b"hello").unwrap();
    let tok = PackedTokenRecord {
        span: PackedBytes::new(Head12 { a: 1, b: 2, c: 3 }, text),
        identifier: Some(p0.as_ref()),
        tail: Tail8 { x: 9, y: 10 },
    };
    let body = arena.copy_erased_slice(&[tok]).unwrap();
    let params = arena.copy_erased_slice(&[p0.as_ref()]).unwrap();
    let uses = arena.alloc_slice_fill(1, 3u8).unwrap();
    let record = arena
        .alloc_erased(PackedLinkedTriple::new(
            name.as_ref(),
            [100, 200],
            body,
            1,
            params,
            uses,
            Flags5 { f: [1, 0, 0, 1, 0] },
        ))
        .unwrap();
    assert_eq!(*record.name(), 77);
    assert_eq!(record.body().len(), 1);
    let unpacked = record.body()[0].unpack();
    assert_eq!(unpacked.span.bytes(), b"hello");
    assert_eq!(*unpacked.identifier.unwrap(), 11);
    assert_eq!(unpacked.tail.x, 9);
    assert_eq!(*record.params()[0].get(), 11);
    assert_eq!(record.uses(), &[3u8]);

    let counted = PackedBytes::new_count(Head12 { a: 4, b: 5, c: 6 }, 987_654);
    assert_eq!(counted.len(), 987_654);
    assert_eq!(counted.bytes(), b"");
    assert!(counted.as_ptr().is_null());
    let stored_counted = arena.alloc_erased(counted).unwrap();
    assert_eq!(stored_counted.unpack().len(), 987_654);
    assert_eq!(stored_counted.bytes(), b"");

    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct KindByte(u8);
    struct InteriorId {
        value: Cell<u32>,
    }
    let id = arena
        .alloc_node(InteriorId {
            value: Cell::new(42),
        })
        .unwrap();
    let flat = PackedTokenRecord {
        span: PackedBytes::new(
            PackedFlatHead {
                kind: KindByte(3),
                flags: 7,
                punctuator: 9,
                spelling_flags: 2,
                begin: 100,
                end: 105,
            },
            text,
        ),
        identifier: Some(id.as_ref()),
        tail: PackedFlatTail {
            hide_set: 11,
            origin: 13,
        },
    };
    let raw = flat.as_raw_ref();
    assert_eq!(raw.kind, KindByte(3));
    assert_eq!(raw.flags, 7);
    assert_eq!(raw.punctuator, 9);
    assert_eq!(raw.spelling_flags, 2);
    assert_eq!(raw.begin, 100);
    assert_eq!(raw.end, 105);
    assert_eq!(raw.length, 5);
    assert_eq!(raw.hide_set, 11);
    assert_eq!(raw.origin, 13);
    // SAFETY: `raw.spelling` points to the live arena `text` bytes, and
    // `raw.identifier` points to the live arena `InteriorId` whose mutable
    // field is wrapped in `Cell`.
    unsafe {
        assert_eq!(
            std::slice::from_raw_parts(raw.spelling, raw.length as usize),
            b"hello"
        );
        (*raw.identifier).value.set(99);
    }
    assert_eq!(id.as_ref().value.get(), 99);

    let source_buf = arena.copy_bytes_slice(b"abc+def").unwrap();
    let mut slot = LexerTokenSlot::<KindByte, InteriorId>::new(KindByte(0));
    slot.set_head(KindByte(9), 4, 3, 4);
    *slot.spelling_flags_mut() = 1;
    let lexed = slot.publish(&source_buf[3..4]);
    assert_eq!(lexed.as_packed_ref().span.bytes(), b"+");
    let mut out = flat;
    out.write_lexed_token_in_source(lexed, 2, source_buf, |_| Err(()))
        .unwrap();
    assert_eq!(out.span.bytes(), b"+");
    assert_eq!(out.span.head.flags, 2);
    assert_eq!(out.span.head.spelling_flags, 1);
    assert_eq!(out.tail.hide_set, 0);
    assert_eq!(out.tail.origin, 0);
    assert!(out.identifier.is_none());

    let dirty = b"spliced".to_vec();
    let lexed_dirty = slot.publish(&dirty);
    out.write_lexed_token_in_source(lexed_dirty, 1, source_buf, |b| arena.copy_bytes_slice(b))
        .unwrap();
    assert_eq!(out.span.bytes(), b"spliced");
    assert_ne!(out.span.as_ptr(), dirty.as_ptr());
    assert_eq!(out.span.head.flags, 1);

    let record = RawTokenRecord {
        kind: KindByte(9),
        flags: 0,
        punctuator: 4,
        spelling_flags: 1,
        begin: 3,
        end: 4,
        length: 1,
        spelling: source_buf[3..4].as_ptr(),
        identifier: std::ptr::null_mut(),
        hide_set: 99,
        origin: 5,
    };
    out.write_lexed_head(&record, 3);
    assert_eq!(out.span.head.flags, 3);
    assert_eq!(out.span.bytes(), b"");
    assert_eq!((out.tail.hide_set, out.tail.origin), (0, 5));
    assert!(out.identifier.is_none());

    // Exercise LookaheadCursor under Miri (both single demand and sequence lookahead).
    struct VecCursor {
        tokens: Vec<RawTokenRecord<KindByte, InteriorId>>,
        at: usize,
    }
    impl SpellingCursor for VecCursor {
        type Record = RawTokenRecord<KindByte, InteriorId>;
        type Failure = ();
        fn next_record(&mut self) -> Result<&Self::Record, Self::Failure> {
            let idx = self.at.min(self.tokens.len() - 1);
            self.at += 1;
            Ok(&self.tokens[idx])
        }
    }
    let s1 = b"\"a\"";
    let s2 = b" ";
    let s3 = b"\"b\"";
    let s4 = b"ident";
    let mk = |k: u8, b: &[u8], id: *mut InteriorId| RawTokenRecord {
        kind: KindByte(k),
        flags: 0,
        punctuator: 0,
        spelling_flags: 0,
        begin: 0,
        end: b.len() as u32,
        length: b.len() as u32,
        spelling: b.as_ptr(),
        identifier: id,
        hide_set: 0,
        origin: 0,
    };
    let mut vc = VecCursor {
        tokens: vec![
            mk(1, s1, std::ptr::null_mut()),
            mk(0, s2, std::ptr::null_mut()),
            mk(1, s3, std::ptr::null_mut()),
            mk(2, s4, std::ptr::from_ref(&*id).cast_mut()),
        ],
        at: 0,
    };
    let dyn_cursor: &mut dyn SpellingCursor<Record = RawTokenRecord<KindByte, InteriorId>, Failure = ()> =
        &mut vc;
    assert_eq!(
        size_of::<
            LookaheadCursor<
                '_,
                dyn SpellingCursor<Record = RawTokenRecord<KindByte, InteriorId>, Failure = ()>,
            >,
        >(),
        24
    );
    // SAFETY: `vc` holds static byte slices and a live arena `id_node`.
    let mut look = unsafe { LookaheadCursor::new(dyn_cursor) };
    let d = look.demand_skipping(|r| r.kind.0 == 0, |()| ()).unwrap();
    assert_eq!(d.read().bytes(), b"\"a\"");
    let seq = d.into_sequence();
    let seq = seq.advance_skipping(|r| r.kind.0 == 0, |()| ()).unwrap();
    assert_eq!(seq.read().bytes(), b"\"b\"");
    let seq = seq.advance_skipping(|r| r.kind.0 == 0, |()| ()).unwrap();
    assert_eq!(seq.read().bytes(), b"ident");
    seq.retain_lookahead();
    let d2 = look.demand_skipping(|r| r.kind.0 == 0, |()| ()).unwrap();
    assert_eq!(d2.read().bytes(), b"ident");
    assert_eq!(d2.read().identifier(true).unwrap().value.get(), 99);
}

#[test]
fn lexer_token_slot_lends_source_and_inline_scratch_under_miri() {
    #[repr(transparent)]
    #[derive(Clone, Copy)]
    struct Kind(u8);
    // Shaped like the C++ lexer: the scratch buffer is inline in the same
    // object as the token, the source image is outside it.
    struct Lexer<'a> {
        source: &'a [u8],
        scratch: [u8; 8],
        scratch_len: usize,
        token: LexerTokenSlot<Kind, u32>,
    }
    impl Lexer<'_> {
        fn clean(&mut self, begin: usize, end: usize) -> LexedToken<'_, Kind, u32> {
            self.token.set_head(Kind(1), 4, begin as u32, end as u32);
            *self.token.spelling_flags_mut() = 0;
            self.token.publish(&self.source[begin..end])
        }
        fn dirty(&mut self, text: &[u8]) -> LexedToken<'_, Kind, u32> {
            self.scratch[..text.len()].copy_from_slice(text);
            self.scratch_len = text.len();
            self.token.set_head(Kind(2), 0, 0, text.len() as u32);
            *self.token.spelling_flags_mut() |= 1;
            self.token.publish(&self.scratch[..self.scratch_len])
        }
    }
    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let source = arena.copy_bytes_slice(b"a+bc").unwrap();
    let mut lexer = Lexer {
        source,
        scratch: [0; 8],
        scratch_len: 0,
        token: LexerTokenSlot::new(Kind(0)),
    };
    let mut out = PackedTokenRecord {
        span: PackedBytes::new(
            PackedFlatHead {
                kind: Kind(0),
                flags: 0,
                punctuator: 0,
                spelling_flags: 0,
                begin: 0,
                end: 0,
            },
            b"",
        ),
        identifier: None::<&u32>,
        tail: PackedFlatTail {
            hide_set: 7,
            origin: 0,
        },
    };
    let lexed = lexer.clean(1, 2);
    assert_eq!((lexed.kind.0, lexed.begin, lexed.end), (1, 1, 2));
    assert_eq!(lexed.bytes(), b"+");
    assert_eq!(lexed.as_packed_ref().span.bytes(), b"+");
    out.write_lexed_token_in_source(lexed, 2, source, |_| Err(()))
        .unwrap();
    assert_eq!(out.span.bytes(), b"+");
    assert_eq!(out.span.as_ptr(), source[1..].as_ptr());
    assert_eq!(
        (
            out.span.head.flags,
            out.span.head.punctuator,
            out.tail.hide_set
        ),
        (2, 4, 0)
    );
    // An empty spelling at the end of the source is still a source slice.
    let lexed = lexer.clean(4, 4);
    out.write_lexed_token_in_source(lexed, 0, source, |_| Err(()))
        .unwrap();
    assert_eq!(out.span.as_ptr(), source.as_ptr().wrapping_add(4));
    // Scratch spellings live in the lexer itself and are copied out.
    let lexed = lexer.dirty(b"b\\c");
    assert_eq!((lexed.kind.0, lexed.spelling_flags), (2, 1));
    assert_eq!(lexed.bytes(), b"b\\c");
    out.write_lexed_token_in_source(lexed, 1, source, |b| arena.copy_bytes_slice(b))
        .unwrap();
    assert_eq!(out.span.bytes(), b"b\\c");
    let lexed = lexer.dirty(b"xy");
    assert_eq!(lexed.as_packed_ref().span.bytes(), b"xy");
    assert!(lexed.as_packed_ref().identifier.is_none());
    assert_eq!(out.span.bytes(), b"b\\c");
    // Moving the lexer after the loan leaves only an inert stale pointer.
    let mut moved = lexer;
    assert_eq!(moved.dirty(b"z").bytes(), b"z");
    assert_eq!(moved.token.record().length, 1);
}

#[test]
fn either_slice_variants_and_erasure_pass_miri() {
    assert_eq!(size_of::<EitherSliceDraft<'static, u32, u64>>(), 16);
    assert_eq!(align_of::<EitherSliceDraft<'static, u32, u64>>(), 8);
    assert_eq!(size_of::<EitherSlice<u32, u64>>(), 16);
    assert_eq!(align_of::<EitherSlice<u32, u64>>(), 8);

    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let left_data = arena.copy_slice(&[10u32, 20, 30]).unwrap();
    let right_data = arena.copy_slice(&[100u64, 200]).unwrap();

    let d_empty = EitherSliceDraft::<u32, u64>::empty();
    assert!(d_empty.is_empty());
    assert_eq!(d_empty.len(), 0);
    assert!(d_empty.as_left().is_none());
    assert!(d_empty.as_right().is_none());

    let d_left_empty = EitherSliceDraft::<u32, u64>::from_left(&[]);
    assert!(d_left_empty.is_empty());
    assert_eq!(d_left_empty.as_left(), Some(&[][..]));
    assert!(d_left_empty.as_right().is_none());

    let d_right_empty = EitherSliceDraft::<u32, u64>::from_right(&[]);
    assert!(d_right_empty.is_empty());
    assert!(d_right_empty.as_left().is_none());
    assert_eq!(d_right_empty.as_right(), Some(&[][..]));

    let d_left = EitherSliceDraft::<u32, u64>::from_left(left_data);
    let d_right = EitherSliceDraft::<u32, u64>::from_right(right_data);
    assert_eq!(d_left.len(), 3);
    assert_eq!(d_left.as_left(), Some(&[10, 20, 30][..]));
    assert!(d_left.as_right().is_none());
    assert_eq!(d_right.len(), 2);
    assert!(d_right.as_left().is_none());
    assert_eq!(d_right.as_right(), Some(&[100, 200][..]));

    let stored = arena
        .copy_erased_slice(&[d_empty, d_left_empty, d_right_empty, d_left, d_right])
        .unwrap();
    assert!(stored[0].as_left().is_none() && stored[0].as_right().is_none());
    assert_eq!(stored[1].as_left(), Some(&[][..]));
    assert_eq!(stored[2].as_right(), Some(&[][..]));
    assert_eq!(stored[3].to_draft().as_left(), Some(&[10, 20, 30][..]));
    assert_eq!(stored[4].to_draft().as_right(), Some(&[100, 200][..]));
}

#[test]
fn packed_ref_slice_extra2_derived_node_and_counted_byte_link_pass_miri() {
    use crate::arena_h::Arena;
    use crate::node::{DerivedNode, DraftVal};

    #[repr(C)]
    struct BaseExpr {
        kind: u8,
        location: u32,
    }
    impl Zeroed for BaseExpr {
        const ZEROED: Self = Self {
            kind: 0,
            location: 0,
        };
    }

    #[repr(C)]
    struct DerivedExpr {
        base: BaseExpr,
        payload: u64,
        extra_tag: u32,
    }
    impl Zeroed for DerivedExpr {
        const ZEROED: Self = Self {
            base: BaseExpr::ZEROED,
            payload: 0,
            extra_tag: 0,
        };
    }
    // SAFETY: `DerivedExpr` is `#[repr(C)]` with `BaseExpr` at offset 0 and
    // `matches` inspects only `base.kind`.
    unsafe impl DerivedNode for DerivedExpr {
        type Base = BaseExpr;
        fn matches(base: &BaseExpr) -> bool {
            base.kind == 7
        }
    }

    #[repr(C)]
    struct TypeRec {
        tag: u32,
        params: PackedRefSlice<TypeRec, u32, u64, BaseExpr>,
    }

    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let mut discard = arena.as_discard_arena();

    // Allocate a derived AST node and upcast it to `Node<'_, BaseExpr>`,
    // retaining whole-record (`DerivedExpr`) provenance.
    let mut expr_draft = discard.alloc_zeroed::<DerivedExpr>().unwrap();
    expr_draft.set(|e| &e.base.kind, 7u8);
    expr_draft.set(|e| &e.base.location, 123u32);
    expr_draft.set(|e| &e.payload, 0xdead_beef_cafe_babe_u64);
    expr_draft.set(|e| &e.extra_tag, 0x55aa_1234_u32);
    let derived_node = expr_draft.publish_derived();
    let base_node = derived_node.upcast();

    // Store via `DraftVal::set_ref_extra2_node` preserving `aux`.
    let slot = arena.allocate_uninit::<TypeRec>().unwrap();
    let rec_via_draft = slot.write_draft_with_self(|_| {
        let mut draft = DraftVal::new(TypeRec {
            tag: 1,
            params: PackedRefSlice::empty(0x1357_9bdf),
        });
        draft.set_ref_extra2_node(|r| &r.params, base_node);
        draft
    });
    assert_eq!(rec_via_draft.params.aux, 0x1357_9bdf);
    assert_eq!(rec_via_draft.params.len(), 0);
    assert!(rec_via_draft.params.is_empty());
    assert!(!rec_via_draft.params.has_extra());
    assert!(rec_via_draft.params.has_extra2());
    assert!(rec_via_draft.params.as_ref_slice().is_empty());
    assert!(rec_via_draft.params.as_extra().is_none());
    assert_eq!(
        rec_via_draft.params.raw_payload(),
        base_node.as_ptr().cast::<u8>()
    );
    let recovered = rec_via_draft.params.as_extra2_node().unwrap();
    assert_eq!(recovered.location, 123);
    let downcast = recovered.downcast::<DerivedExpr>().unwrap();
    assert_eq!(downcast.payload, 0xdead_beef_cafe_babe_u64);
    assert_eq!(downcast.extra_tag, 0x55aa_1234_u32);

    // Also store via `ArenaNode::set_ref_extra2_node` and check mutual
    // exclusion across slice / extra / extra2 / raw payload modes.
    let rec_via_node = arena
        .alloc_node(TypeRec {
            tag: 2,
            params: PackedRefSlice::empty(0x2468_ace0),
        })
        .unwrap();
    assert!(!rec_via_node.params.has_extra2());
    assert!(rec_via_node.params.as_extra2_node().is_none());
    let extra_val = arena.alloc_node(999u64).unwrap();
    rec_via_node.set_ref_extra(|r| &r.params, extra_val.as_ref());
    assert!(rec_via_node.params.has_extra());
    assert!(!rec_via_node.params.has_extra2());
    assert!(rec_via_node.params.as_extra2_node().is_none());
    assert_eq!(rec_via_node.params.as_extra().copied(), Some(999));

    rec_via_node.set_ref_extra2_node(|r| &r.params, base_node);
    assert!(!rec_via_node.params.has_extra());
    assert!(rec_via_node.params.has_extra2());
    assert!(rec_via_node.params.as_extra().is_none());
    assert!(rec_via_node.params.as_ref_slice().is_empty());
    let downcast2 = rec_via_node
        .params
        .as_extra2_node()
        .unwrap()
        .downcast::<DerivedExpr>()
        .unwrap();
    assert_eq!(downcast2.payload, 0xdead_beef_cafe_babe_u64);
    assert_eq!(rec_via_node.params.aux, 0x2468_ace0);

    let refs = arena.copy_slice(&[rec_via_draft.as_ref()]).unwrap();
    rec_via_node.set_ref_slice(|r| &r.params, refs);
    assert!(!rec_via_node.params.has_extra());
    assert!(!rec_via_node.params.has_extra2());
    assert!(rec_via_node.params.as_extra2_node().is_none());
    assert_eq!(rec_via_node.params.len(), 1);
    assert_eq!(rec_via_node.params.as_ref_slice()[0].tag, 1);

    // Exercise CountedByteLink across null, empty, width=1, width=2, width=4.
    let null_link: CountedByteLink<u8, bool> = CountedByteLink::null();
    assert!(null_link.is_null());
    assert!(null_link.as_ptr().is_null());
    assert!(null_link.get().is_none());
    let zeroed_link: CountedByteLink<u8, bool> = Zeroed::ZEROED;
    assert!(zeroed_link.is_null());

    let mut raw_arena = Arena::new();
    let alloc_counted = |arena: &mut Arena, hdr: CountedByteHeader<u8, bool>, bytes: &[u8]| {
        assert_eq!(hdr.count as usize * hdr.width as usize, bytes.len());
        let storage = arena
            .allocate(
                size_of::<CountedByteHeader<u8, bool>>() + bytes.len(),
                align_of::<CountedByteHeader<u8, bool>>(),
            )
            .unwrap();
        let ptr = storage.cast::<CountedByteHeader<u8, bool>>();
        // SAFETY: fresh aligned arena allocation covers header + `bytes.len()`.
        unsafe {
            ptr.write(hdr);
            if !bytes.is_empty() {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr.add(1).cast::<u8>(), bytes.len());
            }
            CountedByteLink::from_raw(ptr)
        }
    };

    let link0 = alloc_counted(
        &mut raw_arena,
        CountedByteHeader {
            count: 0,
            aux_a: 1,
            width: 1,
            aux_b: false,
        },
        &[],
    );
    let (h0, t0) = link0.get().unwrap();
    assert_eq!(h0.count, 0);
    assert_eq!(h0.aux_a, 1);
    assert!(t0.is_empty());

    let link1 = alloc_counted(
        &mut raw_arena,
        CountedByteHeader {
            count: 4,
            aux_a: 3,
            width: 1,
            aux_b: true,
        },
        b"abc\0",
    );
    let (h1, t1) = link1.get().unwrap();
    assert_eq!(t1, b"abc\0");
    assert_eq!(h1.count, 4);
    assert_eq!(h1.aux_a, 3);
    assert_eq!(h1.width, 1);
    assert!(h1.aux_b);

    let link2 = alloc_counted(
        &mut raw_arena,
        CountedByteHeader {
            count: 2,
            aux_a: 5,
            width: 2,
            aux_b: false,
        },
        &[0x41, 0x00, 0x00, 0x00],
    );
    let (h2, t2) = link2.get().unwrap();
    let (chunks2, rem2) = t2.as_chunks::<2>();
    assert!(rem2.is_empty());
    assert_eq!(chunks2, &[[0x41, 0x00], [0x00, 0x00]]);
    assert_eq!(h2.count, 2);

    let link4 = alloc_counted(
        &mut raw_arena,
        CountedByteHeader {
            count: 2,
            aux_a: 9,
            width: 4,
            aux_b: true,
        },
        &[0x42, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    );
    let (h4, t4) = link4.get().unwrap();
    let (chunks4, rem4) = t4.as_chunks::<4>();
    assert!(rem4.is_empty());
    assert_eq!(chunks4, &[[0x42, 0, 0, 0], [0, 0, 0, 0]]);
    assert_eq!(h4.count, 2);
    assert_eq!(h4.aux_a, 9);
    assert!(h4.aux_b);
}

#[test]
fn safe_lexer_current_spelling_and_lookahead_cursor_pass_miri() {
    use super::{
        SafeCurrentSpelling, SafeLookaheadCursor, SafeRecordRanges, SafeSourceLexerToken,
        SafeSpellingCursor, SafeTokenRef, next_source_retaining_comments_safe, next_source_safe,
    };

    #[derive(Clone, Copy)]
    struct TokMeta {
        kind: u8,
        begin: u32,
    }

    // Producer reusing one stationary `current` slot + scratch buffer (mirrors PPLexer).
    struct ScratchProducer {
        items: Vec<(u8, u32, Vec<u8>, Option<u64>)>,
        next_idx: usize,
        current_meta: TokMeta,
        current_bytes: Vec<u8>,
        current_id: Option<u64>,
        has_current: bool,
    }

    impl ScratchProducer {
        fn new(items: Vec<(u8, u32, Vec<u8>, Option<u64>)>) -> Self {
            Self {
                items,
                next_idx: 0,
                current_meta: TokMeta { kind: 0, begin: 0 },
                current_bytes: Vec::new(),
                current_id: None,
                has_current: false,
            }
        }
    }

    impl SafeSourceLexerToken for ScratchProducer {
        type Token = TokMeta;
        type Failure = u8;

        fn next_source_token(&mut self) -> Result<(&TokMeta, &[u8]), u8> {
            let tok = self.next_token()?;
            Ok((tok.meta, tok.bytes))
        }

        fn next_source_token_retaining_comments(&mut self) -> Result<(&TokMeta, &[u8]), u8> {
            self.next_source_token()
        }
    }

    impl SafeSpellingCursor for ScratchProducer {
        type Meta = TokMeta;
        type Id = u64;
        type Failure = u8;

        fn next_token(&mut self) -> Result<SafeTokenRef<'_, TokMeta, u64>, u8> {
            let (kind, begin, bytes, id) = self.items.get(self.next_idx).ok_or(1u8)?.clone();
            self.next_idx += 1;
            self.current_meta = TokMeta { kind, begin };
            self.current_bytes = bytes;
            self.current_id = id;
            self.has_current = true;
            Ok(SafeTokenRef::new(
                &self.current_meta,
                &self.current_bytes,
                self.current_id.as_ref(),
            ))
        }

        fn current_token(&self) -> Option<SafeTokenRef<'_, TokMeta, u64>> {
            self.has_current.then_some(SafeTokenRef::new(
                &self.current_meta,
                &self.current_bytes,
                self.current_id.as_ref(),
            ))
        }
    }

    // 1. SafeSourceLexerToken + SafeLexedToken
    let mut lex = ScratchProducer::new(vec![
        (1, 0, b"int".to_vec(), None),
        (2, 4, b"/*c*/".to_vec(), None),
    ]);
    {
        let t1 = next_source_safe(&mut lex).unwrap();
        assert_eq!(t1.kind, 1);
        assert_eq!(t1.bytes(), b"int");
    }
    {
        let t2 = next_source_retaining_comments_safe(&mut lex).unwrap();
        assert_eq!(t2.token().begin, 4);
        assert_eq!(t2.bytes(), b"/*c*/");
    }

    // 2. SafeCurrentSpelling + SafeRecordRanges
    struct SafePost<'a> {
        src: &'a [u8],
        suffix: &'a [u8],
    }
    impl<'a> SafeRecordRanges<'a> for SafePost<'a> {
        type Range = bool;
        fn spelling_bytes(&self, is_suffix: bool) -> &'a [u8] {
            if is_suffix { self.suffix } else { self.src }
        }
    }
    let post = SafePost {
        src: b"42",
        suffix: b"ull",
    };
    let cur = SafeCurrentSpelling::new(&post);
    assert_eq!(cur.bytes(false), b"42");
    assert_eq!(cur.bytes(true), b"ull");

    // 3. SafeLookaheadCursor over `dyn SafeSpellingCursor` with skipping + lookahead retain.
    let mut prod = ScratchProducer::new(vec![
        (0, 0, b" ".to_vec(), None),          // skipped whitespace
        (1, 1, b"\"a\"".to_vec(), None),      // string 1
        (0, 4, b" ".to_vec(), None),          // skipped whitespace
        (1, 5, b"\"b\"".to_vec(), None),      // string 2
        (2, 8, b"ident".to_vec(), Some(777)), // non-string -> retained as lookahead!
    ]);
    let dyn_input: &mut dyn SafeSpellingCursor<Meta = TokMeta, Id = u64, Failure = u8> = &mut prod;
    let mut cursor = SafeLookaheadCursor::new(dyn_input);
    let skip_ws = |tok: SafeTokenRef<'_, TokMeta, u64>| tok.record().kind == 0;

    let demand = cursor.demand_skipping(skip_ws, |e| e).unwrap();
    let first_addr = demand.read().meta_addr();
    assert_eq!(demand.read().bytes(), b"\"a\"");
    let mut seq = demand.into_sequence();
    seq.advance_skipping(skip_ws, |e| e).unwrap();
    assert_eq!(seq.read().meta_addr(), first_addr);
    assert_eq!(seq.read().bytes(), b"\"b\"");
    seq.advance_skipping(skip_ws, |e| e).unwrap();
    assert_eq!(seq.read().record().kind, 2);
    assert_eq!(seq.read().bytes(), b"ident");
    assert_eq!(seq.read().identifier().copied(), Some(777));
    seq.retain_lookahead();

    // Next demand replays retained lookahead without advancing producer!
    let replayed = cursor.demand_skipping(skip_ws, |e| e).unwrap();
    assert_eq!(replayed.read().record().kind, 2);
    assert_eq!(replayed.read().bytes(), b"ident");
    assert_eq!(replayed.read().identifier().copied(), Some(777));
    // Next demand hits EOF error (1u8).
    assert!(cursor.demand_skipping(skip_ws, |e| e).is_err());
}
