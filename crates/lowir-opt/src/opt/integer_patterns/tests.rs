use super::Program;
use crate::compat::byte_string::ByteString;
use crate::lowir_text_reader_cpp::read_program_text;
use crate::lowir_text_writer_cpp::write_program;
use crate::optimizer_h::{OptimizerOptions, optimize_program};

fn optimize(source: &str) -> String {
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"fields.lowir").unwrap();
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
        verify_passes: true,
        ..Default::default()
    };
    optimize_program(&mut program, &opts, None).unwrap();
    let mut text = ByteString::new();
    write_program(&program, &mut text).unwrap();
    String::from_utf8(text.as_bytes().to_vec()).unwrap()
}

const REJOIN: &str = "
function @rejoin(%x : i64, %y : i64) -> i64 {
  block ^entry:
    %low = convert trunc u32 i64 %x
    %lo = convert zext i64 u32 %low
    %shifted = binary ushr i64 %x, 32
    %hi = binary shl i64 %shifted, 32
    %result = binary or i64 %lo, %hi
    return i64 %result
}";

#[test]
fn rejoin_split_integer_fields() {
    for source in [
        REJOIN.to_owned(),
        REJOIN
            .replace("ushr", "shr")
            .replace("%lo, %hi", "%hi, %lo"),
        REJOIN.replace(
            "%lo = convert zext i64 u32 %low",
            "%lo = binary and i64 %x, 4294967295",
        ),
    ] {
        let output = optimize(&source);
        assert!(output.contains("return i64 %x"), "{output}");
    }
}

#[test]
fn keep_unrelated_or_misaligned_fields() {
    for source in [
        REJOIN.replace("ushr i64 %x", "ushr i64 %y"),
        REJOIN.replace("%shifted, 32", "%shifted, 31"),
        REJOIN.replace("zext", "sext"),
        REJOIN.replace("u32", "u16"),
        REJOIN.replace(
            "%lo = convert zext i64 u32 %low",
            "%lo = binary and i64 %x, 255",
        ),
    ] {
        let output = optimize(&source);
        assert!(!output.contains("return i64 %x"), "{output}");
    }
}
