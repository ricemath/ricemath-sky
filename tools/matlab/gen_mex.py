"""Generate MEX dispatch and namespace wrappers from the C header."""

import argparse
import difflib
import pathlib
import re
from dataclasses import dataclass
from itertools import starmap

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
    rows: bool = False


# C functions with no MATLAB surface (none today).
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


# sun_times: a record of several results; the single functions that it joins are in this language.
NOT_IN_MATLAB: frozenset[str] = frozenset({"sun_times"})
# A boundary row array (`const T *name, size_t count`) is one N x 4 matrix argument:
# ra_low, ra_high, dec_low and the label packed as 65536*a + 256*b + c (as in the wasm layer).
ROW_ARRAY = ("const rm_sky_constellation_boundary", "*boundaries")
PACKED = "abbreviation"


def bindings() -> tuple[list[Binding], list[str]]:
    """Parse declarations; list any form that has no binding (none today)."""
    header = (ROOT / "capi/include/ricemath_sky.h").read_text()
    structs = {name: re.findall(r"\w+ (\w+)(?:\[\d+\])?;", body)
               for name, body in re.findall(r"typedef struct (\w+) \{(.*?)\}", header)}
    bound, skipped = [], []
    for name, params in re.findall(r"int32_t rm_sky_(\w+)\(([^;]+)\);", header):
        # The forms of this language come with its own task.
        if name.endswith(("_f32", "_ratio", "_i64")):
            continue
        if name == "error_kind" or name in NOT_IN_MATLAB:
            continue
        args = [tuple(p.strip().rsplit(" ", 1)) for p in params.split(",")]
        if args.pop() != ("rm_sky_error_detail", "*detail"):
            message = f"unsupported output contract: {name}"
            raise ValueError(message)
        outs = []
        while args and args[-1][1].startswith("*") and args[-1][0] != "void":
            outs.insert(0, args.pop())
        rows = len(args) >= 2 and args[-2] == ROW_ARRAY and args[-1] == ("size_t", "count")
        if rows:
            del args[-2:]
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
        bound.append(Binding(name, args, outs[0][0] if single else "", fields, outs, handles, rows))
    return bound, skipped


def measured_bindings(bound: list[Binding]) -> list[tuple[Binding, list[str], int, list[str]]]:
    """Pair each plain binding with its `_propagate` form: inputs, output count, names."""
    header = (ROOT / "capi/include/ricemath_sky_uncertain.h").read_text()
    source = (ROOT / "capi/src/uncertain.rs").read_text()
    declared = set(re.findall(r"int32_t rm_sky_(\w+)_propagate\(", header))
    counts = {name: (int(n), int(m)) for name, n, m in re.findall(
        r"rm_sky_(\w+)_propagate,\s*rm_sky_\w+_f32,\s*\[[^\]]*\],\s*\[[^\]]*\],\s*(\d+),\s*(\d+),",
        source)}
    pairs = []
    for binding in bound:
        if binding.name not in declared:
            continue
        measured = [field for kind, field in binding.inputs if kind == "double"]
        n, m = counts[binding.name]
        if n != len(measured) or m > 8 or n > 8:
            message = f"measured shape differs from the plain call: {binding.name}"
            raise ValueError(message)
        if m == len(binding.fields):
            outs = binding.fields.copy()
        elif m == 1 and "jd_tt" in binding.fields:
            outs = ["jd_tt"]
        else:
            outs = ["value"]
        pairs.append((binding, measured, m, outs))
    return pairs


def measured_dispatch(binding: Binding) -> str:
    """Emit the adapter of the `_propagate` form; all plain inputs come in plain order."""
    lines = [f"static int32_t calls_{binding.name}(const double *a, const double *s, double *ov,",
             "                          double *os, int32_t *on, double *og,",
             "                          rm_sky_error_detail *d)", "{"]
    lead, args, xs, us = [], [], [], []
    for index, (kind, field) in enumerate(binding.inputs):
        if kind == "double":
            xs.append(f"a[{index}]")
            us.append(f"s[{index}]")
            continue
        low, high = ("INT32_MIN", "INT32_MAX") if kind == "int32_t" else ("0", "UINT32_MAX")
        lines += [f'    if (!integer_input(a[{index}], {low}, {high}, "{field}", {index}, d))',
                  "        return d->code;"]
        lead.append(f"({kind})a[{index}]")
    args = [*lead, "x", "u", "NULL", "ov", "os", "on", "og", "d"]
    lines += [f"    const double x[{len(xs)}] = {{{', '.join(xs)}}};",
              f"    const double u[{len(us)}] = {{{', '.join(us)}}};",
              f"    return rm_sky_{binding.name}_propagate({', '.join(args)});", "}\n"]
    return "\n".join(lines)


def store(index: int, field: str) -> str:
    """Emit the assignment of one result field; a label is packed into one double."""
    if field == PACKED:
        parts = " | ".join(f"((uint32_t)out.{field}[{i}] << {16 - 8 * i})" for i in range(3))
        return f"        v[{index}] = out.has_match != 0 ? (double)({parts}) : 0.0;"
    return f"        v[{index}] = out{'.' + field if field else ''};"


def preamble(binding: Binding) -> list[str]:
    """Emit the declarations that open an adapter."""
    if binding.rows:
        lines = ["    struct guard *table = ctx;",
                 "    table->status = 0; /* no handle runs here */"]
    else:
        lines = [] if binding.handles else ["    (void)ctx;"]
    if binding.result:
        return [*lines, f"    {binding.result} out = {{0}};"]
    return lines + [f"    {kind} {field[1:]} = 0;" for kind, field in binding.outs]


def dispatch(binding: Binding) -> str:
    """Emit a typed adapter, validating integer conversion before casting."""
    name, inputs, result, fields = (binding.name, binding.inputs, binding.result, binding.fields)
    lines = [f"static int32_t call_{name}(const double *a, double *v, rm_sky_error_detail *d,"]
    lines += ["                         void *ctx)", "{"]
    lines += preamble(binding)
    for index, (kind, field) in enumerate(inputs):
        if kind != "double":
            low, high = ("INT32_MIN", "INT32_MAX") if kind == "int32_t" else ("0", "UINT32_MAX")
            lines += [f'    if (!integer_input(a[{index}], {low}, {high}, "{field}", {index}, d))',
                      "        return d->code;"]
    args = [(f"a[{i}]" if kind == "double" else f"({kind})a[{i}]")
            for i, (kind, _) in enumerate(inputs)]
    if binding.rows:
        args += ["table->rows", "table->count"]
    if binding.handles:
        args += [f"{handle}_adapter" for handle in binding.handles] + ["ctx"]
    args += ["&out"] if result else [f"&{field[1:]}" for _, field in binding.outs]
    call = f"rm_sky_{name}({', '.join(args)}, d)"
    lines += [f"    const int32_t code = {call};", "    if (code == 0) {"]
    if result:
        lines += list(starmap(store, enumerate(fields or [""])))
    else:
        lines += [f"        v[{i}] = {f};" for i, f in enumerate(fields)]
    return "\n".join([*lines, "    }", "    return code;", "}\n"])


def wrapper(binding: Binding) -> str:
    """Emit help and a namespace function forwarding to the shared broadcaster."""
    args = ", ".join(field for _, field in binding.inputs)
    shown = ", ".join([args, *binding.handles])
    if binding.rows:
        shown = f"{args}, boundaries"
        args = f"{args}, {{boundaries}}"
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
    if binding.rows:
        head += ("% boundaries: N x 4 matrix, one row per boundary: ra_low, ra_high, dec_low\n"
                 "% (radians) and the label packed as 65536*a + 256*b + c; [] is an empty table.\n"
                 "% abbreviation: the packed label of the match, 0 when has_match is 0.\n"
                 f"% Example: r = ricemath.sky.{binding.name}"
                 f"({shown.replace('boundaries', '[]')});\n")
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
                  f"{{{fields}}}, call_{b.name}, {len(b.handles)}, {int(b.rows)}}},\n")
    table += "};\n"
    pairs = measured_bindings(bound)
    table += "".join(measured_dispatch(b) for b, _, _, _ in pairs)
    table += "static const struct measured_binding measured_bindings[] = {\n"
    for b, x, m, outs in pairs:
        table += (f'    {{"{b.name}", {len(b.inputs)}, {len(x)}, {m}, '
                  f'{{{", ".join(f"{34:c}{o}{34:c}" for o in outs)}}}, '
                  f'{{{", ".join(f"{34:c}{field}{34:c}" for field in x)}}}, '
                  f"calls_{b.name}}},\n")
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
