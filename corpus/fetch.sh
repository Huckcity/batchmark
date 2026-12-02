#!/usr/bin/env bash
# Rebuild the gitignored corpus: ZPL templates, Labelary goldens, EPCIS schemas, GS1 dictionary.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$ROOT/corpus"/{zpl,labelary,epcis,gs1}

python3 "$ROOT/corpus/gen_zpl.py"

if [ -d "$ROOT/bench/tools/EPCIS/JSON-Schema" ]; then
  cp -r "$ROOT/bench/tools/EPCIS/JSON-Schema" "$ROOT/corpus/epcis/"
  rm -rf "$ROOT/corpus/epcis/examples" && cp -r "$ROOT/bench/tools/EPCIS/JSON" "$ROOT/corpus/epcis/examples"
else
  git clone --depth 1 https://github.com/gs1/EPCIS "$ROOT/bench/tools/EPCIS"
  cp -r "$ROOT/bench/tools/EPCIS/JSON-Schema" "$ROOT/corpus/epcis/"
  rm -rf "$ROOT/corpus/epcis/examples" && cp -r "$ROOT/bench/tools/EPCIS/JSON" "$ROOT/corpus/epcis/examples"
fi

if [ -f "$ROOT/bench/tools/gs1-syntax-engine/src/c-lib/gs1-syntax-dictionary.txt" ]; then
  cp "$ROOT/bench/tools/gs1-syntax-engine/src/c-lib/gs1-syntax-dictionary.txt" "$ROOT/corpus/gs1/"
fi

python3 "$ROOT/corpus/fetch_labelary.py"
echo "corpus ready"
