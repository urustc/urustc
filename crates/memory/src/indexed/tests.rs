use super::*;

#[derive(Clone, Copy, Default)]
struct U32Hash;
impl FlatMapHash<u32> for U32Hash {
    fn hash(&self, key: &u32) -> u64 {
        u64::from(*key).wrapping_mul(0x9e37_79b9)
    }
}

#[test]
fn dense_slices_links_and_bounded_vec() {
    let mut data = vec![10u32, 20, 30, 40, 99];
    let mut marks = vec![0u8; 4];
    let mut stack_buf = vec![999u32, 888, 777];
    let mut opt_buf = vec![123u32; 2];

    IndexSpace::with2(4, 3, |insts, slots| {
        let d = insts.slice(&data);
        let mut m = insts.slice_mut(&mut marks);
        let mut st = insts.bounded_vec(&mut stack_buf);
        let mut slot_of = insts.assign_opt_table(slots, &mut opt_buf).unwrap();

        assert!(st.is_empty());
        assert_eq!(insts.link(NO_INDEX), None);
        let i2 = insts.link(2).unwrap();
        assert_eq!(d[i2], 30);
        m[i2] = 1;
        st.push(i2).unwrap();
        let s1 = slots.expect(1);
        slot_of[i2] = s1.opt();
        assert_eq!(slot_of[i2].get(), Some(s1));
        assert_eq!(slot_of[insts.expect(0)].get(), None);

        let popped = st.pop().unwrap();
        assert_eq!(popped, i2);
        assert_eq!(m[popped], 1);
        assert!(st.pop().is_none());

        for idx in insts.iter() {
            st.push(idx).unwrap();
        }
        st.retain_in_place_try(|idx| Ok::<bool, ()>(idx.raw() % 2 == 0))
            .unwrap();
        assert_eq!(
            st.as_slice().iter().map(|x| x.raw()).collect::<Vec<_>>(),
            vec![0, 2]
        );
    });

    assert_eq!(marks, vec![0, 0, 1, 0]);
    assert_eq!(opt_buf, vec![NO_INDEX, NO_INDEX, 1, NO_INDEX]);
    assert_eq!(stack_buf, vec![0, 2]);
    data[0] = 11;
    assert_eq!(data[0], 11);
}

#[test]
fn monotonic_vec_and_bounded_map_across_reallocation() {
    let mut facts: Vec<u64> = vec![777];
    let mut live = vec![99u32];
    let mut map: FlatMap<u32, u32, U32Hash> = FlatMap::new();
    map.insert(&1, &999).unwrap();

    MonotonicVec::scope_cleared(&mut facts, |mut mv| {
        let brand = mv.brand();
        let mut live_v = brand.bounded_vec(&mut live);
        let mut idx_map = brand.bounded_map(&mut map).unwrap();

        let mut handles = Vec::new();
        for k in 0u32..64 {
            let h = mv.push(u64::from(k) * 10).unwrap();
            idx_map.insert(&k, h).unwrap();
            live_v.push(h).unwrap();
            handles.push(h);
        }

        // Reallocation occurred; all earlier ValidIdx handles remain valid.
        for (k, &h) in handles.iter().enumerate() {
            assert_eq!(mv[h], (k as u64) * 10);
            assert_eq!(idx_map.get(&(k as u32)), Some(h));
            mv[h] += 1;
        }
        if let Some(slot) = idx_map.find_mut(&5) {
            *slot = handles[6];
        }
        assert_eq!(idx_map.get(&5), Some(handles[6]));
        live_v
            .retain_in_place_try(|h| Ok::<bool, ()>(mv[h] % 20 == 1))
            .unwrap();
        assert_eq!(live_v.len(), 32);
    });
    assert_eq!(facts.len(), 64);
    assert_eq!(live.len(), 32);
}

#[test]
fn counted_and_sequential_and_validated_csr() {
    let mut offsets = vec![0u32, 2, 0, 1];
    let mut targets = Vec::new();
    let mut edge_payload = Vec::new();

    IndexSpace::with2(3, 5, |rows, cols| {
        let fill = build_counted_csr(rows, cols, &mut offsets, &mut targets, |edges, mut w| {
            vector::assign(&mut edge_payload, edges.len(), 0u32)?;
            let mut payload = edges.slice_mut(&mut edge_payload);
            let e0 = w.put(rows.expect(0), cols.expect(4));
            payload[e0] = 100;
            let e1 = w.put(rows.expect(2), cols.expect(1));
            payload[e1] = 200;
            let e2 = w.put(rows.expect(0), cols.expect(3));
            payload[e2] = 300;
            w.finish_with(|csr, fill| {
                assert_eq!(csr.row_len(rows.expect(0)), 2);
                assert_eq!(csr.row_len(rows.expect(1)), 0);
                assert_eq!(csr.row_len(rows.expect(2)), 1);
                let r0: Vec<u32> = csr.row(rows.expect(0)).iter().map(|x| x.raw()).collect();
                assert_eq!(r0, vec![4, 3]);
                let p0: Vec<u32> = csr.row_edges(rows.expect(0)).map(|e| payload[e]).collect();
                assert_eq!(p0, vec![100, 300]);
                assert_eq!(csr.target(e1).raw(), 1);
                Ok(fill)
            })
        })
        .unwrap();
        assert_eq!(fill, vec![2, 2, 3]);

        // Validate the same persisted CSR independently
        VerifiedCsr::validate(rows, cols, &offsets, &targets, |edges, csr| {
            assert_eq!(edges.len(), 3);
            assert_eq!(csr.row(rows.expect(2))[0].raw(), 1);
        });

        // Sequential builder
        let mut s_off = Vec::new();
        let mut s_tgt = Vec::new();
        let mut sb = SequentialCsrBuilder::new(rows, cols, &mut s_off, &mut s_tgt).unwrap();
        sb.begin_row(rows.expect(0));
        sb.push(cols.expect(2)).unwrap();
        sb.begin_row(rows.expect(1));
        sb.begin_row(rows.expect(2));
        sb.push(cols.expect(0)).unwrap();
        sb.push(cols.expect(4)).unwrap();
        sb.finish(|edges, csr| {
            assert_eq!(edges.len(), 3);
            assert_eq!(csr.row_len(rows.expect(0)), 1);
            assert_eq!(csr.row_len(rows.expect(1)), 0);
            assert_eq!(csr.row_len(rows.expect(2)), 2);
            assert_eq!(csr.row(rows.expect(2))[1].raw(), 4);
        });
    });
}

#[test]
#[should_panic(expected = "invalid dense link")]
fn invalid_non_sentinel_link_panics() {
    IndexSpace::with(4, |s| {
        let _ = s.link(4);
    });
}

#[test]
#[should_panic(expected = "nondecreasing")]
fn non_monotonic_csr_panics() {
    IndexSpace::with2(2, 4, |r, c| {
        VerifiedCsr::validate(r, c, &[0, 2, 1], &[0, 1], |_, _| {});
    });
}

#[test]
#[should_panic(expected = "out of bounds")]
fn oob_csr_target_panics() {
    IndexSpace::with2(1, 2, |r, c| {
        VerifiedCsr::validate(r, c, &[0, 2], &[0, 2], |_, _| {});
    });
}

#[test]
fn owned_csr_transpose_compact_and_idx_vecs() {
    let mut succ = OwnedCsr::default();
    let mut pred = OwnedCsr::default();
    let mut dom = OwnedCsr::default();
    let mut scratch = Vec::new();
    let mut rpo = OwnedIdxVec::default();
    let mut idom = OwnedOptIdxVec::default();

    IndexSpace::with(4, |blks| {
        succ.assign_offsets_zero(blks.len()).unwrap();
        {
            let mut seq = succ.begin_sequential(blks, blks);
            seq.begin_row(blks.expect(0));
            seq.push(blks.expect(1)).unwrap();
            seq.push(blks.expect(2)).unwrap();
            seq.begin_row(blks.expect(1));
            seq.push(blks.expect(3)).unwrap();
            seq.begin_row(blks.expect(2));
            seq.push(blks.expect(3)).unwrap();
            seq.begin_row(blks.expect(3));
            seq.finish();
        }
        assert!(succ.is_committed());
        assert_eq!(succ.row_slice(0), &[1, 2]);
        assert_eq!(succ.row_len(3), 0);

        pred.build_transpose(&succ, &mut scratch).unwrap();
        let pb = pred.bind(blks, blks);
        assert_eq!(pb.row_len(blks.expect(0)), 0);
        assert_eq!(
            pb.row(blks.expect(3))
                .iter()
                .map(|x| x.raw())
                .collect::<Vec<_>>(),
            vec![1, 2]
        );

        // Compact out row 1 and re-transpose.
        succ.compact_rows(&[0, 1, 0, 0]);
        assert_eq!(succ.row_slice(1), &[] as &[u32]);
        assert_eq!(succ.row_slice(2), &[3]);
        pred.build_transpose(&succ, &mut scratch).unwrap();
        assert_eq!(pred.row_slice(3), &[2]);

        // OwnedIdxVec + OwnedOptIdxVec + build_counted_inplace
        {
            let mut w = rpo.writer(blks);
            for b in blks.iter() {
                w.push(b).unwrap();
            }
        }
        {
            let mut d = idom.assign_none_dense(blks, blks).unwrap();
            d[blks.expect(1)] = blks.expect(0).opt();
            d[blks.expect(2)] = blks.expect(0).opt();
            d[blks.expect(3)] = blks.expect(0).opt();
        }
        let rpo_b = rpo.bind(blks);
        let idom_b = idom.bind_dense(blks, blks);
        dom.build_counted_inplace(
            blks,
            blks,
            |counts| {
                for &b in rpo_b {
                    if let Some(p) = idom_b[b].get() {
                        counts[p] += 1;
                    }
                }
            },
            |w| -> Result<(), BadAlloc> {
                for &b in rpo_b {
                    if let Some(p) = idom_b[b].get() {
                        w.put(p, b);
                    }
                }
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(dom.row_slice(0), &[1, 2, 3]);
        assert_eq!(dom.row_slice(1), &[] as &[u32]);

        // build_pair_from_edges
        OwnedCsr::build_pair_from_edges(
            &mut succ,
            &mut pred,
            blks,
            &[(0, 2), (2, 3)],
            &mut scratch,
        )
        .unwrap();
        assert_eq!(succ.row_slice(0), &[2]);
        assert_eq!(pred.row_slice(3), &[2]);

        // build_counted_with_scratch
        let mut hp = OwnedCsr::default();
        hp.build_counted_with_scratch(
            blks,
            blks,
            &mut scratch,
            |counts| {
                counts[blks.expect(2)] += 1;
                counts[blks.expect(3)] += 1;
            },
            || {},
            |w| -> Result<(), BadAlloc> {
                w.put(blks.expect(2), blks.expect(0));
                w.put(blks.expect(3), blks.expect(2));
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(hp.row_slice(2), &[0]);
        assert_eq!(hp.row_slice(3), &[2]);
        hp.bind_edges(blks, blks, |edges, csr| {
            assert_eq!(edges.len(), 2);
            assert_eq!(csr.row(blks.expect(3))[0].raw(), 2);
        });
    });
}

#[test]
#[should_panic(expected = "shape or bound mismatch")]
fn uncommitted_owned_csr_bind_panics() {
    let csr = OwnedCsr::default();
    IndexSpace::with(2, |blks| {
        let _ = csr.bind(blks, blks);
    });
}

#[test]
fn owned_dfs_order_and_loop_intervals_and_aligned_quad() {
    // OwnedDfsOrder
    let mut dfs = OwnedDfsOrder::default();
    IndexSpace::with(4, |blks| {
        dfs.reset(blks.len()).unwrap();
        {
            let mut w = dfs.start_root(blks, blks.expect(0)).unwrap();
            w.discover(blks.expect(0), blks.expect(2)).unwrap();
            w.discover(blks.expect(2), blks.expect(1)).unwrap();
        }
        assert_eq!(dfs.vertex_count(), 3);
        dfs.bind(blks, |verts, number, vertex, parent| {
            assert_eq!(verts.len(), 3);
            assert_eq!(number[blks.expect(0)].get(), Some(verts.expect(0)));
            assert_eq!(number[blks.expect(2)].get(), Some(verts.expect(1)));
            assert_eq!(number[blks.expect(1)].get(), Some(verts.expect(2)));
            assert_eq!(number[blks.expect(3)].get(), None);
            assert_eq!(vertex[verts.expect(1)], blks.expect(2));
            assert_eq!(parent[verts.expect(0)].get(), None);
            assert_eq!(parent[verts.expect(1)].get(), Some(verts.expect(0)));
            assert_eq!(parent[verts.expect(2)].get(), Some(verts.expect(1)));
        });
    });

    // OwnedLoopIntervals
    let mut intervals = OwnedLoopIntervals::default();
    assert!(!intervals.contains(0, 0));
    IndexSpace::with(5, |blks| {
        let mut b = intervals.begin_build(blks).unwrap();
        assert_eq!(b.innermost_of(blks.expect(0)), NO_INDEX);
        let outer = b.assign_loop(&[blks.expect(1), blks.expect(2), blks.expect(3)]);
        let inner = b.assign_loop(&[blks.expect(2)]);
        b.mark_dropped(&[blks.expect(4)]);
        assert_eq!((outer, inner), (0, 1));
        let mut cursor = Vec::new();
        b.finish_intervals(2, &mut cursor, |lps, mut enter, mut leave, _| {
            enter[lps.expect(0)] = 0;
            leave[lps.expect(0)] = 2;
            enter[lps.expect(1)] = 1;
            leave[lps.expect(1)] = 2;
        })
        .unwrap();
    });
    assert_eq!(intervals.dropped[4], 1);
    assert_eq!(intervals[2], 1);
    assert!(!intervals.contains(0, 0));
    assert!(intervals.contains(0, 1));
    assert!(intervals.contains(0, 2));
    assert!(!intervals.contains(1, 1));
    assert!(intervals.contains(1, 2));
    assert!(!intervals.contains(99, 2));
    assert!(!intervals.contains(0, 99));
    let f0 = intervals.filter(0);
    let f1 = intervals.filter(1);
    let fbad = intervals.filter(99);
    assert!(!f0.contains(0));
    assert!(f0.contains(1));
    assert!(f0.contains(2));
    assert!(!f1.contains(1));
    assert!(f1.contains(2));
    assert!(!fbad.contains(2));

    // AlignedQuad
    let c0 = [10u32, 20, 30];
    let c1 = [11u32, 21, 31];
    let c2 = [12u32, 22, 32];
    let c3 = [13u32, 23, 33];
    let quad = AlignedQuad::new(3, &c0, &c1, &c2, &c3);
    assert_eq!(quad.get(1), (20, 21, 22, 23));
    assert_eq!(quad.pair(0, 2), ((10, 11, 12, 13), (30, 31, 32, 33)));
    let (ra, rb) = quad.pair_rows(0, 2);
    assert_eq!((ra.c0(), ra.c1(), ra.c2(), ra.c3()), (10, 11, 12, 13));
    assert_eq!((rb.c0(), rb.c1(), rb.c2(), rb.c3()), (30, 31, 32, 33));
}

#[test]
fn owned_live_map_upsert_invalidate_checkpoint_and_undo() {
    let mut a: OwnedLiveMap<u32, (u32, u32), u32, U32Hash> = OwnedLiveMap::new();
    let mut b: OwnedLiveMap<u32, (u32, u32), u32, U32Hash> = OwnedLiveMap::new();
    a.clear_expected(8).unwrap();
    let mut gen_ctx = 1u32;
    a.upsert_live(
        &10,
        &mut gen_ctx,
        |v, g| v.1 == *g,
        (4, |_| {}),
        |g| (100, *g),
        (|v| v.0, || 0),
    )
    .unwrap();
    a.upsert_live(
        &20,
        &mut gen_ctx,
        |v, g| v.1 == *g,
        (4, |_| {}),
        |g| (200, *g),
        (|v| v.0, || 0),
    )
    .unwrap();
    assert_eq!(a.find(&10), Some(&(100, 1)));
    assert_eq!(a.live_len(), 2);

    let undo_mark = a.undo_len();
    let saved_mark = a.saved_live_len();
    a.save_live().unwrap();

    // Update existing key & drop key 20 from live.
    a.upsert_live(
        &10,
        &mut gen_ctx,
        |v, g| v.1 == *g,
        (4, |_| {}),
        |g| (101, *g),
        (|v| v.0, || 0),
    )
    .unwrap();
    assert_eq!(a.find(&10), Some(&(101, 1)));
    let mut kept = 0;
    for pos in 0..a.live_len() {
        let entry = *a.live_entry(pos);
        if entry.0 == 200 {
            a.drop_live_entry(pos, entry.0, |v| v.1 = 0).unwrap();
            continue;
        }
        a.keep_live_at(kept, pos);
        kept += 1;
    }
    a.truncate_live(kept);
    assert_eq!(a.live_len(), 1);
    assert_eq!(a.live_values().copied().collect::<Vec<_>>(), vec![(101, 1)]);

    // Rollback undo & restore live checkpoint.
    a.rollback_undo(undo_mark, |v, prev| {
        v.0 = prev;
        v.1 = 1;
    });
    a.restore_live_from(saved_mark).unwrap();
    a.truncate_saved_live(saved_mark);
    assert_eq!(a.find(&10), Some(&(100, 1)));
    assert_eq!(a.find(&20), Some(&(200, 1)));
    assert_eq!(a.live_len(), 2);

    // Pool swap
    a.swap(&mut b);
    assert!(a.is_live_empty());
    assert_eq!(b.live_len(), 2);
    assert_eq!(b.find(&20), Some(&(200, 1)));
    b.drop_live_entry_with(0, |v| v.0, |v| v.1 = 0).unwrap();
    assert_eq!(b.live_entry(0).1, 0);
}

#[test]
fn wave5_opt_parents_pair_compact_and_bounded_pair_vec() {
    IndexSpace::with(4, |blks| {
        let parents_raw = [NO_INDEX, 0, 0, 1];
        let parents = blks.slice(blks.validate_opt_slice(&parents_raw));
        let order: Vec<_> = blks.iter().collect();
        let mut tree = OwnedCsr::new();
        tree.build_from_opt_parents(blks, &order, parents).unwrap();
        let bound = tree.bind(blks, blks);
        assert_eq!(
            bound
                .row(blks.expect(0))
                .iter()
                .map(|v| v.raw())
                .collect::<Vec<_>>(),
            vec![1, 2]
        );
        assert_eq!(
            bound
                .row(blks.expect(1))
                .iter()
                .map(|v| v.raw())
                .collect::<Vec<_>>(),
            vec![3]
        );
        assert!(bound.row(blks.expect(2)).is_empty());
        assert!(bound.row(blks.expect(3)).is_empty());
        assert_eq!(parents[blks.expect(3)].expect_valid().raw(), 1);

        // BoundedPairVec
        let mut stack_raw: Vec<(u32, u32)> = Vec::new();
        let mut stack = blks
            .bounded_pair_vec_with_one(&mut stack_raw, blks.expect(0), 0)
            .unwrap();
        let mut order_out = Vec::new();
        while let Some((b, cursor)) = stack.last_mut() {
            let off = *cursor;
            *cursor += 1;
            if let Some(&c) = bound.row(b).get(off as usize) {
                order_out.push(c.raw());
                stack.push(c, 0).unwrap();
            } else {
                stack.pop();
            }
        }
        assert_eq!(order_out, vec![1, 3, 2]);

        // compact_pair_with_flags
        let mut succ = OwnedCsr::new();
        let mut hdl = OwnedCsr::new();
        let mut scratch = Vec::new();
        OwnedCsr::build_pair_from_edges(
            &mut succ,
            &mut OwnedCsr::new(),
            blks,
            &[(0, 1), (1, 2), (2, 3), (3, 0)],
            &mut scratch,
        )
        .unwrap();
        OwnedCsr::build_pair_from_edges(
            &mut hdl,
            &mut OwnedCsr::new(),
            blks,
            &[(0, 3), (2, 1)],
            &mut scratch,
        )
        .unwrap();
        let mut flags = vec![3u8, 3u8, 3u8, 3u8];
        let dead = vec![0u8, 1u8, 0u8, 1u8];
        OwnedCsr::compact_pair_with_flags(&mut succ, &mut hdl, &mut flags, 2u8, &dead);
        assert_eq!(flags, vec![1, 0, 1, 0]);
        assert_eq!(succ.row_slice(0), &[1]);
        assert_eq!(succ.row_slice(1), &[] as &[u32]);
        assert_eq!(succ.row_slice(2), &[3]);
        assert_eq!(succ.row_slice(3), &[] as &[u32]);
        assert_eq!(hdl.row_slice(0), &[3]);
        assert_eq!(hdl.row_slice(1), &[] as &[u32]);
        assert_eq!(hdl.row_slice(2), &[1]);
        assert_eq!(hdl.row_slice(3), &[] as &[u32]);

        // Empty-second-CSR fast path in compact_pair_with_flags
        let mut empty_hdl = OwnedCsr::new();
        empty_hdl.commit_empty(4).unwrap();
        let mut flags2 = vec![3u8, 3u8, 3u8, 3u8];
        OwnedCsr::compact_pair_with_flags(&mut succ, &mut empty_hdl, &mut flags2, 2u8, &dead);
        assert_eq!(flags2, vec![1, 0, 1, 0]);
        assert_eq!(succ.row_slice(0), &[1]);
        assert_eq!(succ.row_slice(2), &[3]);
        assert!(empty_hdl.is_empty());
    });
}

#[test]
fn binary_tree_space_matches_naive_segment_tree() {
    for &size in &[1usize, 2, 4, 8, 16] {
        let mut max_arr = vec![0i32; 2 * size];
        let mut add_arr = vec![0i32; 2 * size];
        let mut cover_arr = vec![0u32; 2 * size];
        let mut below_arr = vec![0u32; 2 * size];
        let mut naive_val = vec![0i32; size];
        let mut naive_reg = vec![0u32; size];

        for first in 0..size as u32 {
            for last in first..size as u32 {
                let delta = ((first * 7 + last * 3) % 5) as i32 - 1;
                let reg = 1u32 << ((first + last) % 16);
                for i in first as usize..=last as usize {
                    naive_val[i] += delta;
                    naive_reg[i] |= reg;
                }
                BinaryTreeSpace::with(size, |tree, nodes| {
                    let mut max = nodes.slice_mut(&mut max_arr);
                    let mut add = nodes.slice_mut(&mut add_arr);
                    let mut cover = nodes.slice_mut(&mut cover_arr);
                    let mut below = nodes.slice_mut(&mut below_arr);
                    let (mut range, mut left, mut right) =
                        tree.leaf_range_with_parents(first, last);
                    while let Some((l_node, r_node)) = range.step() {
                        if let Some(l) = l_node {
                            max[l] += delta;
                            add[l] += delta;
                            cover[l] |= reg;
                            below[l] |= reg;
                        }
                        if let Some(r) = r_node {
                            max[r] += delta;
                            add[r] += delta;
                            cover[r] |= reg;
                            below[r] |= reg;
                        }
                    }
                    macro_rules! pull {
                        ($node:expr) => {{
                            let node = $node;
                            let n = node.node();
                            let lc = node.left_child();
                            let rc = node.right_child();
                            max[n] = max[lc].max(max[rc]) + add[n];
                            below[n] = below[lc] | below[rc] | cover[n];
                        }};
                    }
                    while left != right {
                        pull!(left);
                        pull!(right);
                        left = left.parent();
                        right = right.parent();
                    }
                    while left.is_nonzero() {
                        pull!(left);
                        left = left.parent();
                    }
                });
            }
        }

        // Query every subrange and compare against naive arrays.
        for first in 0..size as u32 {
            for last in first..size as u32 {
                let expected_max = *naive_val[first as usize..=last as usize]
                    .iter()
                    .max()
                    .unwrap();
                let expected_reg = naive_reg[first as usize..=last as usize]
                    .iter()
                    .copied()
                    .fold(0u32, |a, b| a | b);
                let (got_max, got_reg) = BinaryTreeSpace::with(size, |tree, nodes| {
                    let max = nodes.slice(&max_arr);
                    let add = nodes.slice(&add_arr);
                    let cover = nodes.slice(&cover_arr);
                    let below = nodes.slice(&below_arr);
                    let (mut range, mut la, mut ra) = tree.leaf_range_with_bounds(first, last);
                    let none = i32::MIN / 2;
                    let (mut left, mut right) = (none, none);
                    let mut mask = 0u32;
                    let (mut hl, mut hr) = (false, false);
                    while let Some((l_node, r_node)) = range.step() {
                        if let Some(l) = l_node {
                            left = left.max(max[l]);
                            mask |= below[l];
                            hl = true;
                        }
                        if let Some(r) = r_node {
                            right = right.max(max[r]);
                            mask |= below[r];
                            hr = true;
                        }
                        let la_idx = la.step_up();
                        let ra_idx = ra.step_up();
                        if la.is_nonzero() && left != none {
                            left += add[la_idx];
                        }
                        if ra.is_nonzero() && right != none {
                            right += add[ra_idx];
                        }
                        if hl && la.is_nonzero() {
                            mask |= cover[la_idx];
                        }
                        if hr && ra.is_nonzero() {
                            mask |= cover[ra_idx];
                        }
                    }
                    while la.gt_root() {
                        let la_idx = la.step_up();
                        if left != none {
                            left += add[la_idx];
                        }
                        if hl {
                            mask |= cover[la_idx];
                        }
                    }
                    while ra.gt_root() {
                        let ra_idx = ra.step_up();
                        if right != none {
                            right += add[ra_idx];
                        }
                        if hr {
                            mask |= cover[ra_idx];
                        }
                    }
                    (left.max(right), mask)
                });
                assert_eq!(got_max, expected_max);
                assert_eq!(got_reg, expected_reg);
            }
        }
    }
}

#[test]
#[should_panic(expected = "invalid dense index range")]
fn binary_tree_space_rejects_oob_range() {
    BinaryTreeSpace::with(4, |tree, _nodes| {
        let _ = tree.leaf_range_with_bounds(0, 4);
    });
}

#[test]
#[should_panic(expected = "exceeds u32::MAX")]
fn binary_tree_space_rejects_zero_size() {
    BinaryTreeSpace::with(0, |_tree, _nodes| {});
}

#[test]
fn owned_csr_sequential_pair_and_transpose_reuse_pass_miri() {
    let mut a = OwnedCsr::new();
    let mut b = OwnedCsr::new();
    let mut tr = OwnedCsr::new();
    let mut scratch = Vec::new();
    for round in 0..2 {
        let n = if round == 0 { 4 } else { 3 };
        a.ensure_offsets_cap(n).unwrap();
        b.ensure_offsets_cap(n).unwrap();
        IndexSpace::with(n, |blks| -> Result<(), BadAlloc> {
            a.build_sequential_pair(&mut b, blks, blks, |row, ra, rb| {
                let next = (row.usize() + 1) % n;
                ra.push(blks.expect(next as u32))?;
                if row.usize() == 0 {
                    rb.push(blks.expect((n - 1) as u32))?;
                }
                Ok(())
            })
        })
        .unwrap();
        tr.build_transpose(&a, &mut scratch).unwrap();
        assert_eq!(a.row_count(), n);
        assert_eq!(b.row_count(), n);
        assert_eq!(tr.row_count(), n);
        assert_eq!(tr.targets().len(), n);
    }
    // Exercise zero-panic BinaryTreeSpace try_with_* helpers (in-range & out-of-range).
    let mut c0 = vec![0u32; 8];
    let mut c1 = vec![0u32; 8];
    assert!(BinaryTreeSpace::try_with_pair_bounds(4, &c0, &c1, 0, 4, |_, _, _, _, _| ()).is_none());
    assert!(
        BinaryTreeSpace::try_with_pair_parents_mut(4, &mut c0, &mut c1, 1, 3, |_, _, _, _, _| {})
            .is_some()
    );
}

// Each soundness check below is
// the only thing between the input and an unchecked index in release
// builds, so these tests also run under `cargo test --release`.

#[test]
#[should_panic(expected = "requires offsets[0] == 0")]
fn build_counted_csr_rejects_nonzero_first_offset_over_empty_rows() {
    // S-I-1 reproducer: no rows, offsets[0] = 3, empty column space.
    let mut offsets = vec![3u32];
    let mut targets: Vec<u32> = Vec::new();
    let _ = IndexSpace::with2(0, 0, |rows, cols| {
        build_counted_csr(rows, cols, &mut offsets, &mut targets, |_, w| {
            Ok(w.finish_with(|csr, _| csr.targets().len()))
        })
    });
}

#[test]
#[should_panic(expected = "requires offsets[0] == 0")]
fn build_counted_csr_rejects_nonzero_first_offset_with_filled_rows() {
    // Variation: one row with a count of 0 is (vacuously) completely
    // filled, while offsets[0] = 2 leaves slots 0..2 in no row; over an
    // empty column space their fill value 0 would be a forged index.
    let mut offsets = vec![2u32, 0];
    let mut targets: Vec<u32> = Vec::new();
    let _ = IndexSpace::with2(1, 0, |rows, cols| {
        build_counted_csr(rows, cols, &mut offsets, &mut targets, |_, w| {
            Ok(w.finish_with(|csr, _| csr.targets().len()))
        })
    });
}

#[test]
#[should_panic(expected = "cannot target empty column space")]
fn build_counted_csr_rejects_edges_into_empty_column_space() {
    let mut offsets = vec![0u32, 2];
    let mut targets: Vec<u32> = Vec::new();
    let _ = IndexSpace::with2(1, 0, |rows, cols| {
        build_counted_csr(rows, cols, &mut offsets, &mut targets, |_, w| {
            Ok(w.finish_into_fill())
        })
    });
}

#[test]
fn build_counted_csr_zero_first_offset_still_builds() {
    let mut offsets = vec![0u32, 2, 1];
    let mut targets: Vec<u32> = Vec::new();
    let got = IndexSpace::with2(2, 3, |rows, cols| {
        build_counted_csr(rows, cols, &mut offsets, &mut targets, |_, mut w| {
            w.put(rows.expect(1), cols.expect(2));
            w.put(rows.expect(0), cols.expect(1));
            w.put(rows.expect(0), cols.expect(0));
            Ok(w.finish_with(|csr, fill| {
                let t: Vec<u32> = csr.targets().iter().map(|x| x.raw()).collect();
                (t, fill)
            }))
        })
    })
    .unwrap();
    assert_eq!(got, (vec![1, 0, 2], vec![2, 3]));
    assert_eq!(offsets, vec![0, 2, 3]);
}

#[test]
#[should_panic(expected = "bound exceeds space")]
fn opt_idx_vec_failed_assign_none_keeps_bound() {
    // S-I-2 reproducer: a failed assign must not lower `bound` under the
    // surviving index 50.
    let mut v = OwnedOptIdxVec::default();
    IndexSpace::with2(1, 100, |rows, big| {
        let mut dense = v.assign_none_dense(rows, big).unwrap();
        dense[rows.expect(0)] = OptIdx::some(big.expect(50));
    });
    assert!(v.assign_none(usize::MAX).is_err());
    assert_eq!(v.as_slice(), &[50]);
    IndexSpace::with(1, |small| {
        let _ = v.bind(small);
    });
}

#[test]
fn opt_idx_vec_failed_assign_none_keeps_dense_binds_checked() {
    // Variation: after the failed assign, every binder still refuses a
    // column space smaller than the old one (100), including ones that
    // would hold the surviving index 50; a successful assign lowers it.
    let mut v = OwnedOptIdxVec::default();
    IndexSpace::with2(2, 100, |rows, big| {
        let mut dense = v.assign_none_dense(rows, big).unwrap();
        dense[rows.expect(1)] = OptIdx::some(big.expect(50));
    });
    assert!(v.assign_none(usize::MAX).is_err());
    let shared = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        IndexSpace::with2(2, 99, |rows, small| {
            let _ = v.bind_dense(rows, small);
        })
    }));
    assert!(shared.is_err());
    let unique = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        IndexSpace::with2(2, 50, |rows, small| {
            let _ = v.bind_dense_mut(rows, small);
        })
    }));
    assert!(unique.is_err());
    IndexSpace::with2(2, 100, |rows, cols| {
        assert_eq!(
            v.bind_dense(rows, cols)[rows.expect(1)]
                .get()
                .map(|i| i.raw()),
            Some(50)
        );
    });
    v.assign_none(2).unwrap();
    IndexSpace::with(0, |empty| {
        assert!(v.bind(empty).iter().all(|x| x.get().is_none()))
    });
}

#[test]
#[should_panic(expected = "dense index space length 4 exceeds")]
fn build_from_opt_parents_rejects_order_past_the_count_width() {
    // S-I-4 at an injected limit: with MAX_ORDER = 3 an `order` of 4
    // entries is refused before any count is taken (the real limit is
    // u32::MAX, where a u32 count of 2^32 + 1 duplicates would wrap).
    let mut csr = OwnedCsr::new();
    IndexSpace::with(1, |blks| {
        let raw = [0u32; 4];
        let order = blks.validate_slice(&raw);
        let parents_raw = [OptIdx::some(blks.expect(0))];
        let _ = csr.build_from_opt_parents_within::<3>(blks, order, blks.slice(&parents_raw));
    });
}

#[test]
fn build_from_opt_parents_accepts_order_at_the_limit() {
    let mut csr = OwnedCsr::new();
    IndexSpace::with(2, |blks| {
        let raw = [1u32, 1, 0];
        let order = blks.validate_slice(&raw);
        let parents_raw = [OptIdx::NONE, OptIdx::some(blks.expect(0))];
        csr.build_from_opt_parents_within::<3>(blks, order, blks.slice(&parents_raw))
            .unwrap();
    });
    assert_eq!(csr.offsets(), &[0, 2, 2]);
    assert_eq!(csr.targets(), &[1, 1]);
}

#[test]
#[should_panic(expected = "dense index space length 5 exceeds")]
fn build_sequential_pair_rejects_targets_past_the_offset_width() {
    // S-I-5 at an injected limit: rows push 2 + 3 targets into `a`; with
    // MAX_TARGETS = 4 the final length 5 would not fit, so nothing commits
    // (at the real limit the row starts would have been truncated).
    let mut a = OwnedCsr::new();
    let mut b = OwnedCsr::new();
    a.ensure_offsets_cap(2).unwrap();
    b.ensure_offsets_cap(2).unwrap();
    let _ = IndexSpace::with(2, |blks| {
        a.build_sequential_pair_within::<4, BadAlloc>(&mut b, blks, blks, |r, ra, _| {
            for _ in 0..(2 + r.raw()) {
                ra.push(blks.expect(0))?;
            }
            Ok(())
        })
    });
}

#[test]
fn build_sequential_pair_checks_both_sides_and_accepts_the_limit() {
    let mut a = OwnedCsr::new();
    let mut b = OwnedCsr::new();
    a.ensure_offsets_cap(2).unwrap();
    b.ensure_offsets_cap(2).unwrap();
    // Variation: only `other` (b) overflows; neither CSR commits.
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        IndexSpace::with(2, |blks| {
            a.build_sequential_pair_within::<4, BadAlloc>(&mut b, blks, blks, |_, _, rb| {
                for _ in 0..3 {
                    rb.push(blks.expect(1))?;
                }
                Ok(())
            })
        })
    }));
    assert!(r.is_err());
    assert!(!a.is_committed() && !b.is_committed());
    // Exactly MAX_TARGETS targets commit with exact offsets.
    IndexSpace::with(2, |blks| {
        a.build_sequential_pair_within::<4, BadAlloc>(&mut b, blks, blks, |r, ra, rb| {
            ra.push(blks.expect(r.raw()))?;
            ra.push(blks.expect(1 - r.raw()))?;
            rb.push(blks.expect(0))?;
            Ok(())
        })
    })
    .unwrap();
    assert_eq!(a.offsets(), &[0, 2, 4]);
    assert_eq!(b.offsets(), &[0, 1, 2]);
    assert_eq!(a.row_slice(1), &[1, 0]);
}

#[test]
#[should_panic(expected = "dense index space length 4 exceeds")]
fn build_pair_from_edges_rejects_edges_past_the_count_width() {
    // S-I-6 at an injected limit: with MAX_EDGES = 3 a list of 4 edges is
    // refused before any offset is allocated (at the real limit u32::MAX,
    // 2^32 + 1 edges out of one block would wrap its count to 1).
    let mut succ = OwnedCsr::new();
    let mut pred = OwnedCsr::new();
    let mut scratch = Vec::new();
    let edges = [(0u32, 1u32); 4];
    let _ = IndexSpace::with(2, |blks| {
        OwnedCsr::build_pair_from_edges_within::<3>(
            &mut succ,
            &mut pred,
            blks,
            &edges,
            &mut scratch,
        )
    });
}

#[test]
fn build_pair_from_edges_accepts_edges_at_the_limit() {
    let mut succ = OwnedCsr::new();
    let mut pred = OwnedCsr::new();
    let mut scratch = Vec::new();
    let edges = [(0u32, 1u32), (1, 0), (0, 0)];
    IndexSpace::with(2, |blks| {
        OwnedCsr::build_pair_from_edges_within::<3>(
            &mut succ,
            &mut pred,
            blks,
            &edges,
            &mut scratch,
        )
    })
    .unwrap();
    assert_eq!(succ.offsets(), &[0, 2, 3]);
    assert_eq!(succ.row_slice(0), &[1, 0]);
    assert_eq!(succ.row_slice(1), &[0]);
    assert_eq!(pred.offsets(), &[0, 2, 3]);
    assert_eq!(pred.row_slice(0), &[1, 0]);
    assert_eq!(pred.row_slice(1), &[0]);
    // No edges at all commits two empty rows.
    IndexSpace::with(2, |blks| {
        OwnedCsr::build_pair_from_edges_within::<3>(&mut succ, &mut pred, blks, &[], &mut scratch)
    })
    .unwrap();
    assert_eq!(succ.offsets(), &[0, 0, 0]);
    assert!(succ.targets().is_empty() && pred.targets().is_empty());
}

/// Push `orphans` targets before the first row of a `rows`-row sequence,
/// then one target per row, and finish.
fn seq_with_orphans(succ: &mut OwnedCsr, rows: usize, orphans: u32) {
    IndexSpace::with2(rows, 3, |blks, cols| {
        succ.assign_offsets_zero(blks.len()).unwrap();
        let mut seq = succ.begin_sequential(blks, cols);
        for k in 0..orphans {
            seq.push(cols.expect(k % 3)).unwrap();
        }
        for b in blks.iter() {
            seq.begin_row(b);
            seq.push(cols.expect(0)).unwrap();
        }
        seq.finish();
    });
}

#[test]
#[should_panic(expected = "OwnedCsrSeq target pushed before the first row")]
fn owned_csr_seq_rejects_targets_before_the_first_row() {
    // H4b-F2: the orphans would lie before `offsets[0]`, in no row; a
    // transpose counts them but fills only targets in rows.
    seq_with_orphans(&mut OwnedCsr::new(), 2, 2);
}

#[test]
#[should_panic(expected = "OwnedCsrSeq target pushed before the first row")]
fn owned_csr_seq_rejects_targets_with_no_rows() {
    seq_with_orphans(&mut OwnedCsr::new(), 0, 1);
}

#[test]
fn owned_csr_seq_left_uncommitted_by_an_orphan_cannot_be_transposed() {
    let mut succ = OwnedCsr::new();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        seq_with_orphans(&mut succ, 2, 1)
    }));
    assert!(r.is_err());
    assert!(!succ.is_committed());
    let mut pred = OwnedCsr::new();
    let mut scratch = Vec::new();
    let t = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        pred.build_transpose(&succ, &mut scratch)
    }));
    assert!(t.is_err());
    // Without orphans the same sequence commits and transposes exactly.
    seq_with_orphans(&mut succ, 2, 0);
    assert_eq!(succ.offsets(), &[0, 1, 2]);
    pred.build_transpose(&succ, &mut scratch).unwrap();
    assert_eq!(pred.offsets(), &[0, 2, 2, 2]);
    assert_eq!(pred.targets(), &[0, 1]);
    let mut empty = OwnedCsr::new();
    seq_with_orphans(&mut empty, 0, 0);
    assert_eq!(empty.offsets(), &[0]);
    pred.build_transpose(&empty, &mut scratch).unwrap();
    assert!(pred.targets().is_empty());
}

#[test]
fn sequential_builder_orphan_prefix_reads_in_bounds() {
    // `VerifiedCsr` allows `offsets[0] > 0` (as `validate` does): the
    // targets before it are pushed `ValidIdx`s in no row. Every reader
    // stays inside the targets the builder pushed.
    IndexSpace::with2(2, 3, |rows, cols| {
        let (mut off, mut tgt) = (Vec::new(), Vec::new());
        let mut sb = SequentialCsrBuilder::new(rows, cols, &mut off, &mut tgt).unwrap();
        sb.push(cols.expect(2)).unwrap();
        sb.push(cols.expect(1)).unwrap();
        for r in rows.iter() {
            sb.begin_row(r);
            sb.push(cols.expect(0)).unwrap();
        }
        sb.finish(|edges, csr| {
            assert_eq!(csr.offsets(), &[2, 3, 4]);
            assert_eq!(edges.len(), 4);
            let all: Vec<u32> = edges.iter().map(|e| csr.target(e).raw()).collect();
            assert_eq!(all, [2, 1, 0, 0]);
            for r in rows.iter() {
                assert_eq!(csr.row_len(r), 1);
                assert_eq!(csr.row(r)[0].raw(), 0);
                let ids: Vec<u32> = csr.row_edges(r).map(|e| csr.target(e).raw()).collect();
                assert_eq!(ids, [0]);
            }
        });
    });
    IndexSpace::with2(0, 3, |rows, cols| {
        let (mut off, mut tgt) = (Vec::new(), Vec::new());
        let mut sb = SequentialCsrBuilder::new(rows, cols, &mut off, &mut tgt).unwrap();
        sb.push(cols.expect(1)).unwrap();
        sb.finish(|edges, csr| {
            assert_eq!(csr.offsets(), &[1]);
            assert_eq!(edges.len(), 1);
            assert_eq!(csr.targets()[0].raw(), 1);
        });
    });
}

#[test]
fn blocks_leave_a_dfs_order_as_if_the_walk_had_passed_them() {
    // 0 reaches 4, 4 reaches 2 and 3, 2 reaches 1; then 4 and 2 leave.
    let mut dfs = OwnedDfsOrder::default();
    IndexSpace::with(6, |blks| {
        let at = |b| blks.expect(b);
        dfs.reset(blks.len()).unwrap();
        let mut w = dfs.start_root(blks, at(0)).unwrap();
        for (from, to) in [(0, 4), (4, 2), (2, 1), (4, 3)] {
            w.discover(at(from), at(to)).unwrap();
        }
    });
    let mut numbers = vec![7; 2];
    dfs.take_out(|b| b == 4 || b == 2, &mut numbers).unwrap();
    assert_eq!(dfs.vertices(), &[0, 1, 3]);
    assert_eq!(dfs.parents(), &[NO_INDEX, 0, 0]);
    assert_eq!(dfs.indices(), &[0, 1, NO_INDEX, 2, NO_INDEX, NO_INDEX]);
}
