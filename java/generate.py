"""Generate the typed Java surface from the repository C header and user descriptions."""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = (ROOT / "capi/include/ricemath_sky.h").read_text()
# The forms of this language come with its own task. Their generated block
# contains only number-form declarations and types; keep the plain header strict.
HEADER = HEADER.split("/* @generated number forms:", 1)[0]


def camel(name: str) -> str:
    """Map a C name to lower camel case."""
    parts = name.split("_")
    return parts[0] + "".join(p.title() for p in parts[1:])


def title(name: str) -> str:
    """Map a C type to a nested Java record name."""
    return "".join(
        p.title() for p in name.removeprefix("rm_sky_").removesuffix("_values").split("_")
    )


def arguments(params: str) -> list[tuple[str, str]]:
    """Parse named C parameters, rejecting an unsupported declaration."""
    args = []
    for param in params.split(","):
        match = re.fullmatch(r"(.+?)\s+(\*?\w+)", param.strip())
        if match is None:
            message = f"Unsupported C parameter: {param}"
            raise ValueError(message)
        args.append(match.groups())
    return args


TYPES = {
    "double": ("double", "D", 8),
    "int32_t": ("int", "I", 4),
    "uint32_t": ("int", "I", 4),
    "uint64_t": ("long", "L", 8),
}
STRUCTS = {}
for cname, body in re.findall(r"typedef struct (\w+) \{(.*?)\}", HEADER):
    if cname == "rm_sky_error_detail":
        continue
    fields, offset, alignment = [], 0, 1
    for ctype, name, length in re.findall(r"(\w+) (\w+)(?:\[(\d+)\])?;", body):
        if length:
            jtype, layout, size, align = (
                "String",
                f"MemoryLayout.sequenceLayout({length}, Native.B)",
                int(length),
                1,
            )
        else:
            jtype, kind, size = TYPES[ctype]
            layout, align = "Native." + kind, size
        offset += (-offset) % align
        fields.append((ctype, name, length, jtype, layout, offset))
        offset += size
        alignment = max(alignment, align)
    size = offset + (-offset) % alignment
    STRUCTS[cname] = (title(cname), fields, size)


lines = [
    "package com.ricemath.sky;",
    "",
    "import java.lang.foreign.Arena;",
    "import java.lang.foreign.MemoryLayout;",
    "import java.lang.foreign.MemorySegment;",
    "import java.lang.foreign.ValueLayout;",
    "",
    (
        "/** Astronomy functions over the stateless C library. "
        "Angles are radians; times are Julian days."
    ),
    " * TT and UT1 are identified in argument names; delta T is seconds.",
    " * Moon and observer distances are km, Sun distances au, heights metres.",
    " * Each method owns a confined arena and releases it before returning.",
    " */",
    "public final class Sky {",
    "    private Sky() {}",
    "",
]
for cname, (jname, fields, _size) in STRUCTS.items():
    lines += [
        f"    /** C type {{@code {cname}}}; units follow the enclosing class.",
        *[f"     * @param {camel(n)} the C {n} field" for _, n, _, _, _, _ in fields],
        "     */",
    ]
    params = ", ".join(f"{jt} {camel(n)}" for _, n, _, jt, _, _ in fields)
    lines += [
        f"    public record {jname}({params}) {{",
        (
            "        static final MemoryLayout LAYOUT = "
            f"Native.struct({', '.join(f[4] for f in fields)});"
        ),
    ]
    reads = [
        f"new String(p.asSlice({offset}, {length}).toArray(Native.B), "
        "java.nio.charset.StandardCharsets.ISO_8859_1)"
        if length
        else f"p.get({layout}, {offset})"
        for ct, n, length, jt, layout, offset in fields
    ]
    lines += [
        f"        static {jname} read(MemorySegment p) {{",
        f"            return new {jname}({', '.join(reads)});",
        "        }",
    ]
    if cname not in {"rm_sky_body_state", "rm_sky_sky_position", "rm_sky_constellation_boundary"}:
        lines += ["    }", ""]
        continue
    lines += ["        void write(MemorySegment p) {"]
    for _ct, n, length, _jt, layout, offset in fields:
        v = camel(n)
        if length:
            lines += [
                f"            if ({v}.length() != {length} || {v}.chars().anyMatch(c -> c > 255))",
                (
                    "                throw new IllegalArgumentException("
                    f'"{n} must contain {length} bytes");'
                ),
                (
                    f"            for (int i = 0; i < {length}; i++) "
                    f"p.set(Native.B, {offset} + i, (byte) {v}.charAt(i));"
                ),
            ]
        else:
            lines += [f"            p.set({layout}, {offset}, {v});"]
    lines += ["        }", "    }", ""]

callbacks = {
    "rm_sky_body_fn": ("Body", "BodyState", "rm_sky_body_state"),
    "rm_sky_distance_fn": ("Distance", "double", "double"),
    "rm_sky_position_fn": ("Position", "SkyPosition", "rm_sky_sky_position"),
}
for jname, ret, _ct in callbacks.values():
    lines += [
        f"    /** A synchronous {jname.lower()} callback, called on the invoking thread. */",
        "    @FunctionalInterface",
        f"    public interface {jname} {{",
        (
            "        /** Evaluate at a TT Julian day. "
            f"@param jdTt TT Julian day @return {ret} result */"
        ),
        f"        {ret} at(double jdTt);",
        "    }",
        "",
    ]

extras = {
    "gregorian_easter": ("Easter", [("int", "month"), ("int", "day")]),
    "lunar_shadow_radii": ("ShadowRadii", [("double", "umbra"), ("double", "penumbra")]),
}
for jname, fields in extras.values():
    lines += [
        "    /** Multiple scalar outputs.",
        *[f"     * @param {n} the {n} output" for t, n in fields],
        "     */",
        f"    public record {jname}({', '.join(t + ' ' + n for t, n in fields)}) {{}}",
        "",
    ]

for name, params in re.findall(r"int32_t rm_sky_(\w+)\(([^;]+)\);", HEADER):
    if name == "error_kind":
        continue
    args = arguments(params)
    assert args.pop() == ("rm_sky_error_detail", "*detail")
    outs = []
    while args and args[-1][1].startswith("*") and args[-1][0] != "void":
        outs.insert(0, args.pop())
    sig, nativeargs, layouts, setup, checks = [], [], [], [], []
    for ct, n in args:
        jn = camel(n.lstrip("*"))
        if ct in TYPES:
            jt, kind, _ = TYPES[ct]
            sig.append((jt, jn))
            layouts.append("Native." + kind)
            nativeargs.append(jn)
        elif ct in callbacks:
            jt, ret, rc = callbacks[ct]
            sig.append((jt, jn))
            layouts.append("ValueLayout.ADDRESS")
            nativeargs.append(jn + "State.stub(arena)")
            size = 8 if rc == "double" else STRUCTS[rc][2]
            writer = (
                "(value, p) -> p.set(Native.D, 0, (Double) value)"
                if rc == "double"
                else f"(value, p) -> (({ret}) value).write(p)"
            )
            setup += [
                f"            var {jn}State = new Native.Callback({jn}::at, {writer}, {size});"
            ]
            checks.append(f"            {jn}State.rethrow();")
        elif ct == "void":
            layouts.append("ValueLayout.ADDRESS")
            nativeargs.append("MemorySegment.NULL")
        elif ct == "const rm_sky_constellation_boundary":
            sig.append(("ConstellationBoundary[]", "boundaries"))
            layouts.append("ValueLayout.ADDRESS")
            nativeargs.append("table")
            setup += [
                (
                    "            var table = arena.allocate(ConstellationBoundary.LAYOUT, "
                    "Math.max(1, boundaries.length));"
                ),
                "            for (int i = 0; i < boundaries.length; i++)",
                (
                    "                boundaries[i].write(table.asSlice("
                    "i * ConstellationBoundary.LAYOUT.byteSize(), ConstellationBoundary.LAYOUT));"
                ),
            ]
        elif ct == "size_t":
            layouts.append("Native.SIZE_T")
            nativeargs.append("Native.count(boundaries.length)")
        else:
            raise ValueError((name, ct, n))
    ret = (
        extras[name][0]
        if name in extras
        else TYPES[outs[0][0]][0]
        if outs[0][0] in TYPES
        else STRUCTS[outs[0][0]][0]
    )
    lines += [
        f"    /** Call {{@code rm_sky_{name}}}.",
        *[f"     * @param {n} C input {n}; units follow the enclosing class" for t, n in sig],
        f"     * @return {ret} result copied into Java",
        "     * @throws SkyException if the C library rejects an input or cannot find an answer",
        "     */",
        f"    public static {ret} {camel(name)}({', '.join(t + ' ' + n for t, n in sig)}) {{",
        "        try (var arena = Arena.ofConfined()) {",
        *setup,
        "            var detail = arena.allocate(208, 8);",
    ]
    outreads = []
    for ct, output_name in outs:
        n = output_name.lstrip("*")
        if ct in TYPES:
            jt, kind, size = TYPES[ct]
            layout = "Native." + kind
            outreads.append(f"{n}.get({layout}, 0)")
        else:
            layout = STRUCTS[ct][0] + ".LAYOUT"
            outreads.append(f"{STRUCTS[ct][0]}.read({n})")
        lines += [f"            var {n} = arena.allocate({layout});"]
        layouts.append("ValueLayout.ADDRESS")
        nativeargs.append(n)
    layouts.append("ValueLayout.ADDRESS")
    nativeargs.append("detail")
    result = outreads[0] if len(outreads) == 1 else "new " + ret + "(" + ", ".join(outreads) + ")"
    lines += [
        f'            int code = (int) Native.invoke("{name}", Native.I,',
        f"                new MemoryLayout[] {{{', '.join(layouts)}}}, {', '.join(nativeargs)});",
        *checks,
        "            Native.finish(code, detail);",
        f"            return {result};",
        "        }",
        "    }",
        "",
    ]

# Measured overloads: one per C function that ends in _propagate (shape from capi/src/uncertain.rs).
PROPAGATE = re.findall(
    r"rm_sky_(\w+?)_propagate,\s*rm_sky_\w+_f32,\s*\[(.*?)\],\s*\[(.*?)\],\s*(\d+),\s*(\d+),",
    (ROOT / "capi/src/uncertain.rs").read_text(),
)
PLAIN = {
    name: arguments(params)
    for name, params in re.findall(r"int32_t rm_sky_(\w+)\(([^;]+)\);", HEADER)
}
for name, _pre, names, n_text, m_text in PROPAGATE:
    n, m = int(n_text), int(m_text)
    inputs = re.findall(r'"(\w+)"', names)
    assert len(inputs) == n, name
    args = PLAIN[name][:-1]
    outs = []
    while args and args[-1][1].startswith("*"):
        outs.insert(0, args.pop())
    if len(outs) > 1:
        outputs = [o[1].lstrip("*") for o in outs]
    elif outs[0][0] == "double":
        outputs = ["value"]
    else:
        outputs = [f[1] for f in STRUCTS[outs[0][0]][1] if f[0] == "double"][:m]
    assert len(outputs) == m, name
    sig, leading, order = [], [], []
    for ct, an in args:
        jn = camel(an)
        if ct in ("int32_t", "uint32_t"):
            sig.append(f"int {jn}")
            leading.append(jn)
        else:
            sig.append(f"Measured {jn}")
            order.append(an)
    assert order == inputs, (name, order, inputs)

    def param_kind(param: str) -> str:
        """Return the words that describe one parameter in the Javadoc."""
        return "integer input" if param.startswith("int") else "measured input"

    def quoted(items: list[str]) -> str:
        """Return the items as quoted, comma separated Java strings."""
        return ", ".join(f'"{i}"' for i in items)

    lines += [
        f"    /** Call {{@code rm_sky_{name}_propagate}} with measured inputs; the value has the",
        "     * same bits as the plain call.",
        *[f"     * @param {p.split()[1]} {param_kind(p)}" for p in sig],
        "     * @return value, standard deviation and gradient of each output, with warnings",
        "     * @throws SkyException if an input is outside its range or no output is left",
        "     */",
        f"    public static MeasuredResult {camel(name)}({', '.join(sig)}) {{",
        f"        return Propagate.run(\"{name}\", new int[] {{{', '.join(leading)}}},",
        f"            java.util.List.of({quoted(inputs)}), java.util.List.of({quoted(outputs)}),",
        f"            new double[] {{{', '.join(camel(i) + '.value()' for i in inputs)}}},",
        f"            new double[] {{{', '.join(camel(i) + '.stdDev()' for i in inputs)}}}, null);",
        "    }",
        "",
    ]

lines += [
    "    /** Decode a diagnostic C code without exposing a status return.",
    "     * @param code diagnostic code @return decoded error category */",
    "    public static SkyException.Kind errorKind(int code) {",
    (
        '        int kind = (int) Native.invoke("error_kind", Native.I, '
        "new MemoryLayout[] {Native.I}, code);"
    ),
    "        return SkyException.Kind.of(kind);",
    "    }",
    "    /** Get the C error category name. @param code diagnostic code @return category name */",
    '    @SuppressWarnings("restricted") // Static NUL-terminated C string; read before returning.',
    "    public static String errorKindName(int code) {",
    (
        '        var p = (MemorySegment) Native.invoke("error_kind_name", ValueLayout.ADDRESS, '
        "new MemoryLayout[] {Native.I}, code);"
    ),
    "        return p.reinterpret(64).getString(0);",
    "    }",
    "    /** Get the native version. @return version string */",
    '    @SuppressWarnings("restricted") // Static NUL-terminated C string; read before returning.',
    "    public static String version() {",
    (
        '        var p = (MemorySegment) Native.invoke("version", '
        "ValueLayout.ADDRESS, new MemoryLayout[0]);"
    ),
    "        return p.reinterpret(64).getString(0);",
    "    }",
    "",
]
for name in ("constellation_at", "constellation_at_b1875"):
    has_jd = name == "constellation_at"
    lines += [
        "    /** Look up a direction using a flat boundary table.",
        "     * @param rightAscension right ascension in radians",
        "     * @param declination declination in radians",
        *(["     * @param jdTt TT Julian day"] if has_jd else []),
        (
            "     * @param boundaries rows of raLow, raHigh, decLow (radians), "
            "and a three-byte label packed as an integer"
        ),
        "     * @return matching label and presence flag",
        "     */",
        f"    public static Constellation {camel(name)}(double rightAscension, double declination, "
        + ("double jdTt, " if has_jd else "")
        + "double[] boundaries) {",
        (
            "        if (boundaries.length % 4 != 0) "
            'throw new IllegalArgumentException("boundary rows need four values");'
        ),
        "        var rows = new ConstellationBoundary[boundaries.length / 4];",
        "        for (int i = 0; i < rows.length; i++) {",
        "            double value = boundaries[4 * i + 3];",
        "            if (!(value >= 0 && value <= 16777215 && value == Math.rint(value)))",
        (
            "                throw new IllegalArgumentException("
            '"label must be an unsigned 24-bit integer");'
        ),
        "            int label = (int) value;",
        (
            "            String text = new String(new char[] {(char) (label >> 16), "
            "(char) ((label >> 8) & 255), (char) (label & 255)});"
        ),
        (
            "            rows[i] = new ConstellationBoundary(boundaries[4 * i], "
            "boundaries[4 * i + 1], boundaries[4 * i + 2], text);"
        ),
        "        }",
        f"        return {camel(name)}(rightAscension, declination, "
        + ("jdTt, " if has_jd else "")
        + "rows);",
        "    }",
        "",
    ]
# Batch declarations live in their own C header and keep all completed rows.
lines += [
    "    /** Completed rows and the first native error, or null on success.",
    "     * @param values all outputs, including NaN for invalid elements",
    "     * @param error first error with its index presence flag",
    "     */",
    "    public record BatchResult(double[] values, SkyException error) {}",
    "",
]
batch_header = (ROOT / "capi/include/ricemath_sky_batch.h").read_text()
for name, params in re.findall(r"int32_t rm_sky_(\w+)\(([^;]+)\);", batch_header):
    inputs = re.findall(r"const double \*(\w+)", params)
    sig = ", ".join("double[] " + camel(n) for n in inputs)
    layouts, callargs, setup = [], [], []
    for n in inputs:
        jn = camel(n)
        setup += [f"            var {jn}Data = arena.allocate(Native.D, Math.max(1, {jn}.length));",
                  f"            MemorySegment.copy({jn}, 0, {jn}Data, Native.D, 0, {jn}.length);"]
        layouts += ["ValueLayout.ADDRESS", "Native.SIZE_T"]
        callargs += [jn + "Data", f"Native.count({jn}.length)"]
    count = camel(inputs[0]) + ".length"
    layouts += ["ValueLayout.ADDRESS", "Native.SIZE_T", "ValueLayout.ADDRESS"]
    callargs += ["out", f"Native.count({count})", "detail"]
    lines += [
        f"    /** Call {{@code rm_sky_{name}}} once for the input arrays.",
        *[f"     * @param {camel(n)} input array in scalar units" for n in inputs],
        "     * @return all outputs and the first error; empty arrays are accepted",
        "     */",
        f"    public static BatchResult {camel(name)}({sig}) {{",
        "        try (var arena = Arena.ofConfined()) {", *setup,
        f"            var out = arena.allocate(Native.D, Math.max(1, {count}));",
        "            var detail = arena.allocate(208, 8);",
        f'            int code = (int) Native.invoke("{name}", Native.I,',
        f"                new MemoryLayout[] {{{', '.join(layouts)}}}, {', '.join(callargs)});",
        f"            return new BatchResult(out.asSlice(0, 8L * {count}).toArray(Native.D),",
        "                code == 0 ? null : new SkyException(code, detail));",
        "        }", "    }", "",
    ]
lines += ["}"]
text = re.sub(r"(?<=[^\s*]) (?=@(?:param|return|throws)\b)", "\n     * ", "\n".join(lines)) + "\n"
path = ROOT / "java/src/main/java/com/ricemath/sky/Sky.java"
if "--check" in sys.argv:
    if not path.exists() or path.read_text() != text:
        sys.exit("Java surface differs from java/generate.py output")
else:
    path.write_text(text)

# Exercise every scalar ABI shape against a direct C call, beyond the common table.
reference = [
    "/* Generated by java/generate.py from the repository header. */",
    "#include <stdio.h>",
    '#include "ricemath_sky.h"',
    "int main(void) {",
]
values = {
    "year": "2024",
    "month": "6",
    "day": "21",
    "delta_t": "64.0",
    "latitude": "0.5",
    "longitude": "0.2",
    "height_m": "100.0",
    "distance_km": "384400.0",
    "sun_distance_km": "149597870.7",
    "moon_distance_km": "384400.0",
    "pressure_hpa": "1010.0",
    "temperature_c": "10.0",
    "mean_motion": "0.07",
    "semi_major_axis": "0.387",
    "eccentricity": "0.2",
    "seconds": "0.0",
    "k": "0",
    "kind": "0",
    "apsis": "0",
}
for name, params in re.findall(r"int32_t rm_sky_(\w+)\(([^;]+)\);", HEADER):
    if name == "error_kind" or "void *ctx" in params or "size_t count" in params:
        continue
    args = arguments(params)
    args.pop()
    outs = []
    while args and args[-1][1].startswith("*"):
        outs.insert(0, args.pop())
    inputs = [
        values.get(n, "2451545.0" if n.startswith("jd") or n == "epoch_jd_tt" else "0.1")
        for ct, n in args
    ]
    reference += ["    {", "        rm_sky_error_detail detail = {0};"]
    reads = []
    for ct, output_name in outs:
        n = output_name.lstrip("*")
        reference += [f"        {ct} {n} = {{0}};"]
        if ct in TYPES:
            reads.append(n)
        else:
            reads.extend(n + "." + f[1] for f in STRUCTS[ct][1])
    callargs = inputs + ["&" + n.lstrip("*") for ct, n in outs] + ["&detail"]
    reference += [
        f"        int code = rm_sky_{name}({', '.join(callargs)});",
        f'        printf("{name}\\t{",".join(inputs)}\\t%d\\t", code);',
    ]
    for i, read in enumerate(reads):
        reference += [f'        printf("%a{"," if i + 1 < len(reads) else ""}", (double){read});']
    reference += ["        putchar('\\n');", "    }"]
reference += ["    return 0;", "}"]
reference_path = ROOT / "java/src/test/c/reference.c"
reference_text = "\n".join(reference) + "\n"
if "--check" in sys.argv:
    if not reference_path.exists() or reference_path.read_text() != reference_text:
        sys.exit("Java C comparison differs from java/generate.py output")
else:
    reference_path.parent.mkdir(parents=True, exist_ok=True)
    reference_path.write_text(reference_text)
