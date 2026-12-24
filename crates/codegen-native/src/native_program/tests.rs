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
