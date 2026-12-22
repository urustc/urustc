use super::{body_of, optimize};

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
fn rejoin_an_integer_from_more_than_two_fields() {
    let input = "
function @word(%x : i64, %y : i64) -> i64 {
  block ^entry:
    %low = convert trunc u32 i64 %x
    %p = convert zext i64 u32 %low
    %at32 = binary ushr i64 %x, 32
    %half = convert trunc u16 i64 %at32
    %h = convert zext i64 u16 %half
    %m = binary shl i64 %h, 32
    %a = binary or i64 %p, %m
    %at48 = binary ushr i64 %x, 48
    %byte = convert trunc u8 i64 %at48
    %v = convert zext i64 u8 %byte
    %s = binary shl i64 %v, 48
    %b = binary or i64 %a, %s
    %last = binary ushr i64 %x, 56
    %t = binary shl i64 %last, 56
    %whole = binary or i64 %b, %t
    return i64 %whole
}";
    for source in [
        input.to_owned(),
        input.replace("ushr", "shr"),
        input
            .replace("%p, %m", "%m, %p")
            .replace("%a, %s", "%s, %a")
            .replace("%b, %t", "%t, %b"),
        input.replace(
            "%p = convert zext i64 u32 %low",
            "%p = binary and i64 %x, 4294967295",
        ),
    ] {
        let output = optimize(&source);
        assert!(output.contains("return i64 %x"), "{output}");
    }
    for source in [
        input.replace("%x, 48", "%y, 48"),
        input.replace("%x, 32", "%x, 31"),
        input.replace("%v, 48", "%v, 47"),
        input.replace("u16", "u8"),
        input.replace("zext i64 u8", "sext i64 u8"),
        input.replace("%a, %s", "%p, %s"),
    ] {
        let output = optimize(&source);
        assert!(!output.contains("return i64 %x"), "{source}\n{output}");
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

#[test]
fn shared_complement_requires_the_same_selected_bits() {
    let source = r#"
function @search_mask(%x : i64) -> i64 {
  block ^entry:
    %control = binary sub i64 %x, 2314885530818453536
    %high = unary bitnot i64 %x
    %a = binary and i64 %control, %high
    %quote = binary xor i64 %x, 2459565876494606882
    %notq = unary bitnot i64 %quote
    %q = binary sub i64 %quote, 72340172838076673
    %b = binary and i64 %q, %notq
    %ab = binary or i64 %a, %b
    %slash = binary xor i64 %x, 6655295901103053916
    %nots = unary bitnot i64 %slash
    %s = binary sub i64 %slash, 72340172838076673
    %c = binary and i64 %s, %nots
    %all = binary or i64 %c, %ab
    %selected = binary and i64 %all, -9187201950435737472
    return i64 %selected
}

"#;
    let out = optimize(source);
    let body = body_of(&out, "search_mask");
    assert_eq!(body.matches("unary bitnot").count(), 1, "{body}");

    for different in [
        source.replace("6655295901103053916", "6655295901103054044"),
        source.replace("-9187201950435737472", "-9187201950435737470"),
        source
            .replace("%x : i64", "%x : i64, %y : i64")
            .replace("xor i64 %x, 6655", "xor i64 %y, 6655"),
    ] {
        let out = optimize(&different);
        let body = body_of(&out, "search_mask");
        assert!(body.matches("unary bitnot").count() > 1, "{body}");
    }
}
