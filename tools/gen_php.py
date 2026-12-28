"""Generate the PHP package surface from the C headers (standard library only).

Run `python3 -I tools/gen_php.py` to write the files, or add `--check` to compare them.
It makes php/src/declarations.h, php/src/Constants.php, php/src/Results.php, php/src/Sky.php,
and the function table of php/README.md between two marker comments.
"""

import pathlib
import re
import sys
from typing import NamedTuple

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADERS = ("ricemath_sky.h", "ricemath_sky_uncertain.h")
BEGIN = "<!-- functions: begin (made by tools/gen_php.py) -->"
END = "<!-- functions: end -->"
NOTICE = "// DO NOT EDIT: made by tools/gen_php.py from the C headers."
INT_TYPES = ("int32_t", "uint32_t")
OUT_SLOTS = 64


class Param(NamedTuple):
    """One parameter of a C function."""

    ctype: str
    name: str
    pointer: bool
    const: bool


class Func(NamedTuple):
    """One C function."""

    ret: str
    name: str
    params: list[Param]


class Struct(NamedTuple):
    """One C struct with its fields."""

    name: str
    fields: list[tuple[str, str]]


def read_headers() -> str:
    """Return the text of both headers without comments."""
    text = "\n".join((ROOT / "capi/include" / name).read_text() for name in HEADERS)
    return re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)


def parse_param(text: str) -> Param:
    """Parse one C parameter."""
    text = text.strip()
    match = re.fullmatch(r"(.*?)(\w+)", text)
    if match is None:
        message = f"Unsupported C parameter: {text}"
        raise ValueError(message)
    head = match.group(1)
    ctype = head.replace("*", " ").replace("const", " ").split()[0]
    return Param(ctype, match.group(2), "*" in head, head.lstrip().startswith("const"))


def parse_functions(text: str) -> list[Func]:
    """Return the functions of the headers in order."""
    found = []
    pattern = r"^((?:const )?\w+ ?\*?)(rm_sky_\w+)\(([^)]*)\);"
    for ret, name, params in re.findall(pattern, text, flags=re.MULTILINE):
        args = [] if params.strip() == "void" else [parse_param(p) for p in params.split(",")]
        found.append(Func(ret.strip(), name, args))
    return found


def parse_structs(text: str) -> list[Struct]:
    """Return each struct once, in the order of the headers."""
    found: dict[str, Struct] = {}
    for body, name in re.findall(r"typedef struct \w*\s*\{([^}]*)\}\s*(\w+);", text):
        fields = []
        for chunk in body.split(";"):
            if not chunk.strip():
                continue
            ctype, rest = chunk.strip().split(None, 1)
            fields += [(ctype, item.strip()) for item in rest.split(",")]
        found.setdefault(name, Struct(name, fields))
    return list(found.values())


def parse_callbacks(text: str) -> list[str]:
    """Return the callback typedef lines."""
    pattern = r"^typedef [^\n]*\(\*\w+\)[^\n]*;"
    return [line.strip() for line in re.findall(pattern, text, flags=re.MULTILINE)]


def parse_defines(text: str) -> list[tuple[str, int]]:
    """Return the integer constants of the headers."""
    return [(n, int(v)) for n, v in re.findall(r"^#define (RM_\w+) (\d+)$", text, re.MULTILINE)]


def camel(name: str) -> str:
    """Map a C name to lower camel case."""
    parts = name.split("_")
    return parts[0] + "".join(p.title() for p in parts[1:])


def pascal(name: str) -> str:
    """Map a C name to Pascal case."""
    return "".join(p.title() for p in name.split("_"))


def php_name(func: str) -> str:
    """Return the PHP method name of a C function."""
    name = func.removeprefix("rm_sky_")
    if name.endswith("_propagate_f32"):
        return camel(name.removesuffix("_f32")) + "F32"
    return camel(name)


def class_name(struct: str) -> str:
    """Return the PHP result class of a C struct."""
    return pascal(struct.removeprefix("rm_sky_"))


def php_type(ctype: str) -> str:
    """Return the PHP type of a C scalar type."""
    return "int" if ctype in INT_TYPES else "float"


def skip_reason(func: Func, structs: dict[str, Struct]) -> str | None:
    """Return why a function has no wrapper, or None when it has one."""
    name = func.name
    if name.endswith("_u"):
        return "measured-struct call; use the propagate call of the same function"
    if any(p.ctype.endswith("_fn") for p in func.params):
        return "needs a C callback; call the C library with the FFI object"
    if any(p.ctype == "size_t" or (p.const and "propagate" not in name) for p in func.params):
        return "needs a row array; call the C library with the FFI object"
    for param in func.params:
        struct = structs.get(param.ctype)
        if struct is not None and any("[" in field for _, field in struct.fields):
            return "result holds a byte array; call the C library with the FFI object"
    return None


def is_detail(param: Param) -> bool:
    """Tell whether a parameter is the error detail pointer."""
    return param.ctype == "rm_sky_error_detail"


def header_text() -> str:
    """Return the declarations file."""
    text = read_headers()
    lines = [
        "/* DO NOT EDIT: made by tools/gen_php.py from the C headers. */",
        "typedef struct rm_sky_error_detail { int32_t code; uint32_t set; uint64_t expected;"
        " uint64_t found; uint64_t index; double expected_value; double found_value;"
        " char field[32]; char reason[128]; } rm_sky_error_detail;",
    ]
    for struct in parse_structs(text):
        if struct.name == "rm_sky_error_detail":
            continue
        body = " ".join(f"{ctype} {field};" for ctype, field in struct.fields)
        lines.append(f"typedef struct {struct.name} {{ {body} }} {struct.name};")
    lines += parse_callbacks(text)
    for func in parse_functions(text):
        args = ", ".join(c_param(p) for p in func.params) or "void"
        lines.append(f"{func.ret} {func.name}({args});")
    return "\n".join(lines) + "\n"


def c_param(param: Param) -> str:
    """Return the C text of a parameter."""
    prefix = "const " if param.const else ""
    star = " *" if param.pointer else " "
    return f"{prefix}{param.ctype}{star}{param.name}"


def constants_text() -> str:
    """Return the PHP class of the C integer constants."""
    rows = [
        f"    public const {n.removeprefix('RM_SKY_')} = {v};"
        for n, v in parse_defines(read_headers())
    ]
    head = f"<?php\n{NOTICE}\ndeclare(strict_types=1);\n\nnamespace RiceMath\\Sky;\n\n"
    doc = "/** Integer constants of the C headers, without the prefix RM_SKY_. */\n"
    return head + doc + "final class Constants\n{\n" + "\n".join(rows) + "\n}\n"


def result_class(struct: Struct) -> str:
    """Return the PHP readonly class of a struct."""
    args = []
    for ctype, field in struct.fields:
        args.append(f"        public {php_type(ctype)} ${camel(field)},")
    body = "\n".join(args)
    name = class_name(struct.name)
    doc = f"/** Result of the C struct {struct.name}. */\n"
    ctor = f"    public function __construct(\n{body}\n    ) {{\n    }}\n"
    return f"{doc}final readonly class {name}\n{{\n{ctor}}}\n"


def results_text() -> str:
    """Return the file of the result classes."""
    head = f"<?php\n{NOTICE}\ndeclare(strict_types=1);\n\nnamespace RiceMath\\Sky;\n\n"
    used = [s for s in parse_structs(read_headers()) if wanted_struct(s)]
    uncertain = (
        "/** Result of a propagate call: values, standard deviations, notes and gradient. */\n"
        "final readonly class Uncertain\n{\n"
        "    /**\n"
        "     * @param list<float> $values one value for each output\n"
        "     * @param list<float> $stdDevs one standard deviation for each output\n"
        "     * @param list<int> $notes 0, or kind + 256 * (input position + 1); see Sky::noteText\n"
        "     * @param list<list<float>>|null $gradient d output k / d input i, or null\n"
        "     */\n"
        "    public function __construct(\n"
        "        public array $values,\n        public array $stdDevs,\n"
        "        public array $notes,\n        public ?array $gradient,\n"
        "    ) {\n    }\n}\n"
    )
    return head + "\n".join(result_class(s) for s in used) + "\n" + uncertain


def wanted_struct(struct: Struct) -> bool:
    """Tell whether a struct becomes a PHP result class."""
    if struct.name in {"rm_sky_error_detail", "rm_measured", "rm_measured_out"}:
        return False
    if struct.name.endswith("_f32"):
        return False
    return not any("[" in field for _, field in struct.fields)


class Plan(NamedTuple):
    """The wrapper plan of the generator."""

    funcs: list[Func]
    structs: dict[str, Struct]


def load_plan() -> Plan:
    """Read the headers and return the plan."""
    text = read_headers()
    return Plan(parse_functions(text), {s.name: s for s in parse_structs(text)})


def outputs_of(func: Func) -> list[Param]:
    """Return the output pointers of a plain function."""
    return [p for p in func.params if p.pointer and not p.const and not is_detail(p)]


def inputs_of(func: Func) -> list[Param]:
    """Return the scalar inputs of a plain function."""
    return [p for p in func.params if not p.pointer]


def out_fields(func: Func, structs: dict[str, Struct]) -> int:
    """Return the number of numeric outputs of a plain function."""
    outs = outputs_of(func)
    if len(outs) == 1 and outs[0].ctype in structs:
        return len(structs[outs[0].ctype].fields)
    return len(outs)


def status_method(func: Func, structs: dict[str, Struct]) -> str:
    """Return the PHP method of a function with status and detail."""
    outs = outputs_of(func)
    ins = inputs_of(func)
    sig = ", ".join(f"{php_type(p.ctype)} ${camel(p.name)}" for p in ins)
    lines = [
        "        $ffi = Library::ffi();",
        "        $detail = $ffi->new('rm_sky_error_detail');",
    ]
    call = [f"${camel(p.name)}" for p in ins]
    for out in outs:
        lines.append(f"        ${camel(out.name)} = $ffi->new('{out.ctype}');")
        call.append(f"\\FFI::addr(${camel(out.name)})")
    call.append("\\FFI::addr($detail)")
    lines.append(f"        $code = $ffi->{func.name}({', '.join(call)});")
    lines.append("        if ($code !== 0) {\n            throw SkyException::fromDetail($code, $detail);\n        }")
    if len(outs) == 1 and outs[0].ctype in structs:
        struct = structs[outs[0].ctype]
        values = ", ".join(f"${camel(outs[0].name)}->{f}" for _, f in struct.fields)
        ret_type = class_name(struct.name)
        lines.append(f"        return new {ret_type}({values});")
    elif len(outs) == 1:
        ret_type = php_type(outs[0].ctype)
        lines.append(f"        return ${camel(outs[0].name)}->cdata;")
    else:
        ret_type = "array"
        pairs = ", ".join(f"'{o.name}' => ${camel(o.name)}->cdata" for o in outs)
        lines.append(f"        return [{pairs}];")
    return method(func, sig, ret_type, lines)


def method(func: Func, sig: str, ret_type: str, lines: list[str]) -> str:
    """Return the text of one static method."""
    doc = f"    /** Call {func.name} of the C library. */\n"
    head = f"    public static function {php_name(func.name)}({sig}): {ret_type}\n    {{\n"
    return doc + head + "\n".join(lines) + "\n    }\n"


def plain_method(func: Func) -> str:
    """Return the PHP method of a function with no detail."""
    ins = inputs_of(func)
    sig = ", ".join(f"{php_type(p.ctype)} ${camel(p.name)}" for p in ins)
    args = ", ".join(f"${camel(p.name)}" for p in ins)
    call = f"Library::ffi()->{func.name}({args})"
    if func.ret.startswith("const char"):
        return method(func, sig, "string", [f"        return Library::text({call});"])
    return method(func, sig, "int", [f"        return {call};"])


def propagate_method(func: Func, plan: Plan) -> str:
    """Return the PHP method of a propagate call."""
    base = func.name.removesuffix("_f32").removesuffix("_propagate")
    plain = next(f for f in plan.funcs if f.name == base)
    ints = [p for p in inputs_of(plain) if p.ctype in INT_TYPES]
    n_in = len([p for p in inputs_of(plain) if p.ctype not in INT_TYPES])
    n_out = out_fields(plain, plan.structs)
    ctype = "float" if func.name.endswith("_f32") else "double"
    sig = "".join(f"int ${camel(p.name)}, " for p in ints)
    sig += "array $values, array $stdDevs, ?array $corr = null, bool $gradient = false"
    int_list = ", ".join(f"${camel(p.name)}" for p in ints)
    call = (
        f"        return self::propagate('{func.name}', '{ctype}', [{int_list}],"
        f" [{n_in}, {n_out}], [$values, $stdDevs, $corr], $gradient);"
    )
    return method(func, sig, "Uncertain", [call])


def make_method(func: Func, plan: Plan) -> str | None:
    """Return the PHP method of a function, or None when it has none."""
    if skip_reason(func, plan.structs) is not None:
        return None
    if "_propagate" in func.name:
        return propagate_method(func, plan)
    if not any(is_detail(p) for p in func.params):
        return plain_method(func)
    return status_method(func, plan.structs)


PROPAGATE = """    /**
     * Call a propagate function of the C library.
     *
     * @param list<int> $ints integer inputs in C order
     * @param array{int, int} $sizes number of inputs and number of outputs
     * @param array{array<int, float>, array<int, float>, array<int, float>|null} $arrays
     */
    private static function propagate(
        string $function,
        string $ctype,
        array $ints,
        array $sizes,
        array $arrays,
        bool $gradient,
    ): Uncertain {
        [$nIn, $nOut] = $sizes;
        [$values, $stdDevs, $corr] = $arrays;
        if (count($values) !== $nIn || count($stdDevs) !== $nIn) {
            throw new \\InvalidArgumentException("Expected $nIn values and $nIn standard deviations.");
        }
        if ($corr !== null && count($corr) !== $nIn * $nIn) {
            throw new \\InvalidArgumentException("Expected a correlation list of " . $nIn * $nIn . " numbers.");
        }
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $v = self::filled($ffi, $ctype, $values);
        $s = self::filled($ffi, $ctype, $stdDevs);
        $c = $corr === null ? null : self::filled($ffi, $ctype, $corr);
        $outValue = $ffi->new($ctype . '[' . OUT_SLOTS . ']');
        $outStd = $ffi->new($ctype . '[' . OUT_SLOTS . ']');
        $outNote = $ffi->new('int32_t[' . OUT_SLOTS . ']');
        $outGrad = $gradient ? $ffi->new($ctype . '[' . (OUT_SLOTS * $nIn) . ']') : null;
        $code = $ffi->$function(...$ints, ...[$v, $s, $c, $outValue, $outStd, $outNote, $outGrad, \\FFI::addr($detail)]);
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        $out = ['v' => [], 's' => [], 'n' => [], 'g' => []];
        for ($k = 0; $k < $nOut; $k++) {
            $out['v'][] = (float) $outValue[$k];
            $out['s'][] = (float) $outStd[$k];
            $out['n'][] = (int) $outNote[$k];
            if ($outGrad !== null) {
                $row = [];
                for ($i = 0; $i < $nIn; $i++) {
                    $row[] = (float) $outGrad[$k * $nIn + $i];
                }
                $out['g'][] = $row;
            }
        }
        return new Uncertain($out['v'], $out['s'], $out['n'], $gradient ? $out['g'] : null);
    }

    /**
     * Make a C array from a PHP list.
     *
     * @param array<int, float> $list numbers
     */
    private static function filled(\\FFI $ffi, string $ctype, array $list): \\FFI\\CData
    {
        $data = $ffi->new($ctype . '[' . count($list) . ']');
        foreach (array_values($list) as $i => $item) {
            $data[$i] = (float) $item;
        }
        return $data;
    }
"""


def sky_text() -> str:
    """Return the file of the wrapper class."""
    plan = load_plan()
    methods = [m for f in plan.funcs if (m := make_method(f, plan)) is not None]
    head = f"<?php\n{NOTICE}\ndeclare(strict_types=1);\n\nnamespace RiceMath\\Sky;\n\n"
    doc = "/** Static wrappers of the C library functions. */\n"
    slots = f"    private const OUT_SLOTS = {OUT_SLOTS};\n\n"
    body = PROPAGATE.replace("OUT_SLOTS", "self::OUT_SLOTS")
    return head + doc + "final class Sky\n{\n" + slots + "\n".join(methods) + "\n" + body + "}\n"


UNIT_RULES = (
    ("delta_t", "s"), ("seconds", "s"), ("utc_offset", "h"), ("height_m", "m"),
    ("pressure", "hPa"), ("temperature", "deg C"), ("_deg", "deg"), ("rho", "equatorial radii"),
    ("jd", "days"), ("separation", "rad"), ("magnitude", "number"), ("fraction", "0 to 1"),
    ("distance_km", "km"), ("distance", "km, au for the Sun"), ("radius", "km"),
    ("year", "years"), ("day", "days"), ("month", "number"), ("kind", "code"),
    ("has_", "flag 0 or 1"), ("quarter", "code"), ("apsis", "code"), ("perigee", "flag"),
    ("ascending", "flag"), ("set", "flag"),
)


def unit_of(name: str) -> str:
    """Return the unit text of a parameter or field name."""
    for key, unit in UNIT_RULES:
        if key in name:
            return unit
    return "rad"


def describe(items: list[tuple[str, str]]) -> str:
    """Return a list of names with units."""
    return ", ".join(f"{n.replace('_', ' ')} ({unit_of(n)})" for _, n in items) or "none"


def table_row(func: Func, plan: Plan) -> str:
    """Return the table line of a plain function."""
    ins = [(p.ctype, p.name) for p in inputs_of(func)]
    outs = outputs_of(func)
    if len(outs) == 1 and outs[0].ctype in plan.structs:
        result = describe(plan.structs[outs[0].ctype].fields)
    elif outs:
        result = describe([(o.ctype, o.name) for o in outs])
    else:
        result = "a number or a text"
    sig = ", ".join(f"{php_type(c)} ${camel(n)}" for c, n in ins)
    forms = f"`Sky::{php_name(func.name)}({sig})`"
    names = {f.name for f in plan.funcs}
    if func.name + "_propagate" in names:
        forms += f"<br>`Sky::{php_name(func.name + '_propagate')}` and `...F32`"
    inputs = describe(ins)
    return f"| {forms} | {inputs} | {result} |"


def table_text() -> str:
    """Return the function table of the page."""
    plan = load_plan()
    rows = ["| Call | Inputs, with units | Result, with units |", "|---|---|---|"]
    for func in plan.funcs:
        if "_propagate" in func.name or func.name.endswith("_u"):
            continue
        if skip_reason(func, plan.structs) is None:
            rows.append(table_row(func, plan))
    return "\n".join(rows)


def readme_text(current: str) -> str:
    """Return the page with the table between the markers replaced."""
    start = current.index(BEGIN) + len(BEGIN)
    stop = current.index(END)
    return current[:start] + "\n" + table_text() + "\n" + current[stop:]


def targets() -> dict[pathlib.Path, str]:
    """Return each generated file with its text."""
    page = ROOT / "php/README.md"
    out = {
        ROOT / "php/src/declarations.h": header_text(),
        ROOT / "php/src/Constants.php": constants_text(),
        ROOT / "php/src/Results.php": results_text(),
        ROOT / "php/src/Sky.php": sky_text(),
    }
    if page.exists() and BEGIN in page.read_text():
        out[page] = readme_text(page.read_text())
    return out


def main(argv: list[str]) -> int:
    """Write the generated files, or compare them with --check."""
    check = "--check" in argv
    status = 0
    for path, text in targets().items():
        have = path.read_text() if path.exists() else None
        if have == text:
            continue
        if check:
            sys.stderr.write(f"{path.relative_to(ROOT)} is not up to date; run tools/gen_php.py\n")
            status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
