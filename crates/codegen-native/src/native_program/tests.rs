use super::*;
use urc_lowir::{
    lowir_builder_h::{BodyParts, FunctionBuilder},
    lowir_program_h::FunctionBody,
    lowir_text_reader_cpp::read_program_text,
};

fn identity() -> Program {
    parse(b"function @identity(%arg : i64) -> i64 {\n  block ^entry:\n    return i64 %arg\n}\n")
}

fn parse(source: &[u8]) -> Program {
    let mut program = Program::new().unwrap();
    let text = ByteString::from_bytes(source).unwrap();
    let name = ByteString::from_bytes(b"test.lowir").unwrap();
    let mut error = ByteString::new();
    assert!(matches!(
        read_program_text(&mut program, &text, &name, &mut error),
        Ok(true)
    ));
    program
}

#[test]
fn owned_body_keeps_instruction_storage_and_rejects_a_second_commit() {
    let mut program = identity();
    let symbol = program.order[0];
    let mut instructions = program.functions[0]
        .body
        .get()
        .unwrap()
        .instructions
        .clone();
    instructions[0].location = 0;
    let address = instructions.as_ptr();
    let parts = BodyParts {
        instructions,
        layout: vec![0],
        temps: 1,
        ..BodyParts::default()
    };
    let mut body = FunctionBody::default();
    let mut builder =
        FunctionBuilder::on_program_and_body(&mut program, &mut body, symbol).unwrap();
    assert!(builder.commit_owned(parts).unwrap());
    assert_eq!(builder.body_ref().instructions.as_ptr(), address);
    assert_eq!(builder.body_ref().blocks[0].first, 0);
    assert_eq!(builder.body_ref().blocks[0].last, 0);
    assert!(!builder.commit_owned(BodyParts::default()).unwrap());
    assert_eq!(builder.construction_error(), c"body already constructed");
}

#[test]
fn native_entry_emits_an_object_and_rejects_invalid_levels() {
    let bytes = compile_object(identity(), 3, false).unwrap();
    assert!(bytes.starts_with(b"\x7fELF"));
    assert!(compile_object(identity(), 4, false).is_err());
}

#[test]
fn data_sections_leave_explicit_groups_and_comdats_intact() {
    let sections = SectionOptions {
        data_sections: true,
        ..Default::default()
    };
    let linux = |source: &[u8]| {
        let mut program = parse(source);
        program.target = target_h::Target::Linux;
        program
    };
    let fixed = b"global @a : i32 [section=.registry] = 1\n\
                  global @b : i32 [section=.registry] = 2\n\
                  global @c : i32 [binding=weak] = 3\n";
    assert_eq!(
        compile_object(linux(fixed), 0, true).unwrap(),
        compile_object_with_sections(linux(fixed), 0, true, sections).unwrap()
    );
    let ordinary = b"global @a : i32 = 1\nglobal @b : i32 = 2\n";
    assert_ne!(
        compile_object(linux(ordinary), 0, true).unwrap(),
        compile_object_with_sections(linux(ordinary), 0, true, sections).unwrap()
    );
    let mut darwin = identity();
    darwin.target = target_h::Target::MacOS;
    assert!(compile_object_with_sections(darwin, 0, false, sections).is_err());
}

mod threads;

/// The relocation types of an ELF object for AArch64, in the order of its code.
fn arm_relocations(object: &[u8]) -> Vec<u32> {
    let word = |at: usize, bytes: usize| {
        let mut value = [0; 8];
        value[..bytes].copy_from_slice(&object[at..at + bytes]);
        u64::from_le_bytes(value) as usize
    };
    let (headers, count) = (word(0x28, 8), word(0x3c, 2));
    let mut found = Vec::new();
    for header in (0..count).map(|at| headers + at * 64) {
        let (kind, start, size) = (
            word(header + 4, 4),
            word(header + 24, 8),
            word(header + 32, 8),
        );
        // The code's section is the first with relocations that have addends.
        if kind == 4 && found.is_empty() {
            found.extend(
                (start..start + size)
                    .step_by(24)
                    .map(|at| word(at + 8, 4) as u32),
            );
        }
    }
    found
}

#[test]
fn arm_code_asks_for_what_may_be_elsewhere() {
    use crate::aarch64_link_h::*;
    let object = |placement, level| {
        let mut program = parse(
            b"global @total : i64 [storage=thread_local] = 1\n\
              global @shared : i64 [binding=strong] = 1\n\
              declare global @environ : ptr\n\
              function @get(%x : i64) -> i64 {\n  block ^entry:\n\
                %a = load i64 @total\n    %b = load i64 @environ\n\
                %c = load i64 @shared\n    %d = binary add i64 %a, %b\n\
                %e = binary add i64 %d, %c\n    return i64 %e\n}\n",
        );
        program.target = target_h::Target::AArch64Linux;
        let sections = SectionOptions::default();
        arm_relocations(
            &compile_placed_object(program, level, placement, sections, Threads::ONE).unwrap(),
        )
    };
    let direct = [AdrPrelPage21, Ldst64Lo12];
    let table = [GotPage, GotLo12];
    let distance = [TlsAddHi12, TlsAddLo12];
    let fixed = Placement::default();
    let movable = Placement {
        movable: true,
        ..fixed
    };
    let loaded = Placement {
        loaded: true,
        ..movable
    };
    for level in [2, 3] {
        assert_eq!(
            object(fixed, level),
            [&distance[..], &direct, &direct].concat()
        );
        assert_eq!(
            object(movable, level),
            [&distance[..], &table, &direct].concat()
        );
        let descriptor = [
            TlsDescriptorPage,
            TlsDescriptorLoad,
            TlsDescriptorLo12,
            TlsDescriptorCall,
        ];
        assert_eq!(
            object(loaded, level),
            [&descriptor[..], &table, &direct].concat()
        );
    }
}
