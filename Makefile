# Build dir is overridable: CARGO_TARGET_DIR=... make build
CARGO_TARGET_DIR ?= /mnt/Data/build-cache/grimoire-tables
export CARGO_TARGET_DIR

CARGO := $(shell command -v cargo 2>/dev/null || echo $(HOME)/.cargo/bin/cargo)
WASM := $(CARGO_TARGET_DIR)/wasm32-unknown-unknown/release/grimoire_tables.wasm

.PHONY: build package test check

build:
	$(CARGO) build --release --target wasm32-unknown-unknown

package: build
	cp $(WASM) tables.bin
	python3 tools/package.py

test:
	$(CARGO) test

check:
	python3 tools/package.py --check
