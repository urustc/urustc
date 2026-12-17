use super::{optimize, optimize_for_target};

const REDUCE: &str = "
function @fold(%data : ptr, %len : i64) -> u32 {
  block ^start:
    jump ^loop
  block ^loop:
    %n = phi i64 [^start: 0, ^loop: %next]
    %acc = phi u32 [^start: 7, ^loop: %updated]
    %p = index u32 %data, %n
    %x = load typed u32 %p
    %updated = binary add u32 %acc, %x
    %next = binary add i64 %n, 1
    %more = cmp lt i64 %next, %len
    branch %more, ^loop, ^end
  block ^end:
    return u32 %updated
}
";

#[test]
fn paired_integer_sums_use_independent_accumulators() {
    let portable = optimize(REDUCE);
    assert_eq!(portable.matches("phi v128").count(), 1, "{portable}");
    let text = optimize_for_target(REDUCE, true);
    assert_eq!(text.matches("phi v128").count(), 2, "{text}");
    assert_eq!(text.matches("vector fromi32 7").count(), 1, "{text}");
    assert_eq!(text.matches("vector pzero").count(), 1, "{text}");
    assert_eq!(text.matches("vector paddd").count(), 5, "{text}");
}

#[test]
fn paired_word_sums_preserve_the_seed_and_combine_full_lanes() {
    let words = REDUCE.replace("u32", "i64");
    let stored = words
        .replace("%len : i64", "%len : i64, %out : ptr")
        .replace("    %next =", "    store i64 %updated, %out\n    %next =");
    for source in [&words, &stored] {
        let portable = optimize(source);
        assert_eq!(portable.matches("phi v128").count(), 1, "{portable}");
        let text = optimize_for_target(source, true);
        assert_eq!(text.matches("phi v128").count(), 2, "{text}");
        assert_eq!(text.matches("vector fromi64 7").count(), 1, "{text}");
        assert_eq!(text.matches("vector pzero").count(), 1, "{text}");
        assert_eq!(text.matches("vector paddq").count(), 4, "{text}");
        assert!(!text.contains("vector paddd"), "{text}");
    }
}

#[test]
fn other_reductions_keep_their_own_combiner() {
    let text = optimize_for_target(&REDUCE.replace("binary add u32", "binary xor u32"), true);
    assert_eq!(text.matches("phi v128").count(), 1, "{text}");
    assert!(!text.contains("vector paddd"), "{text}");
}
