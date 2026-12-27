#!/usr/bin/env python3
"""Write `apps/designer/web/licences.txt`: the licence of everything compiled into the designer.

Reads the two wasm crates with `cargo metadata`, keeps what is compiled in (build tools and macros
leave nothing behind) and copies each package's own licence files. Run it after a dependency changes.
"""

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "apps/designer/web/licences.txt"
FONT = ROOT / "crates/labeldoc/fonts/OFL.txt"


def compiled(manifest):
    """Packages reached from the crate through ordinary dependencies, without macros."""
    data = json.loads(
        subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--locked", "--manifest-path", str(manifest),
             "--filter-platform", "wasm32-unknown-unknown"],
            check=True, capture_output=True, text=True,
        ).stdout
    )
    packages = {package["id"]: package for package in data["packages"]}
    nodes = {node["id"]: node for node in data["resolve"]["nodes"]}
    seen, waiting = set(), [data["resolve"]["root"]]
    while waiting:
        current = waiting.pop()
        if current in seen:
            continue
        seen.add(current)
        for dependency in nodes[current]["deps"]:
            macro = any("proc-macro" in target["kind"] for target in packages[dependency["pkg"]]["targets"])
            if not macro and any(kind["kind"] is None for kind in dependency["dep_kinds"]):
                waiting.append(dependency["pkg"])
    return [packages[identity] for identity in seen if packages[identity]["source"]]


def main():
    found = {}
    for crate in ("wasm", "sheet"):
        for package in compiled(ROOT / "apps/designer" / crate / "Cargo.toml"):
            found[(package["name"], package["version"])] = package

    texts, missing = {}, []
    for (name, version), package in sorted(found.items()):
        folder = Path(package["manifest_path"]).parent
        files = sorted(
            path for path in folder.iterdir()
            if path.is_file() and path.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "UNLICENSE", "COPYRIGHT"))
        )
        if not files:
            missing.append(f"{name} {version}: {package['license']}, {package['repository']}")
        for path in files:
            texts.setdefault(path.read_text(errors="replace").strip(), []).append(f"{name} {version}")

    parts = [
        "Batchmark designer: licences of the software and font inside it",
        "",
        "The designer is made by ALGD LTD. It contains the packages below, each under its own licence.",
        "",
        *(f"  {name} {version}: {package['license']}" for (name, version), package in sorted(found.items())),
        "",
        "The label font is a renamed subset of IBM Plex Sans Condensed SemiBold.",
    ]
    if missing:
        parts += ["", "These packages name their licence but do not include its text:", "", *(f"  {line}" for line in missing)]
    for text, names in [(FONT.read_text().strip(), ["The label font"]), *texts.items()]:
        parts += ["", "=" * 80, ", ".join(dict.fromkeys(names)), "=" * 80, "", text]
    OUT.write_text("\n".join(parts) + "\n")
    print(f"{OUT.relative_to(ROOT)}: {len(found)} packages, {len(texts)} licence texts, {len(missing)} without a text")


if __name__ == "__main__":
    main()
