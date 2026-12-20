#!/bin/sh
# Comprobación completa. Debe pasar antes de dar por terminado un cambio.
set -eu
cd "$(dirname "$0")/.."

# Compila sin optimizar y en otra carpeta: es más rápido y no toca build/tirion
build=build/verificar
cargo fmt --all --check
cargo clippy --locked --quiet --workspace --all-targets --target-dir $build/cargo -- -D warnings
cmake -S . -B $build -G Ninja -DCMAKE_BUILD_TYPE=Debug -DTIRION_WERROR=ON >/dev/null
cmake --build $build
ctest --test-dir $build --output-on-failure --parallel 2
