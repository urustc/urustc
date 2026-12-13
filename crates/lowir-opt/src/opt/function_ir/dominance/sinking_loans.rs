use super::*;

fn source() -> FunctionBody {
    let mut body = FunctionBody::default();
    let mut record = make_instruction(Opcode::Copy, Type::scalar(TypeKind::I32));
    record.next = 1;
    body.instructions.push(record);
    record.next = kNoId;
    body.instructions.push(record);
    record.next = 0;
    body.instructions.push(record);
    body.blocks.push(Block {
        name: 0,
        kind: BlockKind::Plain,
        first: 2,
        last: 1,
    });
    body
}

#[test]
fn replay_replaces_scratch_and_keeps_link_order() {
    let body = source();
    let mut scratch = vec![99, 88];
    let window = InstructionWindow::new(&body);
    let order = window.collect_order(2, &mut scratch).unwrap();
    assert_eq!(order.len(), 3);
    let rows: Vec<_> = order
        .items()
        .rev()
        .map(|(id, inst)| (id, inst.next))
        .collect();
    assert_eq!(rows, [(1, kNoId), (0, 1), (2, 0)]);
    assert_eq!(scratch, [2, 0, 1]);
}

#[test]
fn marked_walk_preserves_kept_predecessor_and_unlinks_both_ends() {
    let mut body = source();
    let mut owner = MarkedInstructions::new(&mut body, &[0, 1, 1]);
    let mut block = owner.block(0);
    while let Some(link) = block.link() {
        if link.marked() {
            link.unlink();
        } else {
            link.keep();
        }
    }
    assert_eq!((body.blocks[0].first, body.blocks[0].last), (0, 0));
    assert!(body.instructions.iter().all(|inst| inst.next == kNoId));
}

#[test]
fn dominance_projection_bounds_all_columns() {
    let mut cfg = Cfg::default();
    assert!(cfg.dominance_columns().is_none());
    let tables = cfg.build_tables(CfgBuildKey(()));
    tables.block_count = 2;
    IndexSpace::with(2, |blks| {
        tables.rpo.push(blks, blks.expect(0)).unwrap();
        tables.rpo.push(blks, blks.expect(1)).unwrap();
        let mut idom = tables.idom.assign_none_dense(blks, blks).unwrap();
        idom[blks.expect(1)] = blks.expect(0).opt();
    });
    tables.dom_in = vec![1, 2];
    tables.dom_out = vec![4, 3];
    tables.rpo_index = vec![0, 1];
    let window = cfg.dominance_columns().unwrap();
    let (root, leaf) = window.pair(0, 1);
    assert_eq!(
        (root.start(), root.end(), root.rpo(), root.parent()),
        (1, 4, 0, kNoId)
    );
    assert_eq!(
        (leaf.start(), leaf.end(), leaf.rpo(), leaf.parent()),
        (2, 3, 1, 0)
    );
}
