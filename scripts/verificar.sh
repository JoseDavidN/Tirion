#!/bin/sh
# Comprobación completa. Debe pasar antes de dar por terminado un cambio.
set -eu
cd "$(dirname "$0")/.."

cargo fmt --all --check
cargo clippy --locked --quiet --workspace --all-targets --target-dir build/cargo -- -D warnings
cmake -S . -B build -G Ninja -DTIRION_WERROR=ON >/dev/null
cmake --build build
ctest --test-dir build --output-on-failure
