# Needs: rustup target add wasm32-unknown-unknown
# GRIMOIRE is a Grimoire checkout (for tools/widget-pack.sh and the headless runner).
GRIMOIRE ?= ../grimoire-scribe

WASM := target/wasm32-unknown-unknown/release/grimoire_pomodoro.wasm

.PHONY: all test build pack check

all: test pack

test:
	cargo test

build:
	cargo build --release --target wasm32-unknown-unknown

# copies the module to pomodoro.wasm and writes its size and SHA-256 into package.yaml
pack: build
	$(GRIMOIRE)/tools/widget-pack.sh . $(WASM)

# opens the packed widget in Grimoire's headless runner (see tests/run-headless.sh)
check:
	tests/run-headless.sh $(GRIMOIRE)
