#!/usr/bin/env bash
# Regenerates the C header (cbindgen, driven by native/fluoro-ffi/build.rs) and the Dart
# bindings (ffigen). Neither output is committed.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --manifest-path native/Cargo.toml --package fluoro-ffi
fvm dart run ffigen --config ffigen.yaml
