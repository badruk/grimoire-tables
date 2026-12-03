# Build dir is overridable: CARGO_TARGET_DIR=... make build
CARGO_TARGET_DIR ?= target
export CARGO_TARGET_DIR

CARGO := $(shell command -v cargo 2>/dev/null || echo $(HOME)/.cargo/bin/cargo)
WASM := $(CARGO_TARGET_DIR)/wasm32-unknown-unknown/release/grimoire_tables.wasm

.PHONY: build package test check codata-check

build:
	$(CARGO) build --release --target wasm32-unknown-unknown

package: build
	cp $(WASM) tables.bin
	python3 tools/package.py

test:
	$(CARGO) test

check:
	python3 tools/package.py --check

NIST_URL := https://physics.nist.gov/cuu/Constants/Table/allascii.txt

codata-check:
	mkdir -p $(CARGO_TARGET_DIR)
	test -f $(CARGO_TARGET_DIR)/allascii.txt || curl -sSL -o $(CARGO_TARGET_DIR)/allascii.txt $(NIST_URL)
	python3 tools/codata.py check $(CARGO_TARGET_DIR)/allascii.txt data/constants.toml

# Run the built package in Grimoire's headless runner (GRIMOIRE_SRC, default ../grimoire-scribe,
# needs `make headless` built there); screenshots land in $(CARGO_TARGET_DIR)/shots.
.PHONY: headless
headless: package
	sh tools/headless.sh
