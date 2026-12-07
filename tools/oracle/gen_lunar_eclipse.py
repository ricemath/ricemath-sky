"""Generate lunar eclipse references offline with mpmath and numpy float64."""
from __future__ import annotations

import argparse
import importlib
import importlib.util
import pathlib
import platform
from types import SimpleNamespace
from typing import Any, TypeAlias

import numpy as np

mp = importlib.import_module("mpmath")
# The arithmetic backend supplies either arbitrary-precision mpf or numpy float64.
Scalar: TypeAlias = Any

ROOT = pathlib.Path(__file__).resolve().parents[2]
LOW, HIGH = 2451545 - 365250, 2451545 + 365250


BACKENDS = []
for floating in (False, True):
    spec = importlib.util.spec_from_file_location(
        "formulas", pathlib.Path(__file__).with_name("formulas.py"))
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    namespace = vars(module)
    q = mp
    if floating:
        for key, value in namespace.copy().items():
            if isinstance(value, mp.mpf):
                namespace[key] = np.float64(value)
        q = SimpleNamespace(mpf=np.float64, pi=np.pi, fmod=np.fmod, sin=np.sin,
            cos=np.cos, asin=np.arcsin, atan2=np.arctan2, sqrt=np.sqrt, hypot=np.hypot,
            fsum=np.sum)
        namespace["mp"] = q
    BACKENDS.append(SimpleNamespace(moon=namespace["moon_o"], sun=namespace["sun_o"], math=q,
        elongation_q=namespace["elongation_q"], wrap_pi=namespace["wrap_pi"]))


def geometry(t: Scalar, fm: SimpleNamespace) -> tuple:
    """Evaluate separation, disk radius, and enlarged shadow radii."""
    m, s, q = fm.moon(t), fm.sun(t), fm.math
    d = m["apparent_longitude"] - s["apparent_longitude"] - q.pi
    sep = q.atan2(q.hypot(q.cos(m["latitude"]) * q.sin(d), q.sin(m["latitude"])),
                 q.cos(m["latitude"]) * q.cos(d))
    par = m["parallax"] + q.asin(q.mpf("6378.14") / (s["distance"] * q.mpf("149597870.7")))
    sd = q.mpf("959.63") * q.pi / (180 * 3600 * s["distance"])
    return (sep, q.asin(q.mpf("1737.4") / m["distance"]),
            q.mpf("1.02") * (par - sd), q.mpf("1.02") * (par + sd))


def quarter(start: Scalar, fm: SimpleNamespace) -> tuple[int, Scalar]:
    """Replay principal-phase day steps and bisection in the selected precision."""
    pi = fm.math.pi

    k = int(fm.elongation_q(start) // (pi / 2)) + 1
    target = k * pi / 2

    def residual(t: Scalar) -> Scalar:
        return fm.wrap_pi(fm.elongation_q(t) - target)

    a = start
    for _ in range(10):
        b = a + 1
        if residual(a) < 0 <= residual(b):
            while b - a > 2**-30:
                mid = (a + b) / 2
                a, b = (mid, b) if residual(mid) < 0 else (a, mid)
            return k % 4, (a + b) / 2
        a = b
    msg = "no lunar quarter bracketed"
    raise ValueError(msg)


def eclipse(start: Scalar, fm: SimpleNamespace) -> tuple:
    """Replay eight full Moons and the finite-difference minimum search."""
    cursor = full = start
    for _ in range(8):
        for _ in range(4):
            kind, full = quarter(cursor, fm)
            cursor = full + fm.math.mpf("1e-7")
            if kind == 2:
                break
        a, b = full - fm.math.mpf("0.25"), full + fm.math.mpf("0.25")

        def difference(t: Scalar) -> Scalar:
            return geometry(t + 2**-7, fm)[0] - geometry(t - 2**-7, fm)[0]

        assert difference(a) < 0 < difference(b)
        while b - a > 2**-30:
            mid = (a + b) / 2
            a, b = (mid, b) if difference(mid) < 0 else (a, mid)
        t = (a + b) / 2
        sep, r, u, p = geometry(t, fm)
        if t > start and sep < p + r:
            kind = 2 if sep <= u - r else int(sep < u + r)
            return kind, t, sep, (u + r - sep) / (2*r), (p + r - sep) / (2*r)
    msg = "no eclipse among eight full Moons"
    raise ValueError(msg)


def main() -> None:
    """Write thirty eclipse starts, ten shadow epochs, and invalid-input rows."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    oracle, mirror = BACKENDS
    rows = []

    starts = [LOW + 1 + (HIGH - LOW - 250) * i / 29 for i in range(30)]
    for start in starts:
        o, x = eclipse(mp.mpf(start), oracle), eclipse(np.float64(start), mirror)
        for field, ov, xv, tol in zip(
            ("kind", "jd_tt", "separation", "umbral_magnitude", "penumbral_magnitude"),
            o, x, ("0", "1e-8", "1e-10", "1e-8", "1e-8"), strict=True):
            rows.append(["next_lunar_eclipse", field, repr(start), *(["-"] * 6), "-",
                         repr(float(ov)), mp.nstr(ov, 35), tol, "-", repr(float(xv))])
    for i in range(10):
        start = LOW + (HIGH - LOW) * i / 9
        o, x = geometry(mp.mpf(start), oracle), geometry(np.float64(start), mirror)
        for field, ov, xv in zip(("umbra", "penumbra"), o[2:], x[2:], strict=True):
            rows.append(["lunar_shadow_radii", field, repr(start), *(["-"] * 6), "-",
                         repr(float(ov)), mp.nstr(ov, 35), "1e-10", "-", repr(float(xv))])
    for function in ("lunar_shadow_radii", "next_lunar_eclipse"):
        invalid = [float("nan"), float("inf"), float("-inf"), LOW - 1.0, HIGH + 1.0]
        if function == "next_lunar_eclipse":
            invalid += [float(HIGH), HIGH - 0.001]
        rows += [[function, "-", repr(t), *(["-"]*6), "InvalidInput:jd_tt",
                  "-", "-", "0", "-", "-"] for t in invalid]
    header = [(f"# generator: tools/oracle/gen_lunar_eclipse.py 1.0; "
               f"python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; date {date}; precision 40 digits"),
              "# O: mpmath; X: numpy float64 mirror of formulas.py, same search steps",
              "# tol: time 1e-8 day; angles 1e-10 rad; magnitudes 1e-8; kind exact",
              "# |y-o| <= tol; |y-x| <= tol + |x-o|; kind 0 penumbral, 1 partial, 2 total",
              "\t".join(["function", "variant", *[f"a{i}" for i in range(1, 8)],
                         "error", "o", "o_dec", "tol", "period", "x"])]
    (ROOT / "tests/data/lunar_eclipse.tsv").write_text(
        "\n".join(header + ["\t".join(row) for row in rows]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
