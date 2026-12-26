use super::parse_program;
use crate::dead_code_cpp::remove_dead_code;
use crate::field_access_cpp::READ_PACKED_FIELDS;
use crate::function_ir_h::{count_uses, map_instruction_blocks};
use crate::lowir_instruction_h::kNoId;
use crate::optimizer_h::OptimizerStats;
use crate::passes_h::with_function_context;

#[test]
fn packed_fields_shares_counts_with_the_next_pass() {
    let mut program = parse_program(
        "
function @low(%x : i32, %y : i32, %flag : i32) -> u8 {
  block ^entry:
    %word = select i32 %flag, %x, %y
    %lo = convert trunc u8 i32 %word
    return u8 %lo
}",
    );
    let mut stats = OptimizerStats::default();
    with_function_context(&mut program, 0, &mut stats, 3, |c| {
        c.running = Some(&READ_PACKED_FIELDS);
        assert!(!(READ_PACKED_FIELDS.run)(c).unwrap());
        assert_eq!(c.uses_version, c.version);
        assert_eq!(&c.uses[..5], &[1, 1, 1, 1, 1]);
    });
}

#[test]
fn shared_tables_count_phi_inputs_and_skip_detached_instructions() {
    let mut program = parse_program(
        "
function @choose(%x : u32, %flag : i32) -> u32 {
  block ^entry:
    %dead = binary add u32 %x, %x
    branch %flag, ^join, ^other
  block ^other:
    %twice = binary add u32 %x, %x
    jump ^join
  block ^join:
    %result = phi u32 [^entry: %x, ^other: %twice]
    return u32 %result
}",
    );
    let mut stats = OptimizerStats::default();
    with_function_context(&mut program, 0, &mut stats, 3, |c| {
        let dead = c.body.blocks[0].first;
        assert!(remove_dead_code(c).unwrap());
        let mut uses = Vec::new();
        let mut blocks = Vec::new();
        count_uses(&c.body, &mut uses).unwrap();
        map_instruction_blocks(&c.body, &mut blocks).unwrap();
        assert_eq!(uses[0], 3);
        assert_eq!(blocks[dead as usize], kNoId);

        // Both cold, then one table missing at a time.
        for missing in 0..3 {
            if missing == 1 {
                c.invalidate_block_of();
                c.block_of.clear();
            } else if missing == 2 {
                c.invalidate_uses();
                c.uses.clear();
            }
            c.entry_uses_and_blocks(None, true).unwrap();
            assert_eq!(c.uses, uses);
            assert_eq!(c.block_of, blocks);
            assert_eq!((c.uses_version, c.block_of_version), (c.version, c.version));
        }
        // A nested caller cannot publish a snapshot for the outer pass.
        c.entry_uses_and_blocks(Some(&READ_PACKED_FIELDS), true)
            .unwrap();
        assert_ne!(c.uses_version, c.version);
        assert_ne!(c.block_of_version, c.version);
    });
}
