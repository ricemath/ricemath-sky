"""Generate local solar eclipse references offline with mpmath and numpy float64.

The Sun, Moon, sidereal time and observer come from formulas.py. The topocentric vectors are
formed in the ecliptic frame (the observer is rotated into it); the crate forms them in the
equatorial frame. Run: python3 tools/oracle/gen_local_solar_eclipse.py --date YYYY-MM-DD
"""
from __future__ import annotations

import argparse
import importlib
import importlib.util
import pathlib
import platform
from types import SimpleNamespace
from typing import TYPE_CHECKING, Any, TypeAlias

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable

mp = importlib.import_module("mpmath")
# The arithmetic backend supplies either arbitrary-precision mpf or numpy float64.
Scalar: TypeAlias = Any

ROOT = pathlib.Path(__file__).resolve().parents[2]


def backend(*, floating: bool) -> SimpleNamespace:
    """Load formulas.py with mpmath or with numpy float64 arithmetic."""
    spec = importlib.util.spec_from_file_location(
        "formulas", pathlib.Path(__file__).with_name("formulas.py"))
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    names = vars(module)
    q = mp
    if floating:
        for key, value in names.copy().items():
            if isinstance(value, mp.mpf):
                names[key] = np.float64(value)
        q = SimpleNamespace(mpf=np.float64, pi=np.pi, fmod=np.fmod, sin=np.sin,
            cos=np.cos, asin=np.arcsin, atan2=np.arctan2, sqrt=np.sqrt, hypot=np.hypot,
            fsum=np.sum, floor=np.floor)
        names["mp"] = q
    return SimpleNamespace(math=q, names=names)


def look(t: Scalar, place: tuple, fm: SimpleNamespace) -> tuple:
    """Return separation, Sun and Moon semidiameters and Sun altitude (radians)."""
    delta_t, lat, lon, height = place
    q, n = fm.math, fm.names
    m, s = n["moon_o"](t), n["sun_o"](t)
    eps = q.pi / 180 * (n["mean_obliquity_deg"](t) + n["nutation_deg"](t)[1])
    lst = n["gast_rad"](t - delta_t / 86400, t) + lon
    rho_sin, rho_cos = n["observer_o"](lat, height)
    radius = q.mpf("6378.14")

    def to_ecliptic(v: list) -> list:
        return [v[0], v[1] * q.cos(eps) + v[2] * q.sin(eps),
                v[2] * q.cos(eps) - v[1] * q.sin(eps)]

    obs = to_ecliptic([radius * rho_cos * q.cos(lst), radius * rho_cos * q.sin(lst),
                       radius * rho_sin])
    zen = to_ecliptic([q.cos(lat) * q.cos(lst), q.cos(lat) * q.sin(lst), q.sin(lat)])
    r = s["distance"] * q.mpf("149597870.7")
    sun = [r * q.cos(s["apparent_longitude"]) - obs[0],
           r * q.sin(s["apparent_longitude"]) - obs[1], -obs[2]]
    cb = q.cos(m["latitude"])
    moon = [m["distance"] * cb * q.cos(m["apparent_longitude"]) - obs[0],
            m["distance"] * cb * q.sin(m["apparent_longitude"]) - obs[1],
            m["distance"] * q.sin(m["latitude"]) - obs[2]]

    def norm(v: list) -> Scalar:
        return q.sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2])

    def dot(a: list, b: list) -> Scalar:
        return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]

    cross = [sun[1] * moon[2] - sun[2] * moon[1], sun[2] * moon[0] - sun[0] * moon[2],
             sun[0] * moon[1] - sun[1] * moon[0]]
    sep = q.atan2(norm(cross), dot(sun, moon))
    ss = q.asin(q.mpf("695700") / norm(sun))
    sm = q.asin(q.mpf("1737.4") / norm(moon))
    return sep, ss, sm, q.asin(dot(sun, zen) / norm(sun))


def bisect(f: Callable, a: Scalar, b: Scalar) -> Scalar:
    """Return the root of f between a and b, to 2**-30 day (above the float64 spacing)."""
    low = f(a) < 0
    while abs(b - a) > 2**-30:
        mid = (a + b) / 2
        a, b = (mid, b) if (f(mid) < 0) == low else (a, mid)
    return (a + b) / 2


def circumstances(start: Scalar, place: tuple, fm: SimpleNamespace) -> dict:
    """Find the least separation near start and the contacts around it."""
    def sep2(t: Scalar) -> Scalar:
        return look(t, place, fm)[0] ** 2

    step = fm.math.mpf(1) / 96
    best = min(range(-24, 25), key=lambda i: sep2(start + i * step))
    h = fm.math.mpf(2) ** -16
    top = bisect(lambda t: sep2(t + h) - sep2(t - h),
                 start + (best - 1) * step, start + (best + 1) * step)
    sep, ss, sm, alt = look(top, place, fm)
    if sep >= ss + sm:
        return {"kind": 0}

    def contact(sign: int, inner: bool) -> tuple:
        def gap(t: Scalar) -> Scalar:
            d, a, b, _ = look(t, place, fm)
            return d - (abs(b - a) if inner else a + b)

        t = bisect(gap, top, top + sign * fm.math.mpf("0.25"))
        return t, look(t, place, fm)[3]

    central = sep < abs(sm - ss)
    out = {"kind": (3 if sm > ss else 2) if central else 1, "max": top, "max_alt": alt,
           "magnitude": (ss + sm - sep) / (2 * ss), "ratio": sm / ss}
    out["c1"], out["c1_alt"] = contact(-1, inner=False)
    out["c4"], out["c4_alt"] = contact(1, inner=False)
    if central:
        out["c2"], out["c2_alt"] = contact(-1, inner=True)
        out["c3"], out["c3_alt"] = contact(1, inner=True)
    return out


# start (TT Julian day near a new Moon), latitude, longitude (degrees), height (m).
CASES = [
    ("2460409.26", "32.78", "-96.80", "150"),
    ("2460409.26", "40.71", "-74.01", "10"),
    ("2460409.26", "28.61", "77.21", "200"),
    ("2460232.25", "29.42", "-98.49", "200"),
    ("2457987.27", "36.16", "-86.78", "180"),
    ("2457987.27", "51.48", "0.0", "40"),
    ("2460424.0", "32.78", "-96.80", "150"),
]


def main() -> None:
    """Write the reference rows."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    oracle, mirror = backend(floating=False), backend(floating=True)
    rows = []
    for case in CASES:
        pair = []
        for fm in (oracle, mirror):
            q = fm.math
            start, lat, lon, height = (q.mpf(v) for v in case)
            place = (q.mpf(69), lat * q.pi / 180, lon * q.pi / 180, height)
            pair.append((circumstances(start, place, fm), place))
        (o, place), (x, _) = pair
        assert o.keys() == x.keys()
        args = [case[0], "69", repr(float(place[1])), repr(float(place[2])), case[3]]
        for field, value in o.items():
            tol = "0" if field == "kind" else "1e-6" if field == "max" or "alt" in field else (
                "1e-7" if field.startswith("c") else "1e-8")
            rows.append(["local_solar_eclipse", field, *args, repr(float(value)),
                         mp.nstr(mp.mpf(value), 30), tol, repr(float(x[field]))])
    header = [(f"# generator: tools/oracle/gen_local_solar_eclipse.py 1.0; "
               f"python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; date {date}; precision 40 digits"),
              "# O: mpmath, ecliptic-frame vectors; X: the same in numpy float64",
              "# |y-o| <= tol; |y-x| <= tol + |x-o|; kind 0 none, 1 partial, 2 annular, 3 total",
              "\t".join(["function", "variant", "jd_tt", "delta_t", "latitude", "longitude",
                         "height_m", "o", "o_dec", "tol", "x"])]
    (ROOT / "tests/data/local_solar_eclipse.tsv").write_text(
        "\n".join(header + ["\t".join(row) for row in rows]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
