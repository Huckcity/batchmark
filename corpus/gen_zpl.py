#!/usr/bin/env python3
"""Generate a deterministic ZPL corpus (500 templates). No network, no third-party deps."""

import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[1]
OUT = ROOT / "corpus" / "zpl"


def template(index: int, width_in: int, height_in: int, data: str, unsupported: bool) -> str:
    pw = width_in * 203
    ll = height_in * 203
    bar_height = 40 + (index % 9) * 12
    module = 1 + (index % 3)
    origin_x = 10 + (index % 5) * 8
    origin_y = 10 + (index % 7) * 5
    y_text = origin_y + bar_height + 12 + (index % 4) * 3
    font = 16 + (index % 12)
    lines = [
        "^XA",
        f"^PW{pw}",
        f"^LL{ll}",
        f"^FX generated template {index:03d}^FS",
        f"^FO{origin_x},{origin_y}^BY{module},2,{bar_height}"
        f"^BCN,{bar_height},Y,N,N^FD{data}^FS",
        f"^FO{origin_x},{y_text}^A0N,{font},{font}^FDITEM {index:03d}^FS",
        f"^FO{origin_x},{y_text + 28}^GB{pw - 2 * origin_x},3,1^FS",
    ]
    if index % 5 == 0:
        lines.append(f"^FO{origin_x},{y_text + 40}^A0N,14,14^FDBATCH {index % 97:02d}^FS")
    if unsupported:
        lines.append(f"^FO{origin_x},{y_text + 62}^BQN,2,8^FDQR {index:03d}^FS")
    lines.append("^XZ")
    return "\n".join(lines) + "\n"


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for index in range(500):
        width_in = 4
        height_in = 2 if index % 2 == 0 else 3
        data = f"LOT{1000 + index:05d}"
        unsupported = index % 10 == 9
        path = OUT / f"label-{index:03d}.zpl"
        path.write_text(template(index, width_in, height_in, data, unsupported))
    print(f"wrote {len(list(OUT.glob('*.zpl')))} templates to {OUT}")


if __name__ == "__main__":
    main()
