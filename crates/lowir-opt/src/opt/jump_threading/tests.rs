use super::optimize;

// The control tag and the two payloads are merged in the same block.
// Both incoming edges select a known arm, each with its own payload.
const DIAMOND: &str = "
function @choose(%x : u32) -> i64 {
  block ^entry:
    %empty = cmp eq u32 %x, 0
    branch %empty, ^join, ^pack
  block ^pack:
    %other = binary xor u32 %x, 7
    %a = convert zext i64 u32 %x
    %b = convert zext i64 u32 %other
    %upper = binary shl i64 %b, 32
    %packed = binary or i64 %a, %upper
    jump ^join
  block ^join:
    %first = phi i64 [^entry: 19, ^pack: 0]
    %last = phi i64 [^entry: 11, ^pack: 0]
    %bits = phi i64 [^entry: 1, ^pack: %packed]
    %tag = phi i64 [^entry: 1, ^pack: 0]
    %ok = cmp eq i64 %tag, 0
    branch %ok, ^yes, ^no
  block ^no:
    %error = binary xor i64 %first, %last
    jump ^finish
  block ^yes:
    %low = convert trunc u32 i64 %bits
    %hi = binary ushr i64 %bits, 32
    %lo = convert zext i64 u32 %low
    %top = binary shl i64 %lo, 32
    %value = binary or i64 %hi, %top
    jump ^finish
  block ^finish:
    %answer = phi i64 [^no: %error, ^yes: %value]
    return i64 %answer
}";

#[test]
fn forward_each_payload_to_its_private_arm() {
    for source in [
        DIAMOND.to_owned(),
        DIAMOND
            .replace("cmp eq i64", "cmp ne i64")
            .replace("^yes, ^no", "^no, ^yes"),
    ] {
        let output = optimize(&source);
        assert!(
            output.contains("24") && !output.contains("ushr"),
            "{output}"
        );
    }
}

#[test]
fn thread_only_fully_determined_low_bits() {
    let packed = DIAMOND.replace(
        "phi i64 [^entry: 1, ^pack: 0]",
        "convert trunc u8 i64 %bits",
    );
    for (op, mask, partial, tag) in [("or", 255, 254, 255), ("and", -256, -255, 0)] {
        let make = |bits: i32| {
            packed
                .replace("or i64 %a, %upper", &format!("{op} i64 %a, {bits}"))
                .replace("cmp eq i64 %tag, 0", &format!("cmp eq u8 %tag, {tag}"))
        };
        let source = make(mask);
        let output = optimize(&source);
        assert_eq!(output.matches("branch ").count(), 1, "{output}");
        assert!(output.contains("24") && output.contains("shl"), "{output}");
        let output = optimize(&make(partial));
        assert_eq!(output.matches("branch ").count(), 2, "{output}");
    }
}

#[test]
fn keep_values_used_after_the_diamond() {
    let source = DIAMOND.replace(
        "return i64 %answer",
        "%both = binary xor i64 %answer, %bits\n    return i64 %both",
    );
    let output = optimize(&source);
    assert!(output.contains("binary xor i64"), "{output}");
}

#[test]
fn propagate_shared_words_into_a_nested_tag_test() {
    let source = "
function @peek(%ok : u32, %a : i64, %b : i64, %c : i64) -> i64 {
  block ^entry:
    branch %ok, ^some, ^join
  block ^some:
    jump ^join
  block ^join:
    %bits = phi i64 [^some: %a, ^entry: %b]
    %last = phi i64 [^some: %b, ^entry: %c]
    %tag = phi i64 [^some: 0, ^entry: 1]
    %success = cmp eq i64 %tag, 0
    branch %success, ^test, ^err
  block ^test:
    %present = cmp eq i64 %bits, 1
    branch %present, ^value, ^empty
  block ^value:
    %v = binary add i64 %last, 7
    return i64 %v
  block ^empty:
    return i64 0
  block ^err:
    %error = binary xor i64 %bits, %last
    return i64 %error
}";
    let output = optimize(source);
    assert!(output.contains("binary xor i64 %b, %c"), "{output}");
    assert!(output.contains("binary add i64 %b, 7"), "{output}");
}
