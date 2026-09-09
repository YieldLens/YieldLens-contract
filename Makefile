.PHONY: all build test clean

all: build

build:
	cargo build --workspace

test:
	cargo test --workspace


clean:
	cargo clean

build-release:
	cargo build --workspace --release

build-wasm:
	cargo build --workspace --release --target wasm32-unknown-unknown
