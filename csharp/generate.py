"""Generate the C# surface (csharp/src/Sky.g.cs) and csharp/README.md.

The inputs are capi/include/ricemath_sky.h, docs/pages/functions.md and csharp/README.template.md.
Run python3 -I csharp/generate.py (write) or python3 -I csharp/generate.py --check (compare).
"""

import importlib.util
import pathlib
import re
import sys
from types import ModuleType

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = (ROOT / "capi/include/ricemath_sky.h").read_text()
# The forms of this language come with its own task. Their generated block
# contains only number-form declarations and types; keep the plain header strict.
HEADER = HEADER.split("/* @generated number forms:", 1)[0]
KEYWORDS = {"event", "object", "string", "params", "base", "in", "out", "ref", "checked", "fixed"}
SCALARS = {"double": "double", "int32_t": "int", "uint32_t": "uint", "uint64_t": "ulong"}
NATIVE = {"double": "double", "int32_t": "int", "uint32_t": "uint", "uint64_t": "ulong"}
CALLBACKS = {
    "rm_sky_body_fn": ("Body", "BodyState", "rm_sky_body_state"),
    "rm_sky_distance_fn": ("Distance", "double", "double"),
    "rm_sky_position_fn": ("Position", "SkyPosition", "rm_sky_sky_position"),
}
EXTRAS = {
    "gregorian_easter": ("Easter", ["month", "day"]),
    "lunar_shadow_radii": ("ShadowRadii", ["umbra", "penumbra"]),
}
SKIP_RECORDS = {"rm_sky_error_detail"}
PUBLIC_WRITE = {"rm_sky_body_state", "rm_sky_sky_position", "rm_sky_constellation_boundary"}
CC = "[UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]"
STRUCTS: dict[str, list[tuple[str, str, str]]] = {}
for _cname, _body in re.findall(r"typedef struct (\w+) \{(.*?)\}", HEADER):
    STRUCTS[_cname] = re.findall(r"(\w+) (\w+)(?:\[(\d+)\])?;", _body)


def pascal(name: str) -> str:
    """Map a C name to PascalCase."""
    return "".join(p[:1].upper() + p[1:] for p in name.split("_"))


def camel(name: str) -> str:
    """Map a C name to lower camel case, avoiding keywords."""
    text = pascal(name)
    text = text[:1].lower() + text[1:]
    return "@" + text if text in KEYWORDS else text


def type_name(cname: str) -> str:
    """Map a C struct name to a C# record struct name."""
    return pascal(cname.removeprefix("rm_sky_").removesuffix("_values"))


def native_name(cname: str) -> str:
    """Map a C struct name to the native struct name."""
    return "N_" + cname.removeprefix("rm_sky_")


def arguments(params: str) -> list[tuple[str, str]]:
    """Parse the named C parameters."""
    args = []
    for param in params.split(","):
        match = re.fullmatch(r"(.+?)\s+(\*?\w+)", param.strip())
        if match is None:
            message = f"unsupported C parameter: {param}"
            raise ValueError(message)
        args.append((match.group(1), match.group(2)))
    return args


def prop_type(ctype: str, name: str, length: str) -> str:
    """Return the public C# type of a struct field."""
    if length:
        return "string"
    if name.startswith("has_"):
        return "bool"
    return SCALARS[ctype]


def gen_types(out: list[str]) -> None:
    """Write the native structs, the public records and the callback delegates."""
    for cname, fields in STRUCTS.items():
        out += ["[StructLayout(LayoutKind.Sequential)]",
                f"internal unsafe struct {native_name(cname)}", "{"]
        for ct, n, ln in fields:
            out.append(f"    public fixed byte {n}[{ln}];" if ln
                       else f"    public {NATIVE[ct]} {n};")
        out += ["}", ""]
    for cname, fields in STRUCTS.items():
        if cname in SKIP_RECORDS:
            continue
        props = ", ".join(f"{prop_type(ct, n, ln)} {pascal(n)}" for ct, n, ln in fields)
        out += [(f"/// <summary>Result of the C type {cname}; units follow the method."
                 "</summary>"),
                f"public readonly record struct {type_name(cname)}({props});", ""]
    for name, ret, _c in CALLBACKS.values():
        out += [(f"/// <summary>A synchronous {name.lower()} callback, called on the calling "
                 "thread.</summary>"),
                f"public delegate {ret} {name}Func(double jdTt);", ""]
    for name, (rec, fields) in EXTRAS.items():
        header_match = re.search(rf"rm_sky_{name}\(([^;]+)\);", HEADER)
        if header_match is None:
            raise MissingInputError
        decl = header_match.group(1)
        ctypes = [ct for ct, n in arguments(decl)
                  if n.startswith("*") and ct != "rm_sky_error_detail"]
        props = ", ".join(f"{SCALARS[ct]} {pascal(f)}"
                          for ct, f in zip(ctypes, fields, strict=True))
        out += [f"/// <summary>Several scalar outputs of {name}.</summary>",
                f"public readonly record struct {rec}({props});", ""]


def gen_convert(out: list[str]) -> None:
    """Write the native to public conversions and back."""
    for cname, fields in STRUCTS.items():
        if cname in SKIP_RECORDS:
            continue
        rec, nat = type_name(cname), native_name(cname)
        args = []
        for _ct, n, ln in fields:
            if ln:
                args.append(f"Text(v.{n}, {ln})")
            elif n.startswith("has_"):
                args.append(f"v.{n} != 0")
            else:
                args.append(f"v.{n}")
        out.append(f"    private static {rec} From({nat} v) => new({', '.join(args)});")
        if cname in PUBLIC_WRITE:
            out += [f"    internal static {nat} ToNative({rec} r)", "    {",
                    f"        {nat} v = default;"]
            for _ct, n, ln in fields:
                if ln:
                    out.append(f'        SetText(v.{n}, {ln}, r.{pascal(n)}, "{n}");')
                else:
                    out.append(f"        v.{n} = r.{pascal(n)};")
            out += ["        return v;", "    }"]
    out.append("")


def parse_functions() -> list[tuple[str, list[tuple[str, str]], list[tuple[str, str]]]]:
    """Return (name, inputs, outputs) for each function that returns a status code."""
    result = []
    for name, params in re.findall(r"int32_t rm_sky_(\w+)\(([^;]+)\);", HEADER):
        if name == "error_kind":
            continue
        args = arguments(params)
        assert args.pop() == ("rm_sky_error_detail", "*detail")
        outs = []
        while args and args[-1][1].startswith("*") and args[-1][0] != "void" \
                and not args[-1][0].startswith("const"):
            outs.insert(0, args.pop())
        result.append((name, args, outs))
    return result


def out_type(name: str, outs: list[tuple[str, str]]) -> str:
    """Return the public result type of a function."""
    if name in EXTRAS:
        return EXTRAS[name][0]
    ct = outs[0][0]
    return SCALARS[ct] if ct in SCALARS else type_name(ct)


def signature(name: str, args: list[tuple[str, str]], outs: list[tuple[str, str]]) -> str:
    """Return the public C# signature of a function, without a body."""
    params = []
    for ct, n in args:
        pn = camel(n.lstrip("*"))
        if ct in SCALARS:
            params.append(f"{SCALARS[ct]} {pn}")
        elif ct in CALLBACKS:
            params.append(f"{CALLBACKS[ct][0]}Func {pn}")
        elif ct.startswith("const rm_sky_constellation_boundary"):
            params.append("ReadOnlySpan<ConstellationBoundary> boundaries")
    return f"{out_type(name, outs)} {pascal(name)}({', '.join(params)})"


def native_params(name: str, args: list[tuple[str, str]]) -> tuple[list[str], list[str], list[str]]:
    """Return the native parameters, the call arguments and the setup lines of the inputs."""
    nargs, call, setup = [], [], []
    cb = 0
    for ct, n in args:
        pn = camel(n.lstrip("*"))
        if ct in SCALARS:
            nargs.append(f"{SCALARS[ct]} {n}")
            call.append(pn)
        elif ct in CALLBACKS:
            kind, _r, cstruct = CALLBACKS[ct]
            outp = "double*" if cstruct == "double" else f"{native_name(cstruct)}*"
            nargs.append(f"delegate* unmanaged[Cdecl]<void*, double, {outp}, int> {n}")
            call.append(f"&Trampolines.{kind}{cb}")
            setup.append(f"ArgumentNullException.ThrowIfNull({pn});")
            cb += 1
        elif ct == "void":
            nargs.append("void* ctx")
            call.append("(void*)GCHandle.ToIntPtr(handle)")
        elif ct.startswith("const rm_sky_constellation_boundary"):
            nargs.append("N_constellation_boundary* boundaries")
            call.append("p")
        elif ct == "size_t":
            nargs.append("nuint count")
            call.append("(nuint)boundaries.Length")
        else:
            raise ValueError((name, ct))
    return nargs, call, setup


def invoke_lines(
    args: list[tuple[str, str]], cbs: list[tuple[str, str]], invoke: str,
) -> list[str]:
    """Return the lines that call the native function, with callback or table handling."""
    if cbs:
        fns = ", ".join(camel(n.lstrip("*")) for _c, n in cbs)
        return [f"        var state = new CallbackState({fns});",
                "        var handle = GCHandle.Alloc(state);", "        try", "        {",
                f"            {invoke}", "        }", "        finally", "        {",
                "            handle.Free();", "        }", "        state.Rethrow();"]
    if any(ct.startswith("const") for ct, _n in args):
        return [("        var table = new N_constellation_boundary"
                 "[Math.Max(1, boundaries.Length)];"),
                "        for (int i = 0; i < boundaries.Length; i++)", "        {",
                "            table[i] = ToNative(boundaries[i]);", "        }", "",
                "        fixed (N_constellation_boundary* p = table)", "        {",
                f"            {invoke}", "        }"]
    return [f"        {invoke}"]


def gen_methods(out: list[str], natives: list[str]) -> None:
    """Write one public method and one native import for each function."""
    for name, args, outs in parse_functions():
        nargs, call, setup = native_params(name, args)
        cbs = [(ct, n) for ct, n in args if ct in CALLBACKS]
        outvars = []
        for ct, n in outs:
            v = "result" if n == "*out" else n.lstrip("*")
            nat = SCALARS[ct] if ct in SCALARS else native_name(ct)
            nargs.append(f"{nat}* {v}")
            outvars.append((ct, v, nat))
            call.append("&" + v)
        nargs.append("N_error_detail* detail")
        call.append("&d")
        natives += ["    [LibraryImport(LibraryName)]", f"    {CC}",
                    f"    internal static partial int rm_sky_{name}({', '.join(nargs)});",
                    ""]
        res = out_type(name, outs)
        out += [(f"    /// <summary>Calls rm_sky_{name}; throws SkyException when the C "
                 "library fails.</summary>"),
                f"    public static {signature(name, args, outs)}", "    {"]
        out += [f"        {s}" for s in setup]
        out += [f"        {nat} {v} = default;" for _ct, v, nat in outvars]
        out += ["        N_error_detail d = default;", "        int code;"]
        out += invoke_lines(args, cbs, f"code = Native.rm_sky_{name}({', '.join(call)});")
        out.append("        Native.Check(code, d);")
        if name in EXTRAS:
            out.append(f"        return new {res}({', '.join(v for _c, v, _n in outvars)});")
        elif outvars[0][0] in SCALARS:
            out.append(f"        return {outvars[0][1]};")
        else:
            out.append(f"        return From({outvars[0][1]});")
        out += ["    }", ""]


PROPAGATE = re.findall(
    r"rm_sky_(\w+?)_propagate,\s*rm_sky_\w+_f32,\s*\[(.*?)\],\s*\[(.*?)\],\s*(\d+),\s*(\d+),",
    (ROOT / "capi/src/uncertain.rs").read_text(),
)


def gen_propagate(out: list[str], natives: list[str]) -> None:
    """Write the Measured overload and Propagate method of each C function ending in _propagate."""
    plain = {name: (args, outs) for name, args, outs in parse_functions()}
    for name, _pre, names, n_text, m_text in PROPAGATE:
        n, m = int(n_text), int(m_text)
        inputs = re.findall(r'"(\w+)"', names)
        assert len(inputs) == n, name
        args, outs = plain[name]
        if len(outs) > 1:
            outputs = [o[1].lstrip("*") for o in outs]
        elif outs[0][0] == "double":
            outputs = ["value"]
        else:
            outputs = [f[1] for f in STRUCTS[outs[0][0]] if f[0] == "double"][:m]
        assert len(outputs) == m, name
        leading = [(ct, a) for ct, a in args if ct in ("int32_t", "uint32_t")]
        reals = [a for ct, a in args if ct == "double"]
        assert reals == inputs, (name, reals, inputs)
        lead_sig = [f"{SCALARS[ct]} {camel(a)}" for ct, a in leading]
        lead_use = [camel(a) for _ct, a in leading]
        pascal_name = pascal(name)
        nat = [f"{SCALARS[ct]} {a}" for ct, a in leading]
        nat += ["double* value", "double* std_dev", "double* corr", "double* out_value",
                "double* out_std_dev",
                "int* out_note", "double* out_grad", "N_error_detail* detail"]
        natives += ["    [LibraryImport(LibraryName)]", f"    {CC}",
                    (f"    internal static partial int "
                    f"rm_sky_{name}_propagate({', '.join(nat)});"), ""]
        in_names = ", ".join(f'"{i}"' for i in inputs)
        out_names = ", ".join(f'"{o}"' for o in outputs)
        meas = [f"Measured {camel(i)}" for i in inputs]
        vals_arg = "[" + ", ".join(camel(i) + ".Value" for i in inputs) + "]"
        stds_arg = "[" + ", ".join(camel(i) + ".StdDev" for i in inputs) + "]"
        span_sig = ["ReadOnlySpan<double> values", "ReadOnlySpan<double> stdDevs",
                    "ReadOnlySpan<double> corr = default"]
        call_tail = ["pv", "ps", "pc", "ov", "os", "on", "og", "&d"]
        out += [
            (f"    /// <summary>Calls {pascal_name} with measured inputs; the value has the "
            f"same bits as the plain call.</summary>"),
            *[f'    /// <param name="{u}">The integer input.</param>' for u in lead_use],
            *[(f'    /// <param name="{camel(i)}">The measured input: value and standard '
            f"deviation.</param>") for i in inputs],
            ("    /// <returns>Value, standard deviation and gradient of each output, with "
            "near_limit warnings.</returns>"),
            ('    /// <exception cref="SkyException">An input is outside its range, or no '
            "output is left.</exception>"),
            f"    public static MeasuredResult {pascal_name}({', '.join(lead_sig + meas)}) =>",
            f"        {pascal_name}Propagate({', '.join([*lead_use, vals_arg, stds_arg])});",
            "",
            (f"    /// <summary>Calls rm_sky_{name}_propagate with spans and an optional "
            f"correlation matrix.</summary>"),
            *[f'    /// <param name="{u}">The integer input.</param>' for u in lead_use],
            ('    /// <param name="values">The nominal values of the real inputs, in the '
            "order of the plain call.</param>"),
            '    /// <param name="stdDevs">The standard deviations; 0 is an exact input.</param>',
            ('    /// <param name="corr">The row-major correlation matrix, or empty for '
            "independent inputs.</param>"),
            ("    /// <returns>Value, standard deviation and gradient of each output, with "
            "near_limit warnings.</returns>"),
            ('    /// <exception cref="SkyException">An input or the matrix is not valid, '
            "or no output is left.</exception>"),
            (f"    public static MeasuredResult "
            f"{pascal_name}Propagate({', '.join([*lead_sig, *span_sig])})"),
            "    {",
            f"        CheckShapes(values, stdDevs, corr, {n});",
            f"        var outValue = new double[{m}];",
            f"        var outStd = new double[{m}];",
            f"        var outNote = new int[{m}];",
            f"        var outGrad = new double[{m * n}];",
            "        N_error_detail d = default;",
            "        int code;",
            ("        fixed (double* pv = values, ps = stdDevs, pc = corr, ov = outValue, os "
            "= outStd, og = outGrad)"),
            "        fixed (int* on = outNote)",
            "        {",
            (f"            code = "
            f"Native.rm_sky_{name}_propagate({', '.join([*lead_use, *call_tail])});"),
            "        }",
            "",
            "        Native.Check(code, d);",
            (f"        return Finish([{in_names}], [{out_names}], outValue, outStd, outNote, "
            f"outGrad);"),
            "    }",
            "",
        ]


def gen_trampolines() -> list[str]:
    """Write the unmanaged callbacks that call the C# delegates."""
    tramp = []
    for kind, _r, cstruct in CALLBACKS.values():
        outp = "double*" if cstruct == "double" else f"{native_name(cstruct)}*"
        expr = "*o = r;" if cstruct == "double" else "*o = Sky.ToNative(r);"
        for i in range(2):
            tramp += [
                "    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]",
                f"    internal static int {kind}{i}(void* ctx, double jd, {outp} o)", "    {",
                "        var state = (CallbackState)GCHandle.FromIntPtr((nint)ctx).Target!;",
                "        if (state.Failed)", "        {", "            return 1;", "        }", "",
                "        try", "        {",
                f"            var r = (({kind}Func)state.Functions[{i}])(jd);",
                f"            {expr}", "            return 0;", "        }",
                "        catch (Exception e)", "        {", "            state.Capture(e);",
                "            return 1;", "        }", "    }", ""]
    return tramp


def gen_batch(methods: list[str], natives: list[str]) -> None:
    """Generate array calls from the batch header, preserving outputs and errors."""
    header = (ROOT / "capi/include/ricemath_sky_batch.h").read_text()
    for name, params in re.findall(r"int32_t rm_sky_(\w+)\(([^;]+)\);", header):
        inputs = re.findall(r"const double \*(\w+)", params)
        sig = ", ".join("ReadOnlySpan<double> " + camel(n) for n in inputs)
        native, call = [], []
        pins = []
        for n in inputs:
            pn = camel(n)
            native += [f"double* {n}", f"nuint {n}_len"]
            call += ["p" + pn, f"(nuint){pn}.Length"]
            pins.append(f"double* p{pn} = {pn}")
        native += ["double* output", "nuint out_len", "N_error_detail* detail"]
        call += ["po", "(nuint)values.Length", "&d"]
        methods += [
            (f"    /// <summary>Call rm_sky_{name} once; "
             "preserve all outputs and the first error.</summary>"),
            f"    public static BatchResult {pascal(name)}({sig})",
            "    {", f"        var values = new double[{camel(inputs[0])}.Length];",
            "        N_error_detail d = default;", "        int code;",
            *[f"        fixed ({pin})" for pin in pins],
            "        fixed (double* po = values)", "        {",
            f"            code = Native.rm_sky_{name}({', '.join(call)});", "        }",
            "", "        try", "        {", "            Native.Check(code, d);",
            "            return new BatchResult(values, null);", "        }",
            "        catch (SkyException error)", "        {",
            "            return new BatchResult(values, error);", "        }", "    }", "",
        ]
        natives += ["    [LibraryImport(LibraryName)]", f"    {CC}",
                    f"    internal static partial int rm_sky_{name}({', '.join(native)});", ""]


def build_source() -> str:
    """Return the text of Sky.g.cs."""
    types, convert, methods, natives = [], [], [], []
    gen_types(types)
    gen_convert(convert)
    gen_methods(methods, natives)
    gen_propagate(methods, natives)
    gen_batch(methods, natives)
    types += ["/// <summary>All batch outputs and the first error, or null on success.</summary>",
              "public readonly record struct BatchResult(double[] Values, SkyException? Error);",
              ""]
    head = ["// <auto-generated>",
            "// Generated by python3 -I csharp/generate.py from capi/include/ricemath_sky.h.",
            "// </auto-generated>", "#nullable enable", "using System;",
            "using System.Runtime.CompilerServices;", "using System.Runtime.InteropServices;", "",
            "namespace RiceMath.Sky;", ""]
    fixed_imports = []
    for decl in ("int rm_sky_error_kind(int code)", "byte* rm_sky_error_kind_name(int code)",
                 "byte* rm_sky_version()"):
        fixed_imports += ["    [LibraryImport(LibraryName)]", f"    {CC}",
                          f"    internal static partial {decl};", ""]
    body = (head + types
            + ["/// <summary>Astronomy functions over the C library ricemath_sky_capi.</summary>",
               "public static unsafe partial class Sky", "{"] + convert + methods
            + ["    /// <summary>Gives the version text of the C library.</summary>",
               ("    public static string Version() => "
                "Marshal.PtrToStringUTF8((nint)Native.rm_sky_version())!;"), "",
               ("    /// <summary>Gives the error kind of a diagnostic code of the C library."
                "</summary>"),
               ("    public static SkyErrorKind ErrorKind(int code) => "
                "(SkyErrorKind)Native.rm_sky_error_kind(code);"), "",
               "    /// <summary>Gives the name of the error kind of a diagnostic code.</summary>",
               "    public static string ErrorKindName(int code) =>",
               ("        Marshal.PtrToStringUTF8((nint)Native.rm_sky_error_kind_name(code))!;"),
               "}", "",
               "internal static unsafe partial class Native", "{",
               '    internal const string LibraryName = "ricemath_sky_capi";', ""]
            + fixed_imports + natives + ["}", "", "internal static unsafe class Trampolines", "{"]
            + gen_trampolines() + ["}", ""])
    return "\n".join(body)


class MissingInputError(Exception):
    """An input of the generator is missing."""

def load_pages() -> ModuleType:
    """Load tools/check_pages.py as a module."""
    spec = importlib.util.spec_from_file_location("check_pages", ROOT / "tools/check_pages.py")
    if spec is None or spec.loader is None:
        raise MissingInputError
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def function_sections() -> tuple[str, list[str]]:
    """Return the Functions part of the page and the Rust functions that have no C# method."""
    pages = load_pages()
    ftext = (ROOT / "docs/pages/functions.md").read_text()
    parts = re.split(r"^(### .*)$", ftext, flags=re.MULTILINE)
    docs = {}
    for i in range(1, len(parts) - 1, 2):
        found = re.match(r"### `?(\w+)", parts[i])
        if found is None:
            continue
        docs[pages.norm(found.group(1))] = parts[i + 1].split("**More detail:**")[0].rstrip()
    lines, covered = [], set()
    for name, args, outs in parse_functions():
        covered.add(pages.norm(name))
        lines += [f"### `{pascal(name)}`", "", f"`{signature(name, args, outs)}`", ""]
        doc = docs.get(pages.norm(name))
        if doc is None:
            lines += [("**Inputs and result:** as in the C library. Angles are radians. "
                       "Times are Julian days, and the name of the argument gives the scale."),
                      ""]
        else:
            lines += [doc.strip(), ""]
    for pname, *_rest in PROPAGATE:
        lines += [f"### `{pascal(pname)}Propagate`", "",
                  (f"Calls `rm_sky_{pname}_propagate` with spans of values and standard "
                   f"deviations and an optional correlation matrix. "
                   f"`{pascal(pname)}` with `Measured` arguments calls it."), ""]
    for name, text in (("error_kind", "Gives the kind of error for a diagnostic code."),
                       ("error_kind_name", "Gives the name of an error kind."),
                       ("version", "Gives the version text of the C library.")):
        covered.add(pages.norm(name))
        lines += [f"### `{pascal(name)}`", "", text, ""]
    funcs = pages.root_functions((ROOT / "src/lib.rs").read_text())
    return "\n".join(lines), [f for f in funcs if pages.norm(f) not in covered]


def build_readme() -> str:
    """Return the text of csharp/README.md."""
    pages = load_pages()
    template = (ROOT / "csharp/README.template.md").read_text()
    sections, missing = function_sections()
    note = "Not in this language: " + (", ".join(missing) if missing else "none") + "."
    text = template.replace("{{LANGUAGES}}", pages.LANGUAGES).replace("{{FOOTER}}", pages.FOOTER)
    return text.replace("{{FUNCTIONS}}", sections).replace("{{NOTIN}}", note)


def main() -> None:
    """Write or check the generated files."""
    targets = {ROOT / "csharp/src/Sky.g.cs": build_source(),
               ROOT / "csharp/README.md": build_readme()}
    for path, text in targets.items():
        if "--check" in sys.argv:
            if not path.exists() or path.read_text() != text:
                sys.exit(f"{path.name} differs from csharp/generate.py output")
        else:
            path.write_text(text)


main()
