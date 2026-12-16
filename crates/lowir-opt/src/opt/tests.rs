use crate::compat::byte_string::ByteString;
use crate::lowir_program_h::Program;
use crate::lowir_text_reader_cpp::read_program_text;
use crate::lowir_text_writer_cpp::write_program;
use crate::optimizer_h::{OptimizerOptions, optimize_program};

fn optimize(source: &str) -> String {
    optimize_for_target(source, false)
}

fn optimize_for_target(source: &str, split_integer_reductions: bool) -> String {
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"test.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    let opts = OptimizerOptions {
        level: 3,
        split_integer_reductions,
        verify_passes: true,
        ..Default::default()
    };
    optimize_program(&mut program, &opts, None).unwrap();
    let mut text = ByteString::new();
    write_program(&program, &mut text).unwrap();
    String::from_utf8(text.as_bytes().to_vec()).unwrap()
}

#[path = "integer_patterns/tests.rs"]
mod integer_patterns;
#[path = "jump_threading/tests.rs"]
mod jump_threading;
#[path = "loop_vectorizer/tests.rs"]
mod loop_vectorizer;

#[test]
fn join_adjacent_fields_in_bounded_result_storage() {
    let source = "
function @pair(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=8], %lo : u32, %hi : i32) -> void {
  block ^entry:
    store u32 %lo, %out
    %p = index u8 %out, 4
    store i32 %hi, %p
    return void
}";
    let output = optimize(source);
    assert!(
        output.contains("store i64") && output.contains("shl"),
        "{output}"
    );
    let ordinary = source.replace(
        " [pass=indirect_result, alias=exclusive_result, object_bytes=8]",
        "",
    );
    let output = optimize(&ordinary);
    assert!(!output.contains("store i64"), "{output}");
}
