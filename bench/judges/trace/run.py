#!/usr/bin/env python3
"""J6 — traceability: EPCIS 2.0 JSON against the official GS1 schemas."""

import json
import sys
import tempfile
from pathlib import Path

from jsonschema import validators
from referencing import Registry, Resource

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import lib

SCHEMA_DIR = lib.ROOT / "corpus" / "epcis" / "JSON-Schema"
BATCH = lib.ROOT / "examples" / "demo-batch.json"


def build_validator():
    root_path = SCHEMA_DIR / "EPCIS-Document-JSON-Schema.json"
    root = json.loads(root_path.read_text())
    resources = []
    for path in SCHEMA_DIR.rglob("*.json"):
        document = json.loads(path.read_text())
        if isinstance(document, dict) and "$id" in document:
            resources.append((document["$id"], Resource.from_contents(document)))
    registry = Registry().with_resources(resources)
    validator_class = validators.validator_for(root)
    return validator_class(root, registry=registry)


def main():
    tmp = Path(tempfile.mkdtemp(prefix="j6-"))
    out = tmp / "epcis.json"
    lib.cli("trace", "--batch", BATCH, "--out", out, "--count", "5")
    document = json.loads(out.read_text())
    validator = build_validator()
    errors = sorted(validator.iter_errors(document), key=lambda error: list(error.path))
    events = document.get("epcisBody", {}).get("eventList", [])
    lib.emit(
        "J6",
        f"schema {'valid' if not errors else str(len(errors)) + ' errors'}; events {len(events)}",
        not errors and len(events) == 1,
        {
            "schema_errors": [error.message for error in errors[:10]],
            "events": len(events),
            "document_type": document.get("type"),
        },
    )


if __name__ == "__main__":
    main()
