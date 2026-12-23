# RUST_COMPILER and BIN_DIR refer to the student compiler and urustc stage tools.
.PHONY: test test-manifest
test test-manifest:
	@perl ../rust-course/test.pl "$(RUST_COMPILER)" $(if $(BIN_DIR),--bin-dir "$(BIN_DIR)") $(if $(CASE),--case "$(CASE)") $(if $(filter test-manifest,$@),--manifest-only)
