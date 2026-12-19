use super::*;
use urc_lowir::{
    lowir_builder_h::{BodyParts, FunctionBuilder},
    lowir_program_h::FunctionBody,
    lowir_text_reader_cpp::read_program_text,
};

fn identity() -> Program {
    let mut program = Program::new().unwrap();
    let text = ByteString::from_bytes(
        b"function @identity(%arg : i64) -> i64 {\n  block ^entry:\n    return i64 %arg\n}\n",
    )
    .unwrap();
    let name = ByteString::from_bytes(b"identity.lowir").unwrap();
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
