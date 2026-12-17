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

#[test]
fn discard_only_bits_shifted_past_the_result() {
    let tag = "
function @tag(%a : i64) -> u8 {
  block ^entry:
    %high = binary shl i64 %a, 8
    %tag = convert trunc u8 i64 %high
    return u8 %tag
}";
    assert!(optimize(tag).contains("return u8 0"));
    assert!(!optimize(&tag.replace("%a, 8", "%a, 7")).contains("return u8 0"));
    let pair = "
function @pair(%a : i64, %b : i64) -> i64 {
  block ^entry:
    %high = binary shl i64 %b, 32
    %both = binary or i64 %a, %high
    %result = binary shl i64 %both, 32
    return i64 %result
}";
    assert!(!optimize(pair).contains("binary or"));
    assert!(optimize(&pair.replace("%b, 32", "%b, 31")).contains("binary or"));
}
