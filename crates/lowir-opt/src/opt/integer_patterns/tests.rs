use super::optimize;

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
