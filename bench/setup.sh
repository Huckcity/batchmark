#!/usr/bin/env bash
# One-shot setup for every judge dependency. No root; all tools land in gitignored bench/tools/.
# Idempotent: safe to rerun. Usage: bench/setup.sh [--skip-corpus]
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TOOLS="$ROOT/bench/tools"
ROOTFS="$TOOLS/root"
RPMS="$TOOLS/rpms"
BIN="$ROOT/bench/bin"
SKIP_CORPUS=0
[ "${1:-}" = "--skip-corpus" ] && SKIP_CORPUS=1

say() { printf '\n== %s\n' "$*"; }
ok() { printf '   ok: %s\n' "$*"; }

mkdir -p "$TOOLS" "$ROOTFS" "$BIN" "$RPMS" "$ROOT/corpus"

say "0/6 CLI (release build)"
if [ ! -x "$ROOT/target/release/batchmark" ]; then
  ( cd "$ROOT" && CARGO_BUILD_JOBS=4 cargo build --release )
fi
ok "target/release/batchmark"

say "1/6 judge binaries (x86-64 RPMs, no root)"
if [ ! -x "$ROOTFS/usr/bin/zint" ] || [ ! -x "$ROOTFS/usr/bin/zbarimg" ]; then
  if ! command -v dnf >/dev/null 2>&1; then
    echo "dnf is required to fetch judge RPMs on this machine" >&2
    exit 1
  fi
  ( cd "$RPMS" && dnf -q -y download zbar zbar-libs zbar-devel zint libdmtx GraphicsMagick )
  for rpm in "$RPMS"/*.x86_64.rpm; do
    rpm2cpio "$rpm" | ( cd "$ROOTFS" && cpio -idmu --quiet )
  done
fi
[ -x "$ROOTFS/usr/bin/zint" ] && ok "zint $("$ROOTFS/usr/bin/zint" --version 2>/dev/null | head -1)"
[ -x "$ROOTFS/usr/bin/zbarimg" ] && ok "zbar $(LD_LIBRARY_PATH="$ROOTFS/usr/lib64" "$ROOTFS/usr/bin/zbarimg" --version 2>/dev/null | head -1)"

say "2/6 zbar raw bridge"
if [ ! -x "$BIN/zbarraw" ]; then
  gcc -O2 -I"$ROOTFS/usr/include" "$BIN/zbarraw.c" -o "$BIN/zbarraw" \
    -L"$ROOTFS/usr/lib64" -lzbar -Wl,-rpath,"$ROOTFS/usr/lib64"
fi
ok "bench/bin/zbarraw"

say "3/6 GS1 reference engine + CLI"
if [ ! -d "$TOOLS/gs1-syntax-engine" ]; then
  git clone --depth 1 https://github.com/gs1/gs1-syntax-engine.git "$TOOLS/gs1-syntax-engine"
fi
if [ ! -f "$TOOLS/gs1-syntax-engine/src/c-lib/build/libgs1encoders.so" ]; then
  make -C "$TOOLS/gs1-syntax-engine/src/c-lib" -j4 lib app-cpp
fi
if [ ! -x "$TOOLS/bin/gs1check" ]; then
  mkdir -p "$TOOLS/bin"
  cp "$ROOT/bench/gs1check.cpp" "$TOOLS/gs1-syntax-engine/src/c-lib/gs1check.cpp"
  ( cd "$TOOLS/gs1-syntax-engine/src/c-lib" && \
    g++ -std=c++17 -O2 -I. gs1check.cpp -o "$TOOLS/bin/gs1check" \
      -Lbuild -lgs1encoders -Wl,-rpath,"$PWD/build" )
fi
ok "bench/tools/bin/gs1check"

say "4/6 GS1 dictionary + EPCIS schemas"
if [ ! -d "$TOOLS/gs1-syntax-dictionary" ]; then
  git clone --depth 1 https://github.com/gs1/gs1-syntax-dictionary.git "$TOOLS/gs1-syntax-dictionary"
fi
if [ ! -d "$TOOLS/EPCIS/JSON-Schema" ]; then
  git clone --depth 1 https://github.com/gs1/EPCIS.git "$TOOLS/EPCIS"
fi
mkdir -p "$ROOT/corpus/epcis" "$ROOT/corpus/gs1"
cp -r "$TOOLS/EPCIS/JSON-Schema" "$ROOT/corpus/epcis/"
rm -rf "$ROOT/corpus/epcis/examples" && cp -r "$TOOLS/EPCIS/JSON" "$ROOT/corpus/epcis/examples"
cp "$TOOLS/gs1-syntax-dictionary/gs1-syntax-dictionary.txt" "$ROOT/corpus/gs1/"
cp "$TOOLS/gs1-syntax-engine/src/c-lib/gs1-syntax-dictionary.txt" "$ROOT/corpus/gs1/dictionary-engine.txt"
ok "schemas and examples copied to corpus/"

say "5/6 Python judge dependencies (user site)"
python3 -m pip install --user --quiet zxing-cpp jsonschema pillow requests python-barcode
ok "zxing-cpp, jsonschema, pillow, requests, python-barcode"

say "6/6 corpus"
if [ "$SKIP_CORPUS" = "0" ]; then
  "$ROOT/corpus/fetch.sh"
else
  echo "   skipped (--skip-corpus)"
fi

say "verification"
missing=0
check() { if [ -e "$1" ]; then printf '   ok: %s\n' "$2"; else printf '   MISSING: %s\n' "$2"; missing=1; fi; }
check "$ROOT/target/release/batchmark" "cli (cargo build --release)"
check "$ROOTFS/usr/bin/zint" "zint"
check "$ROOTFS/usr/bin/zbarimg" "zbar"
check "$BIN/zbarraw" "zbarraw"
check "$TOOLS/bin/gs1check" "gs1check"
check "$ROOT/corpus/zpl" "zpl corpus"
check "$ROOT/corpus/labelary" "labelary corpus"
check "$ROOT/corpus/epcis/JSON-Schema" "epcis schemas"
if [ "$missing" = "0" ]; then echo "setup complete"; else echo "setup incomplete (see MISSING above)"; exit 1; fi
