#!/usr/bin/env sh
set -eu

# Run from the repository root.  cargo-horizon-mod fetches the signed SDK named
# by package.metadata.horizon before reading the path dependency.
cargo horizon-mod build --wasm
