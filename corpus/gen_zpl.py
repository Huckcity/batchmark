#!/usr/bin/env python3
"""Generate a deterministic ZPL corpus. No network, no third-party deps."""

import pathlib
import random

ROOT = pathlib.Path(__file__).resolve().parents[1]
OUT = ROOT / "corpus" / "zpl"


def template(index: int, width_in: int, height_in: int, data: str, unsupported: bool) -> str:
    pw = width_in * 203
    ll = height_in * 203
    bar_height = 60 + (index % 5) * 15
    module = 1 + (index % 3)
    y_text = 20 + bar_height + 15
    lines = [
        "^XA",
        f"^PW{pw}",
        f"^LL{ll}",
        f"^FO20,20^BY{module},2,{bar_height}^BCN,{bar_height},Y,N,N^FD{data}^FS",
        f"^FO20,{y_text}^A0N,{20 + index % 8},{20 + index % 8}^FDITEM {index:03d}^FS",
        f"^FO20,{y_text + 30}^GB{pw - 40},3,1^FS",
    ]
    if unsupported:
        lines.append(f"^FO20,{y_text + 45}^BQN,2,8^FDQR {index:03d}^FS")
    lines.append("^XZ")
    return "\n".join(lines) + "\n"


def main() -> None:
    random.seed(1202)
    OUT.mkdir(parents=True, exist_ok=True)
    for index in range(40):
        width_in = 4
        height_in = 2 if index % 2 == 0 else 3
        data = f"LOT{1000 + index:04d}"
        unsupported = index % 8 == 7
        path = OUT / f"label-{index:02d}.zpl"
        path.write_text(template(index, width_in, height_in, data, unsupported))
    print(f"wrote {len(list(OUT.glob('*.zpl')))} templates to {OUT}")


if __name__ == "__main__":
    main()
