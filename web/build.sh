#!/usr/bin/env bash
# Sestaví webovou aplikaci do adresáře (výchozí target/web). Potřebuje cíl
# wasm32-unknown-unknown a wasm-bindgen ve stejné verzi, jaká je v Cargo.lock.
set -euo pipefail
cd "$(dirname "$0")/.."
out="${1:-target/web}"

cargo build --release --locked --target wasm32-unknown-unknown
mkdir -p "$out"
wasm-bindgen --target web --no-typescript --remove-name-section \
  --out-dir "$out" --out-name diffeq-lab \
  "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/diffeq-lab.wasm"
cp web/index.html assets/fonts/Inter-OFL.txt LICENSE "$out/"
echo "Hotovo: $out"
