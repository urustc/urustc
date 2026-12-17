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

#[test]
fn promote_word_spanning_two_copies() {
    let read = "
function @read(%a : i64, %b : i64) -> i64 {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    %q = index u8 %p, 8
    %r = index u8 %p, 4
    store i64 %a, %p
    store i64 %b, %q
    %x = load i64 %r
    return i64 %x
}";
    let output = optimize(read);
    assert!(
        !output.contains("slot $")
            && output.contains("ushr i64 %a, 32")
            && output.contains("shl i64 %b, 32"),
        "{output}"
    );
    let output = optimize(&read.replace("%p, 4", "%p, 3"));
    assert!(output.contains("load i64"), "{output}");
}

#[test]
fn preserve_outer_halves_of_split_store() {
    let output = optimize(
        "
function @write(%a : i64, %b : i64, %x : i64, %out : ptr) -> void {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    %q = index u8 %p, 8
    %r = index u8 %p, 4
    store i64 %a, %p
    store i64 %b, %q
    store i64 %x, %r
    copyobj 16x8 %p, %out
    return void
}",
    );
    assert!(
        !output.contains("slot $")
            && output.contains("and i64 %a, 4294967295")
            && output.contains("and i64 %b, -4294967296")
            && output.matches("store i64").count() == 2,
        "{output}"
    );
}

#[test]
fn branch_through_negated_comparison_preserves_the_hot_edge() {
    let source = "
declare function @missing() -> void
declare function @present() -> void
function @negated(%byte : u8) -> void {
  block ^entry:
    %is_tag = cmp eq u8 %byte, 3
    %bit = convert trunc i1 i64 %is_tag
    %other = unary not i1 %bit
    branch likely %other, ^miss, ^hit
  block ^miss:
    call void @missing()
    return void
  block ^hit:
    call void @present()
    return void
}";
    for (before, after) in [("likely ", "unlikely "), ("unlikely ", "likely "), ("", "")] {
        let output = optimize(&source.replace("likely ", before));
        assert!(
            output.contains(&format!("branch {after}%is_tag, ^hit, ^miss")),
            "{output}"
        );
        assert!(
            !output.contains("unary not") && !output.contains("convert trunc"),
            "{output}"
        );
    }
}
