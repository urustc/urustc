.PHONY: test
test:
	cargo build --release --locked --offline --target-dir target
	perl test.pl ./target/release/rust-tokens $(CASE)
