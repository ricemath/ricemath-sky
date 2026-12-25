"""Writes the Fortran forms with an uncertainty from capi/src/uncertain.rs.

Run: python3 -I tools/fortran/gen_measured.py
It rewrites the text between the GENERATED markers in fortran/src/ricemath_sky.f90 and
fortran/src/ricemath_sky_u.f90, and writes fortran/test/test_measured_all.f90. A function with a
hand-written form (HAND) is left out. A function with no plain Fortran form is left out and printed.
"""

import pathlib
import re
from collections.abc import Iterator

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
SRC = (ROOT / "capi/src/uncertain.rs").read_text()
MAIN = ROOT / "fortran/src/ricemath_sky.f90"
UMOD = ROOT / "fortran/src/ricemath_sky_u.f90"
TEST = ROOT / "fortran/test/test_measured_all.f90"
HAND = {
    "julian_day",
    "delta_t",
    "sun_position",
    "moon_illumination",
    "illuminated_fraction",
    "angular_separation",
}
PAT = re.compile(
    r'^propagate! \{ "[^"]*", rm_sky_(\w+?)_propagate, \w+,\n'
    r"\[([^\]]*)\], \[([^\]]*)\], (\d+), (\d+),",
    re.MULTILINE,
)
BEGIN = "! BEGIN GENERATED MEASURED (tools/fortran/gen_measured.py)"
END = "! END GENERATED MEASURED"
SAMPLE = {
    "jd_tt": "2451545.0", "jd_ut1": "2451545.0", "delta_t": "64.0", "latitude": "0.7",
    "longitude": "1.0", "height_m": "100.0", "right_ascension": "1.0", "declination": "0.3",
    "obliquity": "0.409", "hour_angle": "0.5", "azimuth": "1.0", "altitude": "0.5",
    "pressure_hpa": "1010.0", "temperature_c": "10.0", "distance_km": "384400.0",
    "local_sidereal_time": "1.0", "seconds": "1.0e9", "jd": "2451545.0",
    "jd_tt_from": "2451545.0", "jd_tt_to": "2455197.0", "sun_right_ascension": "1.0",
    "sun_declination": "0.1", "moon_right_ascension": "1.2", "moon_declination": "0.2",
    "epoch_jd_tt": "2451545.0", "mean_anomaly": "0.5", "mean_motion": "0.01",
    "semi_major_axis": "1.5", "eccentricity": "0.1", "elongation": "2.0",
    "sun_distance_km": "1.5e8", "moon_distance_km": "384400.0",
}


def split(text: str) -> list[str]:
    """Return the non-empty comma separated items of text."""
    return [i.strip() for i in text.split(",") if i.strip()]


def wrap(head: str, items: list[str], tail: str, indent: str) -> str:
    """Return head + items + tail in lines of at most 100 characters."""
    lines, cur = [], head
    for k, item in enumerate(items):
        piece = item + (", " if k < len(items) - 1 else "")
        if len(cur) + len(piece) > 98:
            lines.append(cur + "&")
            cur = indent + "  " + piece
        else:
            cur += piece
    lines.append(cur + tail)
    return "\n".join(lines)


def entries(plain_names: set[str]) -> Iterator[tuple]:
    """Yield (name, pre, args, n, m) for the functions to write."""
    skipped = []
    for mt in PAT.finditer(SRC):
        name = mt[1]
        if name in HAND:
            continue
        if name not in plain_names:
            skipped.append(name)
            continue
        yield name, split(mt[2]), [a.strip(chr(34)) for a in split(mt[3])], int(mt[4]), int(mt[5])
    if skipped:
        print("no plain Fortran form:", ", ".join(skipped))


def c_interface(name: str, pre: list[str]) -> str:
    """Return the interface of the C function."""
    dummies = [p.split(":")[0].strip() for p in pre]
    head = [
        "value",
        "std_dev",
        "corr",
        "out_value",
        "out_std_dev",
        "out_note",
        "out_grad",
        "detail",
    ]
    out = [wrap(f"    function c_{name}_propagate(", dummies + head, ") &", "    ")]
    out.extend((f'      bind(C, name="rm_sky_{name}_propagate") result(code)', "      import"))
    out.extend(f"      integer(c_int32_t), value :: {d}" for d in dummies)
    out += [
        "      real(c_double), intent(in) :: value(*)",
        "      real(c_double), intent(in) :: std_dev(*)",
        "      type(c_ptr), value :: corr",
        "      real(c_double), intent(out) :: out_value(*)",
        "      real(c_double), intent(out) :: out_std_dev(*)",
        "      integer(c_int32_t), intent(out) :: out_note(*)",
        "      real(c_double), intent(out) :: out_grad(*)",
        "      type(c_error_detail), intent(inout) :: detail",
        "      integer(c_int32_t) :: code",
        f"    end function c_{name}_propagate",
    ]
    return "\n".join(out)


def wrapper(name: str, pre: list[str], args: list[str], n: int, m: int) -> str:
    """Return the Fortran subroutine of one function."""
    pnames = [p.split(":")[0].strip() for p in pre]
    out = [wrap(f"  subroutine sky_{name}_m(", [*pnames, *args, "out", "err", "corr"], ")", "  ")]
    out += [f"    integer(c_int32_t), intent(in) :: {p}" for p in pnames]
    out += [f"    type(measured), intent(in) :: {a}" for a in args]
    dim = "" if m == 1 else f"({m})"
    out += [
        f"    type(sky_measured_result), intent(out) :: out{dim}",
        "    type(sky_error), intent(out) :: err",
        "    real(c_double), intent(in), optional :: corr(:, :)",
        f"    character(len=24) :: names({n})",
        f"    real(c_double) :: v({n}), u({n}), ov({m}), os({m}), grad({m * n}), cbuf({n * n})",
        f"    integer(c_int32_t) :: onote({m}), code",
        "    type(c_ptr) :: cp",
        "    type(c_error_detail) :: detail",
        f"    type(sky_measured_result) :: tmp({m})",
        wrap("    names = [character(len=24) :: ", [f'"{a}"' for a in args], "]", "    "),
        wrap("    v = [", [f"{a}%value" for a in args], "]", "    "),
        wrap("    u = [", [f"{a}%std_dev" for a in args], "]", "    "),
        f"    call sky_u_corr({n}, corr, cbuf, cp)",
        "    detail%code = 0",
        wrap(
            f"    code = c_{name}_propagate(",
            [*pnames, "v", "u", "cp", "ov", "os", "onote", "grad", "detail"],
            ")",
            "    ",
        ),
        "    call fill_error(code, detail, err)",
        "    if (code /= 0) return",
        f"    call sky_u_fill({n}, {m}, names, ov, os, onote, grad, tmp)",
        "    out = tmp(1)" if m == 1 else "    out = tmp",
        f"  end subroutine sky_{name}_m",
    ]
    return "\n".join(out)


def splice(path: pathlib.Path, text: str, anchor: str) -> None:
    """Put text between the markers in path; the first run puts them before anchor."""
    body = path.read_text()
    block = f"{BEGIN}\n{text}\n{END}\n"
    if BEGIN in body:
        a = body.index(BEGIN)
        b = body.index(END, a) + len(END) + 1
        body = body[:a] + block + body[b:]
    else:
        k = body.rindex(anchor)
        body = body[:k] + block + "\n" + body[k:]
    path.write_text(body)


def test_text(items: list[tuple]) -> str:
    """Return the Fortran test program."""
    calls = []
    for name, pre, args, _n, m in items:
        pv = [("0_c_int32_t" if p.startswith("apsis") else "1_c_int32_t") for p in pre]
        good = pv + [f"measured({SAMPLE[a]}_c_double, 1.0e-6_c_double)" for a in args]
        bad = pv + [f"measured({SAMPLE[a]}_c_double, -1.0_c_double)" for a in args]
        zero = pv + [f"measured({SAMPLE[a]}_c_double, 0.0_c_double)" for a in args]
        out = "r1" if m == 1 else "rn"
        first = out if m == 1 else "rn(1)"
        calls.extend(
            (
                f"    ! {name}",
                wrap(f"    call sky_{name}(", [*good, out, "err"], ")", "    "),
            )
        )
        calls.extend(
            (
                (
                    f"    call check(err%code == 0 .and. {first}%value == {first}%value, "
                    f"'{name} status')"
                ),
                wrap(f"    call sky_{name}(", [*zero, out, "err"], ")", "    "),
                (
                    f"    call check(err%code == 0 .and. {first}%std_dev == 0.0_c_double, "
                    f"'{name} exact input')"
                ),
                wrap(f"    call sky_{name}(", [*bad, out, "err"], ")", "    "),
                f"    call check(err%code /= 0, '{name} negative std_dev is an error')",
            )
        )
    return (
        "! Generated by python3 -I tools/fortran/gen_measured.py. Do not edit by hand.\n"
        "! Each generated measured form: a good call, an exact input, one invalid input.\n"
        "program test_measured_all\n  use, intrinsic :: iso_c_binding\n  use ricemath_sky\n"
        "  implicit none\n  integer :: failures = 0\n  type(sky_measured_result) :: r1, rn(8)\n"
        "  type(sky_error) :: err\n\n"
        + "\n".join(calls)
        + "\n  if (failures /= 0) then\n    print '(a,i0,a)', 'FAILED: ', failures, ' check(s)'\n"
        "    stop 1\n  end if\n  print '(a,i0,a)', 'measured_all: ', "
        + str(len(items))
        + ", ' forms checked'\n\ncontains\n\n"
        "  subroutine check(ok, what)\n    logical, intent(in) :: ok\n"
        "    character(len=*), intent(in) :: what\n"
        "    if (.not. ok) then\n      failures = failures + 1\n"
        "      print '(2a)', 'check failed: ', what\n"
        "    end if\n  end subroutine check\n\nend program test_measured_all\n"
    )


def main() -> None:
    """Write all generated text."""
    main_text = MAIN.read_text()
    plain = set(re.findall(r"^  subroutine sky_(\w+)\(", main_text, re.MULTILINE))
    items = list(entries(plain))
    generics = "\n".join(
        f"  interface sky_{i[0]}\n    module procedure sky_{i[0]}\n"
        f"    module procedure sky_{i[0]}_m\n"
        f"  end interface sky_{i[0]}\n"
        for i in items
    )
    wrappers = "\n\n".join(wrapper(*i) for i in items)
    ifaces = "\n".join(c_interface(i[0], i[1]) for i in items)
    publics = "\n".join(f"  public :: c_{i[0]}_propagate" for i in items)
    splice(MAIN, generics, "contains\n")
    # wrappers go before "end module"; markers differ, so use a second pair
    body = MAIN.read_text()
    wb, we = BEGIN.replace("MEASURED", "MEASURED BODY"), END.replace("MEASURED", "MEASURED BODY")
    block = f"{wb}\n{wrappers}\n{we}\n"
    if wb in body:
        a = body.index(wb)
        b = body.index(we, a) + len(we) + 1
        body = body[:a] + block + body[b:]
    else:
        k = body.rindex("end module ricemath_sky")
        body = body[:k] + block + "\n" + body[k:]
    MAIN.write_text(body)
    ub = UMOD.read_text()
    parts = (
        ("PUBLIC", publics, "\n  integer, parameter :: SKY_NOTE_NONE"),
        ("IFACE", ifaces, "  end interface\n"),
    )
    for tag, text, anchor in parts:
        b0, e0 = f"{BEGIN} {tag}", f"{END} {tag}"
        block = f"{b0}\n{text}\n{e0}\n"
        if b0 in ub:
            a = ub.index(b0)
            z = ub.index(e0, a) + len(e0) + 1
            ub = ub[:a] + block + ub[z:]
        else:
            k = ub.index(anchor) if tag == "PUBLIC" else ub.rindex(anchor)
            ub = ub[:k] + block + ub[k:]
    UMOD.write_text(ub)
    TEST.write_text(test_text(items))
    print(len(items), "forms")


main()
