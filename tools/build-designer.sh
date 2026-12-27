#!/usr/bin/env bash
# Build the designer's two wasm modules.
#
#   tools/build-designer.sh             the committed build in apps/designer/web/pkg
#   tools/build-designer.sh --test-key  a build in target/designer-test/pkg that accepts keys signed
#                                       with the public test seed; the judges serve it, nobody ships it
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/apps/designer/web/pkg"
FEATURES=()
if [[ "${1:-}" == "--test-key" ]]; then
  OUT="$ROOT/target/designer-test/pkg"
  FEATURES=(--features test-key)
fi
# The public half of the test seed. The build that ships must not contain it.
TEST_PUBLIC_KEY="6kpsY-KcUgq-9VB7Ey7F-ZVHdq6-vnuSQh7qaRRG0iw"

rm -rf "$OUT"
mkdir -p "$OUT"
for crate in wasm sheet; do
  dir="$ROOT/apps/designer/$crate"
  features=()
  name=batchmark_designer_sheet
  if [[ "$crate" == "wasm" ]]; then
    name=batchmark_designer_wasm
    features=("${FEATURES[@]}")
  fi
  cargo build --quiet --release --locked --target wasm32-unknown-unknown \
    --manifest-path "$dir/Cargo.toml" "${features[@]}"
  wasm-bindgen --target web --remove-name-section --remove-producers-section --no-typescript --out-dir "$OUT" \
    "$dir/target/wasm32-unknown-unknown/release/$name.wasm"
done

if [[ ${#FEATURES[@]} -eq 0 ]] && grep -q -- "$TEST_PUBLIC_KEY" "$OUT/batchmark_designer_wasm_bg.wasm"; then
  echo "the shipped build accepts test keys" >&2
  exit 1
fi
