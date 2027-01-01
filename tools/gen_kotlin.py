"""Generate the Kotlin layer over the Java classes, its list of gaps and the function table.

The script reads the Java sources and the two C headers. It writes the wrapper file, the file
kotlin/not-in-this-package.tsv and the region between the two marker comments of kotlin/README.md.
With --check it writes nothing and fails when a file differs.
"""

import re
import sys
from pathlib import Path
from typing import Any, NamedTuple

ROOT = Path(__file__).resolve().parent.parent
JAVA_DIR = ROOT / "java/src/main/java/com/ricemath/sky"
HEADERS = ("capi/include/ricemath_sky.h", "capi/include/ricemath_sky_uncertain.h")
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/sky/kotlin/Sky.kt"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
JAVA_PAGE = ROOT / "java/README.md"
BEGIN = "<!-- kotlin-functions:begin -->"
END = "<!-- kotlin-functions:end -->"

METHOD = re.compile(
    r"/\*\*((?:(?!\*/).)*?)\*/\s*(?:@[^\n]*\n\s*)*public static (\S+) (\w+)\(([^)]*)\) \{",
    re.DOTALL,
)
TYPE_NAME = re.compile(r"public (?:record|interface) (\w+)")
SUFFIXES = ("_propagate_f32", "_propagate", "_f32_u", "_u")
KEYWORDS = {"in", "is", "as", "fun", "val", "var", "when", "object", "typeof", "class"}
DEFAULTS = {
    ("twilight", "kind"): "0",
    ("refractionFromApparent", "pressureHpa"): "1010.0",
    ("refractionFromApparent", "temperatureC"): "10.0",
    ("refractionFromTrue", "pressureHpa"): "1010.0",
    ("refractionFromTrue", "temperatureC"): "10.0",
}
KT_TYPES = {
    "double": "Double",
    "int": "Int",
    "long": "Long",
    "String": "String",
    "double[]": "DoubleArray",
    "ConstellationBoundary[]": "Array<ConstellationBoundary>",
    "SkyException.Kind": "JSkyException.Kind",
}
UNITS = {
    "year": "year",
    "latitude": "rad",
    "longitude": "rad",
    "obliquity": "rad",
    "azimuth": "rad",
    "altitude": "rad",
    "hourAngle": "rad",
    "declination": "rad",
    "rightAscension": "rad",
    "elongation": "rad",
    "phaseAngle": "rad",
    "ra1": "rad",
    "dec1": "rad",
    "ra2": "rad",
    "dec2": "rad",
    "heightM": "m",
    "pressureHpa": "hPa",
    "temperatureC": "deg C",
    "deltaT": "s",
    "distanceKm": "km",
    "sunDistanceKm": "km",
    "moonDistanceKm": "km",
    "utcOffsetHours": "h",
    "latitudeDeg": "deg",
    "longitudeDeg": "deg",
    "localSiderealTime": "rad",
    "stepDays": "days",
    "seconds": "s",
    "sunRadiusKm": "km",
    "planetRadiusKm": "km",
    "day": "days",
    "sunRightAscension": "rad",
    "sunDeclination": "rad",
    "moonRightAscension": "rad",
    "moonDeclination": "rad",
    "meanAnomaly": "rad",
}


class Param(NamedTuple):
    """One parameter of a Java method."""

    type: str
    name: str


class Method(NamedTuple):
    """One public static method of the Java class Sky."""

    doc: str
    ret: str
    name: str
    params: tuple[Param, ...]


def camel(name: str) -> str:
    """Map a C name to lower camel case."""
    parts = name.split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def norm(name: str) -> str:
    """Return a name without case and without underscores."""
    return name.replace("_", "").lower()


def parse_java(text: str) -> list[Method]:
    """Return the public static methods of Sky.java in file order."""
    found = []
    for doc, ret, name, args in METHOD.findall(text):
        params = []
        for arg in filter(None, (a.strip() for a in args.split(","))):
            ptype, pname = arg.rsplit(" ", 1)
            params.append(Param(ptype.strip(), pname))
        found.append(Method(doc, ret, name, tuple(params)))
    return found


def header_names() -> list[str]:
    """Return the sorted C function names without the rm_sky_ prefix."""
    names: set[str] = set()
    for header in HEADERS:
        names.update(re.findall(r"\brm_sky_(\w+)\(", (ROOT / header).read_text("utf-8")))
    return sorted(names)


def family(name: str) -> tuple[str, str]:
    """Split a C name into its base name and its form suffix ('' for the plain form)."""
    for suffix in SUFFIXES:
        if name.endswith(suffix) and len(name) > len(suffix):
            return name[: -len(suffix)], suffix
    return name, ""


def is_measured(method: Method) -> bool:
    """Tell whether a method is an overload with Measured arguments."""
    return any(p.type == "Measured" for p in method.params)


def gap_reason(name: str, methods: list[Method]) -> str | None:
    """Return the reason that a C function has no Kotlin call, or None when it has one."""
    if name.endswith(("_f32", "_ratio", "_i64")) and "propagate" not in name:
        return "the forms of this language come with its own task"
    base, suffix = family(name)
    java = camel(base)
    plain = any(m.name == java and not is_measured(m) for m in methods)
    measured = any(m.name == java and is_measured(m) for m in methods)
    reason = None
    if "bulk" in name or "batch" in name:
        reason = "The Java package has no whole-column call."
    elif suffix == "_propagate" and not measured:
        reason = "The Java package has no overload with Measured arguments for this function."
    elif suffix in ("_f32_u", "_propagate_f32"):
        reason = "The Java package has no float form; Kotlin has no call for it."
    elif suffix == "_u":
        reason = "The Java package has no call with measured structs; use the Measured overload."
    elif suffix == "" and not plain:
        reason = "The Java package has no method for this function."
    return reason


def kt_type(java_type: str) -> str:
    """Map a Java type to a Kotlin type."""
    return KT_TYPES.get(java_type, java_type)


def kt_name(name: str) -> str:
    """Quote a parameter name that is a Kotlin keyword."""
    return f"`{name}`" if name in KEYWORDS else name


def kt_signature(method: Method) -> str:
    """Return the Kotlin declaration of a wrapper, without the body."""
    args = []
    for p in method.params:
        default = DEFAULTS.get((method.name, p.name))
        text = f"{kt_name(p.name)}: {kt_type(p.type)}"
        if default is not None and not is_measured(method):
            text += f" = {default}"
        args.append(text)
    return f"fun {method.name}({', '.join(args)}): {kt_type(method.ret)}"


def kdoc(method: Method) -> list[str]:
    """Return the KDoc lines of a wrapper from the Javadoc of the Java method."""
    lines = []
    for raw in method.doc.splitlines():
        text = raw.strip().lstrip("*").strip()
        text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
        if text:
            lines.append(text)
    out = ["    /**"] + [f"     * {line}" for line in lines]
    default_notes = [
        f"     * @param {p.name} default {DEFAULTS[(method.name, p.name)]}"
        for p in method.params
        if (method.name, p.name) in DEFAULTS and not is_measured(method)
    ]
    return [*out, *default_notes, "     */"]


def render_source(methods: list[Method], types: list[str]) -> str:
    """Return the text of the generated Kotlin file."""
    out = [
        "// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources.",
        "// Run: python3 -I tools/gen_kotlin.py",
        "",
        "package com.ricemath.sky.kotlin",
        "",
        "import com.ricemath.sky.Sky as JSky",
        "import com.ricemath.sky.SkyException as JSkyException",
        "",
        "/** The Java class of a measured value: a value with a standard deviation. */",
        "typealias Measured = com.ricemath.sky.Measured",
        "",
        "/** The result of a call with measured inputs. */",
        "typealias MeasuredResult = com.ricemath.sky.MeasuredResult",
        "",
        "/** The exception of a failed call. */",
        "typealias SkyException = JSkyException",
        "",
    ]
    out += [f"/** The Java type {t}. */\ntypealias {t} = JSky.{t}\n" for t in types]
    out += [
        "/** A measured value. A call with no standard deviation gives an exact value. */",
        "fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)",
        "",
        "/** The astronomy functions. Each call goes to the Java class of the same name. */",
        "object Sky {",
    ]
    for m in methods:
        args = ", ".join(kt_name(p.name) for p in m.params)
        out += kdoc(m)
        out.extend((f"    @JvmStatic {kt_signature(m)} = JSky.{m.name}({args})", ""))
    out.append("}")
    return "\n".join(out) + "\n"


def render_tsv(names: list[str], methods: list[Method]) -> str:
    """Return the text of not-in-this-package.tsv."""
    rows = []
    for name in names:
        reason = gap_reason(name, methods)
        if reason is not None:
            rows.append(f"rm_sky_{name}\t{reason}")
    return "\n".join(rows) + "\n"


def sections(text: str, level: str = "#{2,4}") -> dict[str, str]:
    """Map the normalized name of each header to the text below it."""
    out: dict[str, str] = {}
    parts = re.split(rf"^({level}) +(.*)$", text, flags=re.MULTILINE)
    for i in range(1, len(parts) - 2, 3):
        found = re.match(r"`?([A-Za-z_][A-Za-z_0-9]*)", parts[i + 1].strip())
        if found:
            out.setdefault(norm(found.group(1)), parts[i + 2])
    return out


def plain_words(section: str) -> str | None:
    """Return the In plain words paragraph of a section on one line, or None."""
    found = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", section, re.DOTALL)
    return " ".join(found.group(1).split()) if found else None


def first_sentence(text: str) -> str:
    """Return the first sentence of a paragraph, without table-breaking characters."""
    one = " ".join(text.split())
    return re.split(r"(?<=[a-z0-9`)])\. ", one, maxsplit=1)[0].rstrip(".").replace("|", "/")


def input_text(method: Method, page_section: str) -> str:
    """Return the inputs of a method with their units."""
    if not method.params:
        return "none"
    bullets = dict(re.findall(r"^- `(\w+)`: (.*)$", page_section, re.MULTILINE))
    cells = []
    for p in method.params:
        unit = UNITS.get(p.name) or ("days" if p.name.startswith("jd") else None)
        if unit is None and p.name in bullets:
            unit = first_sentence(bullets[p.name]).split(",")[0][:50]
        cells.append(f"`{p.name}` ({unit or kt_type(p.type)})")
    return ", ".join(cells)


def result_text(method: Method, page_section: str, fields: dict[str, list[str]]) -> str:
    """Return the result of a method with its unit."""
    found = re.search(r"\*\*Result:\*\*(.*?)(?:\n\s*\n|\Z)", page_section, re.DOTALL)
    if found:
        return first_sentence(found.group(1))
    names = fields.get(method.ret)
    if names:
        return f"`{method.ret}` with " + ", ".join(f"`{n}`" for n in names)
    return f"`{kt_type(method.ret)}`"


def record_fields(java_text: str) -> dict[str, list[str]]:
    """Map each result record of Sky.java to the names of its fields."""
    out = {}
    for name, body in re.findall(r"public record (\w+)\(([^)]*)\)", java_text):
        out[name] = [f.strip().split(" ")[-1] for f in body.split(",") if f.strip()]
    return out


def table_row(base: str, methods: list[Method], context: dict[str, Any]) -> str:
    """Return the table line of one C function family."""
    java = camel(base)
    plain = [m for m in methods if m.name == java and not is_measured(m)]
    names = context["names"]
    measured = any(m.name == java and is_measured(m) for m in methods)
    has_prop = f"{base}_propagate" in names
    has_f32 = any(n.startswith(base) and "_f32" in n for n in names if family(n)[0] == base)
    section = context["java_sections"].get(norm(base), "")
    if plain:
        inputs = input_text(plain[0], section)
        result = result_text(plain[0], section, context["fields"])
        function = f"`{java}`"
    else:
        inputs, result, function = "-", "-", f"`{java}` (not in this package)"
    if measured:
        uncertain = "`Measured` arguments give a `MeasuredResult` (value, standard deviation)"
    else:
        uncertain = "Not in this package" if has_prop else "No uncertain form in the C library"
    floating = "Not in this package" if has_f32 else "No float form in the C library"
    return f"| {function} | {inputs} | {result} | {uncertain} | {floating} |"


def render_region(methods: list[Method], names: list[str], java_text: str) -> str:
    """Return the text between the two markers of the page."""
    context: dict[str, Any] = {
        "names": names,
        "java_sections": sections(JAVA_PAGE.read_text("utf-8"), "###"),
        "fields": record_fields(java_text),
    }
    bases = list(dict.fromkeys(family(n)[0] for n in names))
    titles = ("Function", "Inputs, with units", "Result, with unit", "Standard deviation form")
    head = [f"| {' | '.join(titles)} | `float` form |", "|---|---|---|---|---|"]
    rows = [table_row(b, methods, context) for b in bases]
    plains = sections(FUNCTIONS_MD.read_text("utf-8"))
    out = [*head, *rows, ""]
    for m in methods:
        text = plains.get(norm(m.name))
        words = plain_words(text) if text else None
        if words and not is_measured(m):
            out += [f"### `{m.name}`", "", f"`{kt_signature(m)}`", ""]
            out += [f"**In plain words:** {words}", ""]
    return "\n".join(out)


def splice(page: str, region: str) -> str:
    """Put the region between the two markers of the page."""
    start = page.index(BEGIN) + len(BEGIN)
    stop = page.index(END)
    return page[:start] + "\n\n" + region.rstrip("\n") + "\n\n" + page[stop:]


def expected_files() -> dict[Path, str]:
    """Return the text of each generated file."""
    java_text = (JAVA_DIR / "Sky.java").read_text("utf-8")
    methods = parse_java(java_text)
    types = sorted(dict.fromkeys(TYPE_NAME.findall(java_text)))
    names = header_names()
    region = render_region(methods, names, java_text)
    return {
        OUT: render_source(methods, types),
        TSV: render_tsv(names, methods),
        PAGE: splice(PAGE.read_text("utf-8"), region),
    }


def main(argv: list[str]) -> int:
    """Write the generated files, or with --check compare them."""
    files = expected_files()
    check = "--check" in argv
    bad = 0
    for path, text in files.items():
        current = path.read_text("utf-8") if path.exists() else None
        if current == text:
            continue
        if check:
            name = path.relative_to(ROOT)
            sys.stderr.write(f"gen_kotlin: {name} differs; run tools/gen_kotlin.py\n")
            bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
