//! Of two attributes that say the same thing, the first counts.
#[test]
#[ignore = "slow"]
#[ignore = "flaky"]
fn skipped() {
    panic!("never runs");
}

#[test]
#[should_panic(expected = "first")]
#[should_panic(expected = "second")]
fn panics() {
    panic!("the first message");
}
