#!/usr/bin/env bash
# Copy the built WASM designer into the site tree for deployment (gitignored artifact).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
rm -rf "$ROOT/site/designer"
mkdir -p "$ROOT/site/designer"
cp -r "$ROOT/apps/designer/web/." "$ROOT/site/designer/"
