# Workspace validation and assignment checks.
PYTHON ?= python3
.PHONY: check fmt format-check sizes duplicates lint quality test review boundaries
check:
	cargo check --workspace --all-features --all-targets --locked
fmt format-check sizes duplicates lint:
	$(PYTHON) tools/quality.py $@
review:
	$(PYTHON) tools/quality.py format-check --files $(FILES)
	$(PYTHON) tools/quality.py sizes --files $(FILES)
boundaries:
	$(PYTHON) tools/boundaries.py
	$(PYTHON) tools/safety.py
quality: boundaries
	$(PYTHON) tools/quality.py check
test:
	cargo test --workspace --locked

PA ?= 1 2 3 4
.PHONY: course-test
course-test:
	$(PYTHON) tools/course.py $(if $(BIN_DIR),--bin-dir "$(BIN_DIR)",) $(PA)

.PHONY: wasm
wasm:
	sh tools/wasm.sh

.PHONY: validation
validation:
	$(PYTHON) tools/validation.py $(if $(BIN_DIR),--bin-dir "$(BIN_DIR)",) $(foreach name,$(FEATURES),--feature $(name))
