"""Add the uncertain overload after the plain signature in python/pyrmathsky/__init__.pyi.

Run: python3 -I tools/gen_python_uncertain_stubs.py   (idempotent; the plain signature stays first)
A function gets an overload only when the optional C header declares its `_propagate` export.
"""

import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[1]
STUB = ROOT / "python/pyrmathsky/__init__.pyi"
HEADER = (ROOT / "capi/include/ricemath_sky_uncertain.h").read_text()
PROTOCOL = '''
class Measured(Protocol):
    nominal: float
    std_dev: float

class NearLimitWarning(UserWarning): ...
'''
LINE = re.compile(r"^def (\w+)\((.*)\) -> (\w+): \.\.\.$")


def main() -> None:
    """Rewrite the stub file."""
    text = STUB.read_text()
    if "class Measured(Protocol)" not in text:
        text = text.replace("\n__version__: str", PROTOCOL + "\n__version__: str", 1)
        text = text.replace("from typing import Any", "from typing import Any, Protocol, overload", 1)
    out, lines = [], text.split("\n")
    for index, line in enumerate(lines):
        match = LINE.match(line)
        previous = lines[index - 1] if index else ""
        if not match or "# pyright" in line or previous == "@overload" or f"rm_sky_{match[1]}_propagate(" not in HEADER:
            out.append(line)
            continue
        name, params, ret = match.groups()
        wide = ", ".join(
            re.sub(r": float$", ": float | Measured", p) for p in (x.strip() for x in params.split(","))
        )
        result = "Measured" if ret == "float" else ret
        out += ["@overload", line + "  # pyright: ignore[reportOverlappingOverload]", "@overload", f"def {name}({wide}) -> {result}: ...  # pyright: ignore[reportOverlappingOverload]"]
    STUB.write_text("\n".join(out))


main()
