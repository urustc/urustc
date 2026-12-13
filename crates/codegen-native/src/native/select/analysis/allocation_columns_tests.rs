use super::*;

#[test]
fn layout_rows_include_the_original_successor_sentinel() {
    let blocks = [
        BlockInfo {
            count: 6,
            ..BlockInfo::default()
        },
        BlockInfo {
            count: 9,
            ..BlockInfo::default()
        },
    ];
    let rows = AllocationBlockColumns::new(&[0, 16, 38], &blocks, &[0, 2, 3]);
    let first = rows.row(0);
    let last = rows.row(1);
    assert_eq!(
        (
            first.base(),
            first.instruction_count(),
            first.successor_count()
        ),
        (0, 6, 2)
    );
    assert_eq!(
        (
            last.base(),
            last.instruction_count(),
            last.successor_count()
        ),
        (16, 9, 1)
    );
}

#[test]
#[should_panic(expected = "allocation block row outside its columns")]
fn an_offset_without_a_successor_does_not_admit_a_row() {
    let blocks = [BlockInfo::default()];
    let rows = AllocationBlockColumns::new(&[0, 4], &blocks, &[0]);
    let _ = rows.row(0);
}
