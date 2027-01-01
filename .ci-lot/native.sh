#!/usr/bin/env bash
set -u
cargo build --locked --release -p dartforge-cli --features dartforge-cli/native,dartforge-cli/jit 2>&1 | tail -2
timeout 2700 python3 .ci-lot/deep.py target/release 4 '^(aot|aot-optimize|run|compile-wasm) '
