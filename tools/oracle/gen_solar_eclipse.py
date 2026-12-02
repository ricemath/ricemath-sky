"""Generate solar eclipse references offline with mpmath and numpy float64."""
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
    """Evaluate axis distance in Earth radii, axis-to-sphere data, and the penumbral reach."""
    m, s, q = fm.moon(t), fm.sun(t), fm.math
    rs = s["distance"] * q.mpf("149597870.7")
    sv = [rs * q.cos(s["apparent_longitude"]), rs * q.sin(s["apparent_longitude"]), 0 * rs]
    cb = q.cos(m["latitude"])
    mv = [m["distance"] * cb * q.cos(m["apparent_longitude"]),
          m["distance"] * cb * q.sin(m["apparent_longitude"]),
          m["distance"] * q.sin(m["latitude"])]
    w = [mv[i] - sv[i] for i in range(3)]
    length = q.sqrt(sum(c * c for c in w))
    d = [c / length for c in w]
    along = sum(mv[i] * d[i] for i in range(3))
    p = [mv[i] - along * d[i] for i in range(3)]
    perp = q.sqrt(sum(c * c for c in p))
    re, rsun, rmoon = q.mpf("6378.14"), q.mpf("695700"), q.mpf("1737.4")
    behind = -along
    reach = rmoon + behind * (rsun + rmoon) / length
    return perp / re, perp, behind, length, reach, re, rsun, rmoon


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
    """Replay eight new Moons and the finite-difference minimum search."""
    cursor = new = start
    for _ in range(8):
        for _ in range(4):
            kind, new = quarter(cursor, fm)
            cursor = new + fm.math.mpf("1e-7")
            if kind == 0:
                break
        a, b = new - fm.math.mpf("0.25"), new + fm.math.mpf("0.25")

        def difference(t: Scalar) -> Scalar:
            return geometry(t + 2**-7, fm)[0] - geometry(t - 2**-7, fm)[0]

        assert difference(a) < 0 < difference(b)
        while b - a > 2**-30:
            mid = (a + b) / 2
            a, b = (mid, b) if difference(mid) < 0 else (a, mid)
        t = (a + b) / 2
        dist, perp, behind, length, reach, re, rsun, rmoon = geometry(t, fm)
        if t > start and perp < re + reach:
            if perp >= re:
                return 0, t, dist
            near = behind - fm.math.sqrt(re * re - perp * perp)
            return (2 if rmoon * (near + length) > rsun * near else 1), t, dist
    msg = "no eclipse among eight new Moons"
    raise ValueError(msg)


def main() -> None:
    """Write 25 eclipse starts and invalid-input rows."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    oracle, mirror = BACKENDS
    rows = []
    starts = [2433282.5 + 36525 * i / 24 for i in range(25)]
    for start in starts:
        o, x = eclipse(mp.mpf(start), oracle), eclipse(np.float64(start), mirror)
        for field, ov, xv, tol in zip(
            ("kind", "jd_tt", "axis_distance"), o, x, ("0", "1e-8", "1e-9"), strict=True):
            rows.append(["next_solar_eclipse", field, repr(start), *(["-"] * 6), "-",
                         repr(float(ov)), mp.nstr(ov, 35), tol, "-", repr(float(xv))])
    invalid = [float("nan"), float("inf"), float("-inf"), LOW - 1.0, HIGH + 1.0, float(HIGH)]
    rows += [["next_solar_eclipse", "-", repr(t), *(["-"] * 6), "InvalidInput:jd_tt",
              "-", "-", "0", "-", "-"] for t in invalid]
    header = [(f"# generator: tools/oracle/gen_solar_eclipse.py 1.0; "
               f"python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; date {date}; precision 40 digits"),
              "# O: mpmath; X: numpy float64 mirror of formulas.py, same search steps",
              "# tol: time 1e-8 day; axis distance 1e-9 Earth radii; kind exact",
              "# |y-o| <= tol; |y-x| <= tol + |x-o|; kind 0 partial, 1 annular, 2 total",
              "\t".join(["function", "variant", *[f"a{i}" for i in range(1, 8)],
                         "error", "o", "o_dec", "tol", "period", "x"])]
    (ROOT / "tests/data/solar_eclipse.tsv").write_text(
        "\n".join(header + ["\t".join(row) for row in rows]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
