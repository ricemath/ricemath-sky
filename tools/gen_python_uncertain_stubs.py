"""Add the uncertain overload after the plain signature in python/pyrmathsky/__init__.pyi.

Run: python3 -I tools/gen_python_uncertain_stubs.py (idempotent; the plain signature stays first)
A function gets an overload only when the optional C header declares its `_propagate` export.
"""

import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[1]
STUB = ROOT / "python/pyrmathsky/__init__.pyi"
HEADER = (ROOT / "capi/include/ricemath_sky_uncertain.h").read_text()
PROTOCOL = """
class Measured(Protocol):
    nominal: float
    std_dev: float

class NearLimitWarning(UserWarning): ...
"""
LINE = re.compile(r"^def (\w+)\((.*)\) -> (\w+): \.\.\.$")


def main() -> None:
    """Rewrite the stub file."""
    text = STUB.read_text()
    if "class Measured(Protocol)" not in text:
        text = text.replace("\n__version__: str", PROTOCOL + "\n__version__: str", 1)
        old, new = "from typing import Any", "from typing import Any, Protocol, overload"
        text = text.replace(old, new, 1)
    out, lines = [], text.split("\n")
    for index, line in enumerate(lines):
        match = LINE.match(line)
        previous = lines[index - 1] if index else ""
        if match is None or "# pyright" in line or previous == "@overload":
            out.append(line)
            continue
        if f"rm_sky_{match[1]}_propagate(" not in HEADER:
            out.append(line)
            continue
        name, params, ret = match.groups()
        wide = ", ".join(
            re.sub(r": float$", ": float | Measured", p.strip()) for p in params.split(",")
        )
        result = "Measured" if ret == "float" else ret
        ignore = "  # pyright: ignore[reportOverlappingOverload]"
        wide_line = f"def {name}({wide}) -> {result}: ...{ignore}"
        out += ["@overload", line + ignore, "@overload", wide_line]
    STUB.write_text("\n".join(out))


main()
