#!/bin/bash
# Builds web/outlooked.wasm, then the program (which holds the page and the wasm).
set -e; cd "$(dirname "$0")"
CARGO_PROFILE_RELEASE_OPT_LEVEL=s cargo rustc -q --release --lib --target wasm32-unknown-unknown --crate-type cdylib
cp target/wasm32-unknown-unknown/release/outlooked.wasm web/
cargo build -q --release
ls -la web/outlooked.wasm target/release/outlooked* | grep -E "wasm|exe$|outlooked$" | awk '{print $5, $NF}'
