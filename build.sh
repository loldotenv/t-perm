#!/bin/sh
set -e
cd "$(dirname "$0")"
cargo build --release --locked --lib --target-dir target --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/t_perm.wasm js/scrambler.wasm
chmod 644 js/scrambler.wasm
