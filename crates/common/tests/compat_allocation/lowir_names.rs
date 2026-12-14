// SPDX-License-Identifier: Apache-2.0

//! Allocation requests and cleanup for both LowIR spelling-table owners.
use crate::recorder::{record, trace};
use urc_memory::{arena_h::Arena, lowir_name_table_h::NameTable};

#[test]
fn lowir_name_table_failure_unwinds_index_entries_and_arena_in_order() {
    // Layouts on the pinned 64-bit host. An owned arena's storage is requested
    // before either vector. A borrowed table makes no such request.
    let expected: [(&str, &str); 4] = [
        ("32/8", "-32/8"),
        ("4096/4", "-4096/4"),
        ("8192/8", "-8192/8"),
        ("16384/16", "-16384/16"),
    ];
    for own in [false, true] {
        let offset = usize::from(!own);
        let sequence = &expected[offset..];
        for fail in 0..=sequence.len() {
            let (ok, events) = record(Some(fail), || {
                if own {
                    NameTable::new_owned().is_ok()
                } else {
                    let mut arena = Arena::new();
                    let ok = NameTable::new_borrowed(&mut arena).is_ok();
                    assert_eq!(arena.bytes_reserved(), if ok { 16 * 1024 } else { 0 });
                    ok
                }
            });
            assert_eq!(ok, fail == sequence.len());
            let mut want = sequence[..fail]
                .iter()
                .map(|(layout, _)| format!("+{layout}"))
                .collect::<Vec<_>>();
            if !ok {
                want.push(format!("!{}", sequence[fail].0));
            }
            // Release index then entry storage, then the arena block.
            // For the owned form the arena metadata allocation is last.
            want.extend(
                expected
                    .iter()
                    .enumerate()
                    .skip(1)
                    .chain(expected.iter().enumerate().take(1))
                    .filter(|(at, _)| (offset..offset + fail).contains(at))
                    .map(|(_, (_, drop))| (*drop).to_owned()),
            );
            assert_eq!(trace(&events), want, "owned={own}, refusal={fail}");
        }
    }
}
