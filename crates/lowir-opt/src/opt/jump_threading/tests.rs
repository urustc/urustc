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
fn keep_values_used_after_the_diamond() {
    let source = DIAMOND.replace(
        "return i64 %answer",
        "%both = binary xor i64 %answer, %bits\n    return i64 %both",
    );
    let output = optimize(&source);
    assert!(output.contains("binary xor i64"), "{output}");
}
