"""Generate MEX dispatch and namespace wrappers from the C header."""

import argparse
import difflib
import pathlib
import re
from dataclasses import dataclass

ROOT = pathlib.Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


@dataclass
class Binding:
    """Describe one supported header declaration."""

    name: str
    inputs: list[tuple[str, str]]
    result: str
    fields: list[str]
    outs: list[tuple[str, str]]
    handles: list[str]


# C functions with no MATLAB surface (x04: no replay fixture rows).
# C callback parameters (type, name) that end a declaration, before `void *ctx`.
CALLBACKS = {("rm_sky_body_fn", "body"), ("rm_sky_distance_fn", "distance"),
             ("rm_sky_position_fn", "sun"), ("rm_sky_position_fn", "planet")}
# What each function handle returns, for the help text.
HANDLE_HELP = {
    "body": "[right_ascension, declination, standard_altitude] = body(jd_tt)",
    "distance": "distance_au = distance(jd_tt)",
    "sun": "[right_ascension, declination, distance_au] = sun(jd_tt)",
    "planet": "[right_ascension, declination, distance_au] = planet(jd_tt)",
}


NOT_IN_MATLAB = frozenset({
    "next_apsis_kepler", "next_apsis_search", "planet_transit_search",
    "constellation_at", "constellation_at_b1875", "local_solar_eclipse",
})


def bindings() -> tuple[list[Binding], list[str]]:
    """Parse declarations; list any form that has no binding (none today)."""
    header = (ROOT / "capi/include/ricemath_sky.h").read_text()
    structs = {name: re.findall(r"\w+ (\w+);", body)
               for name, body in re.findall(r"typedef struct (\w+) \{(.*?)\}", header)}
    bound, skipped = [], []
    for name, params in re.findall(r"int32_t rm_sky_(\w+)\(([^;]+)\);", header):
        if name == "error_kind" or name in NOT_IN_MATLAB:
            continue
        args = [tuple(p.strip().rsplit(" ", 1)) for p in params.split(",")]
        if args.pop() != ("rm_sky_error_detail", "*detail"):
            message = f"unsupported output contract: {name}"
            raise ValueError(message)
        outs = []
        while args and args[-1][1].startswith("*") and args[-1][0] != "void":
            outs.insert(0, args.pop())
        handles = []
        if args and args[-1] == ("void", "*ctx"):
            args.pop()
            while args and args[-1] in CALLBACKS:
                handles.insert(0, args.pop()[1])
        if not outs or any(t not in {"double", "int32_t", "uint32_t"} for t, _ in args):
            skipped.append(name)
            continue
        single = len(outs) == 1 and outs[0][1] == "*out"
        fields = structs.get(outs[0][0], []) if single else [f[1:] for _, f in outs]
        bound.append(Binding(name, args, outs[0][0] if single else "", fields, outs, handles))
    return bound, skipped


def dispatch(binding: Binding) -> str:
    """Emit a typed adapter, validating integer conversion before casting."""
    name, inputs, result, fields = (binding.name, binding.inputs, binding.result, binding.fields)
    lines = [f"static int32_t call_{name}(const double *a, double *v, rm_sky_error_detail *d,",
             "                         void *ctx)", "{"]
    if not binding.handles:
        lines.append("    (void)ctx;")
    if result:
        lines.append(f"    {result} out = {{0}};")
    else:
        lines += [f"    {kind} {field[1:]} = 0;" for kind, field in binding.outs]
    for index, (kind, field) in enumerate(inputs):
        if kind != "double":
            low, high = ("INT32_MIN", "INT32_MAX") if kind == "int32_t" else ("0", "UINT32_MAX")
            lines += [f'    if (!integer_input(a[{index}], {low}, {high}, "{field}", {index}, d))',
                      "        return d->code;"]
    args = [(f"a[{i}]" if kind == "double" else f"({kind})a[{i}]")
            for i, (kind, _) in enumerate(inputs)]
    if binding.handles:
        args += [f"{handle}_adapter" for handle in binding.handles] + ["ctx"]
    args += ["&out"] if result else [f"&{field[1:]}" for _, field in binding.outs]
    call = f"rm_sky_{name}({', '.join(args)}, d)"
    lines += [f"    const int32_t code = {call};", "    if (code == 0) {"]
    if result:
        lines += [f"        v[{i}] = out{'.' + f if f else ''};"
                  for i, f in enumerate(fields or [""])]
    else:
        lines += [f"        v[{i}] = {f};" for i, f in enumerate(fields)]
    return "\n".join([*lines, "    }", "    return code;", "}\n"])


def wrapper(binding: Binding) -> str:
    """Emit help and a namespace function forwarding to the shared broadcaster."""
    args = ", ".join(field for _, field in binding.inputs)
    shown = ", ".join([args, *binding.handles])
    units = "angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres"
    output = {"delta_t": "seconds", "illuminated_fraction": "fraction",
              "julian_day": "Julian days", "tt_from_ut1": "TT Julian days",
              "ut1_from_tt": "UT1 Julian days"}.get(binding.name, "radians")
    head = (f"function varargout = {binding.name}({shown})\n"
            f"% {binding.name.upper()} Call the C library's {binding.name} function.\n"
            f"% Usage: out = ricemath.sky.{binding.name}({shown})\n"
            f"% Inputs: {shown}.\n% Units: {units}.\n"
            "% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.\n"
            "% year: decimal years (julian_day: integer); month integer; day fractional days.\n"
            "% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.\n"
            "% kind: twilight code 0..2; real arrays broadcast; results keep input shape.\n")
    for handle in binding.handles:
        head += (f"% {handle}: function handle; {HANDLE_HELP[handle]},\n"
                 "% real scalars; an error in it reaches the caller.\n")
    head += (f"% Output: {', '.join(binding.fields) or 'double in ' + output}.\n"
             "% [out, err]: C errors return [] and detail; err is [] on success.\n"
             "% Errors: ricemath:sky:<C kind name>, with Rust Display text.\n" + COPYRIGHT)
    if not binding.handles:
        return (head + f"[varargout{{1:nargout}}] = "
                f"ricemath_sky_call('{binding.name}', {args});\nend\n")
    for handle in binding.handles:
        head += (f"if ~isa({handle}, 'function_handle')\n"
                 f"    error('ricemath:sky:invalid_input', "
                 f"'{handle}: expected a function handle');\nend\n")
    head += "state = containers.Map();\n"
    for handle in binding.handles:
        head += f"{handle}_guarded = ricemath_sky_guard({handle}, state);\n"
    guarded = ", ".join(f"{handle}_guarded" for handle in binding.handles)
    return (head + "try\n"
            f"    [varargout{{1:nargout}}] = "
            f"ricemath_sky_call('{binding.name}', {args}, {guarded});\n"
            "catch caught\n    if isKey(state, 'error')\n        rethrow(state('error'));\n"
            "    end\n    rethrow(caught);\nend\nend\n")


def generated(bound: list[Binding]) -> dict[pathlib.Path, str]:
    """Build the complete generated tree in memory."""
    table = "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
    table += "\n".join(dispatch(b) for b in bound)
    table += "static const struct binding bindings[] = {\n"
    for b in bound:
        fields = ", ".join(f'"{f}"' for f in b.fields) or "NULL"
        table += (f'    {{"{b.name}", {len(b.inputs)}, {len(b.fields)}, '
                  f"{{{fields}}}, call_{b.name}, {len(b.handles)}}},\n")
    table += "};\n"
    files = {pathlib.Path("ricemath_sky_mex_table.h"): table,
             pathlib.Path("miss_hit.cfg"): "enable: false\n"}
    files.update({pathlib.Path(f"+ricemath/+sky/{b.name}.m"): wrapper(b) for b in bound})
    files[pathlib.Path("+ricemath/+sky/version.m")] = (
        "function [out, err] = version()\n% VERSION Return the C library version string.\n"
        "% Usage: out = ricemath.sky.version(); no inputs, string output, no C errors.\n"
        + COPYRIGHT + "out = ricemath_sky_mex('version');\nerr = [];\nend\n")
    return files


def main() -> int:
    """Write outputs or report diffs, including stale files, without modifying them."""
    parser = argparse.ArgumentParser(description=__doc__)
    for option in ("check", "list", "list-skipped"):
        parser.add_argument(f"--{option}", action="store_true")
    args = parser.parse_args()
    bound, skipped = bindings()
    if args.list or args.list_skipped:
        names = skipped if args.list_skipped else [b.name for b in bound] + ["version"]
        if names:
            print("\n".join(names))
        return 0
    files = generated(bound)
    existing = {p.relative_to(DEST) for p in DEST.rglob("*") if p.is_file()}
    changed = False
    for path in sorted(files.keys() | existing):
        actual = (DEST / path).read_text() if path in existing else ""
        expected = files.get(path, "")
        if actual == expected and path in files:
            continue
        changed = True
        if args.check:
            diff = difflib.unified_diff(actual.splitlines(keepends=True),
                                        expected.splitlines(keepends=True),
                                        fromfile=str(path), tofile=f"generated/{path}")
            print("".join(diff) or f"--- {path}\n+++ generated/{path} (absent)\n", end="")
        elif path in files:
            (DEST / path).parent.mkdir(parents=True, exist_ok=True)
            (DEST / path).write_text(expected)
        else:
            (DEST / path).unlink()
    return int(changed and args.check)


if __name__ == "__main__":
    raise SystemExit(main())
