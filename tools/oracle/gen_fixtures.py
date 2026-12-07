"""The fixture generator of ricemath-sky (run from the repository root).

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv and tests/fixtures/MANIFEST. Each row holds the inputs, the
route O value (mpmath at 40 digits, rounded to the nearest float64), the absolute tolerance
`tol` that the crate must meet, the period of the value (`tau`: compare modulo 2 pi) and the
route X value (numpy float64 of the textbook form, or `-`). The generator stops when route O
and route S differ by more than the bound of the function, when route X is far from route O,
or when a row cannot be computed. The rules of each bound are in the header of the file.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import math
import pathlib
import random
import sys
import time
from itertools import pairwise, product
from typing import TYPE_CHECKING, NoReturn

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType


class SeededRandom(random.Random):
    """The fixed-seed Mersenne Twister of the sample draws (no security use)."""


def load_formulas() -> ModuleType:
    """Load tools/oracle/formulas.py (the oracle) by its path."""
    path = pathlib.Path(__file__).resolve().parent / "formulas.py"
    spec = importlib.util.spec_from_file_location("formulas", path)
    if spec is None or spec.loader is None:
        sys.exit("gen_fixtures: cannot load formulas.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


fm = load_formulas()
mp = fm.mp

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
FIX = ROOT / "tests" / "fixtures"
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/gen_fixtures.py"]
EPS = 2.0**-52
DEG = math.pi / 180
J2000 = 2451545.0
JD_SPAN = 365250.0
COLUMNS = [
    "function",
    "variant",
    "a1",
    "a2",
    "a3",
    "a4",
    "a5",
    "a6",
    "a7",
    "error",
    "o",
    "o_dec",
    "tol",
    "period",
    "x",
]
ROWS: list[list[str]] = []
STATS: dict[str, float] = {}
DENSITY = [1]


def dense_grid(points: list) -> list:
    """Keep the original input grid, then insert points along its adjacent segments.

    A multidimensional grid is a list of complete argument tuples, so density scales
    its row count linearly rather than raising the density to the number of axes.
    No random draws are added: every later seeded sample stays in the grid.
    """
    if DENSITY[0] == 1 or len(points) < 2:
        return points
    result = points.copy()
    segments = len(points) - 1
    extra = len(points) * (DENSITY[0] - 1)
    for i, (left, right) in enumerate(pairwise(points)):
        count = extra // segments + (i < extra % segments)
        for j in range(1, count + 1):
            fraction = j / (count + 1)
            if isinstance(left, tuple):
                point = tuple(a + (b - a) * fraction for a, b in zip(left, right, strict=True))
            else:
                point = left + (right - left) * fraction
            result.append(point)
    return result


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    """Validate density and destination before computing or writing any fixtures."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--density", type=int, default=1)
    ap.add_argument("--out", type=pathlib.Path)
    args = ap.parse_args(argv)
    if args.density < 1:
        ap.error("--density must be a positive integer")
    if args.density > 1 and args.out is None:
        ap.error("--out is required when --density > 1")
    if args.out is not None:
        destination = args.out.resolve()
        protected = FIX.resolve()
        if destination == protected or protected in destination.parents:
            ap.error("--out must be outside tests/fixtures")
    return args


def fail(msg: str) -> NoReturn:
    """Stop the generator."""
    sys.exit(f"gen_fixtures: {msg}")


def text(v: float | None) -> str:
    """Format a float64 as the shortest round-trip text, `-` for none."""
    if v is None:
        return "-"
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(float(v))


def mpf(v: float) -> mp.mpf:
    """Return the exact value of a float64 input."""
    return mp.mpf(float(v))


def add(fn: str, variant: str, args: list[float], **fields: object) -> None:
    """Append one row.

    Keyword fields: `o` (oracle value), `error`, `tol`, `period` and `x` (route X value).
    """
    unknown = set(fields) - {"o", "error", "tol", "period", "x"}
    if unknown:
        fail(f"{fn} {variant}: unknown field {sorted(unknown)}")
    o: mp.mpf | None = fields.get("o")
    error: str = fields.get("error", "-")
    tol: float = fields.get("tol", 0.0)
    period: str = fields.get("period", "-")
    x: float | None = fields.get("x")
    a = [text(v) for v in args] + ["-"] * (7 - len(args))
    if error != "-":
        ROWS.append([fn, variant, *a, error, "-", "-", "-", "-", "-"])
        return
    if o is None:
        fail(f"{fn} {variant} {args}: no value")
    of = float(o)
    if not math.isfinite(of):
        fail(f"{fn} {variant} {args}: oracle value not finite")
    if x is not None:
        d = abs(x - of)
        if period == "tau":
            d = min(d, abs(2 * math.pi - d))
        if d > 1e-6 * max(1.0, abs(of)):
            x = None
    ROWS.append([fn, variant, *a, "-", repr(of), mp.nstr(o, 30), text(tol), period, text(x)])


def agree(fn: str, o: mp.mpf, s: mp.mpf, bound: float, *, period: bool = False) -> None:
    """Stop when route O and route S differ by more than bound."""
    d = abs(o - s)
    if period:
        d = min(d, abs(2 * mp.pi - d))
    STATS[fn] = max(STATS.get(fn, 0.0), float(d))
    if d > bound:
        fail(f"{fn}: routes O and S differ by {mp.nstr(d, 5)} > {bound}")


def check_x(fn: str, x: float, o: mp.mpf, tol: float, *, period: bool = False) -> None:
    """Stop when a float64 mirror of the stated method misses a quarter of the tolerance."""
    d = abs(x - float(o))
    if period:
        d = min(d, abs(2 * math.pi - d))
    if d > tol / 4:
        fail(f"{fn}: the float64 mirror misses tol / 4: {d} > {tol / 4}")


# ---------------------------------------------------------------- time


def gen_julian_day(rng: random.Random) -> list[float]:
    """Generate the julian_day rows and return their Julian days."""
    dates = [
        (2000, 1, 1.5),
        (1858, 11, 17.0),
        (1582, 10, 15.0),
        (1582, 10, 4.75),
        (-4713, 11, 24.5),
        (-4713, 11, 24.0),
        (-9999, 1, 1.0),
        (9999, 12, 31.999),
        (2000, 2, 29.25),
        (1900, 2, 28.75),
        (2024, 2, 29.0),
        (1600, 3, 1.0),
        (-1, 12, 31.5),
        (0, 2, 29.5),
        (1, 1, 1.0),
        (2100, 3, 1.0),
        (1957, 10, 4.81),
        (2026, 12, 1.0000001),
    ]
    for _ in range(40):
        y = rng.randint(-9999, 9999)
        m = rng.randint(1, 12)
        d = rng.randint(1, fm.days_in_month(y, m)) + rng.random()
        dates.append((y, m, d))
    jds = []
    if DENSITY[0] > 1:
        days = [float(fm.julian_day_o(y, m, mpf(d))) for y, m, d in dates]
        dates += [fm.calendar_date_o(mpf(jd)) for jd in dense_grid(days)[len(days) :]]
    for y, m, d in dates:
        o = fm.julian_day_o(y, m, mpf(d))
        fm_s = fm.julian_day_s(y, m, mpf(d))
        agree("julian_day", o, fm_s, 1e-30)
        add("julian_day", "-", [y, m, d], o=o, tol=4 * EPS * abs(float(o)))
        jds.append(float(o))
    for args, name in [
        ((10000, 1, 1.0), "year"),
        ((-10000, 1, 1.0), "year"),
        ((2000, 0, 1.0), "month"),
        ((2000, 13, 1.0), "month"),
        ((2000, 1, 0.5), "day"),
        ((2001, 2, 29.0), "day"),
        ((2000, 4, 31.0), "day"),
        ((2000, 1, math.nan), "day"),
        ((2000, 1, math.inf), "day"),
        ((10000, 13, math.nan), "year"),
    ]:
        add("julian_day", "-", list(args), error=f"InvalidInput:{name}")
    return jds


def gen_calendar_date(rng: random.Random, jds: list[float]) -> None:
    """Generate the calendar_date rows."""
    lo = float(fm.julian_day_o(-9999, 1, mp.mpf(1)))
    hi = float(fm.julian_day_o(9999, 12, mp.mpf(31))) + 1
    jds += dense_grid(
        [lo, hi - 2**-20, -0.5, 0.0, 1e-9, 2451544.5, 2451545.0, 2299160.5, 2299160.4999999]
        + [rng.uniform(lo, hi) for _ in range(30)]
    )
    for jd in jds:
        oy, om, od = fm.calendar_date_o(mpf(jd))
        sy, sm, sd = fm.calendar_date_s(mpf(jd))
        if (oy, om) != (sy, sm):
            fail(f"calendar_date {jd}: routes O and S differ")
        agree("calendar_date", od, sd, 1e-30)
        add("calendar_date", "year", [jd], o=mp.mpf(oy), tol=0.0)
        add("calendar_date", "month", [jd], o=mp.mpf(om), tol=0.0)
        add("calendar_date", "day", [jd], o=od, tol=2 * EPS * max(abs(jd), 1.0))
    for bad in [math.nan, math.inf, lo - 1e-6, hi]:
        for v in ("year", "month", "day"):
            add("calendar_date", v, [bad], error="InvalidInput:jd")


def gen_delta_t() -> None:
    """Generate the delta_t, tt_from_ut1 and ut1_from_tt rows."""
    years = [
        1800.0,
        1850.0,
        1899.9,
        1900.0,
        1910.0,
        1919.999,
        1920.0,
        1930.5,
        1941.0,
        1950.0,
        1961.0,
        1975.0,
        1986.0,
        1995.0,
        2000.0,
        2005.0,
        2010.25,
        2025.0,
        2049.9,
        2050.0,
        2100.0,
        2149.99,
        2150.0,
        2200.0,
        -500.0,
        -9999.0,
        9999.0,
        1000.0,
    ]
    for y in dense_grid(years):
        o = fm.delta_t_o(mpf(y))
        agree("delta_t", o, fm.delta_t_s(mpf(y)), 1e-25)
        add("delta_t", "-", [y], o=o, tol=1e-12 * max(abs(float(o)), 100.0))
    for bad in [math.nan, math.inf, 10000.0, -10000.0]:
        add("delta_t", "-", [bad], error="InvalidInput:year")
    for jd, dt in dense_grid(
        [
            (2451545.0, 63.8),
            (2460000.5, 69.2),
            (0.0, 0.0),
            (-1e6, 1e5),
            (5e6, -1e3),
            (2415020.31352, 0.0),
        ]
    ):
        o = mpf(jd) + mpf(dt) / 86400
        add("tt_from_ut1", "-", [jd, dt], o=o, tol=2 * EPS * max(abs(float(o)), 1.0))
        o = mpf(jd) - mpf(dt) / 86400
        add("ut1_from_tt", "-", [jd, dt], o=o, tol=2 * EPS * max(abs(float(o)), 1.0))
    for args, name in [
        ((math.nan, 0.0), "jd"),
        ((math.inf, 0.0), "jd"),
        ((0.0, math.nan), "delta_t"),
        ((0.0, 1.5e6), "delta_t"),
    ]:
        add("tt_from_ut1", "-", list(args), error=f"InvalidInput:{name.replace('jd', 'jd_ut1')}")
        add("ut1_from_tt", "-", list(args), error=f"InvalidInput:{name.replace('jd', 'jd_tt')}")


def gen_time(rng: random.Random) -> None:
    """Generate julian_day, calendar_date, delta_t, tt_from_ut1, ut1_from_tt."""
    jds = gen_julian_day(rng)
    gen_calendar_date(rng, jds)
    gen_delta_t()


# ---------------------------------------------------------------- frames


def jd_grid(rng: random.Random, n: int) -> list[float]:
    """Dates over the accepted range: the ends, J2000.0, and random dates."""
    g = [
        J2000,
        J2000 - JD_SPAN,
        J2000 + JD_SPAN,
        2460000.5,
        2451623.8159,
        2415020.0,
        2488069.5,
        J2000 + 0.5,
    ]
    return dense_grid(
        g + [round(rng.uniform(J2000 - JD_SPAN, J2000 + JD_SPAN), 6) for _ in range(n)]
    )


def jd_errors(fn: str, name: str, variants: list[str], extra: list[float] | None = None) -> None:
    """Add the input error rows of a function of one date."""
    for bad in [math.nan, math.inf, J2000 - JD_SPAN - 1, J2000 + JD_SPAN + 1]:
        for v in variants:
            add(fn, v, [bad, *(extra or [])], error=f"InvalidInput:{name}")


def gen_coordinates() -> None:
    """Generate ecliptic, equatorial and horizontal coordinate rows."""
    half = math.pi / 2
    lons = [0.0, 30 * DEG, half, 179.9 * DEG, 270 * DEG, 2 * math.pi - 1e-9, -1.0, 7.5]
    lats = [-half, -89.99999 * DEG, -30 * DEG, 0.0, 10 * DEG, 89.9999999 * DEG, half]
    for lon, lat, obl in dense_grid(list(product(lons, lats, [0.40909280422232897, 0.0, -0.4]))):
        ra, dec = fm.ecl_to_eq_o(mpf(lon), mpf(lat), mpf(obl))
        sra, sdec = fm.ecl_to_eq_s(mpf(lon), mpf(lat), mpf(obl))
        agree("ecliptic_to_equatorial", dec, sdec, 1e-30)
        xr, xd = fm.x_ecl_to_eq(lon, lat, obl)
        cd = float(mp.cos(dec).real)
        if cd > 1e-12:
            agree("ecliptic_to_equatorial", ra, sra, 1e-25, period=True)
            tol = 1e-14 + 8 * EPS / cd
            add(
                "ecliptic_to_equatorial",
                "right_ascension",
                [lon, lat, obl],
                o=ra,
                tol=tol,
                period="tau",
                x=xr,
            )
        add("ecliptic_to_equatorial", "declination", [lon, lat, obl], o=dec, tol=1e-14, x=xd)
    for args, name in [
        ((math.nan, 0.0, 0.4), "longitude"),
        ((math.inf, 0.0, 0.4), "longitude"),
        ((0.0, 1.6, 0.4), "latitude"),
        ((0.0, math.nan, 0.4), "latitude"),
        ((0.0, 0.0, math.nan), "obliquity"),
        ((0.0, 0.0, 1.6), "obliquity"),
    ]:
        for v in ("right_ascension", "declination"):
            add("ecliptic_to_equatorial", v, list(args), error=f"InvalidInput:{name}")
    grid = product(
        [-math.pi, -2.0, -0.5, 0.0, 1e-9, 0.7, 2.5, 3.1, 6.0, 40.0],
        [-1.2, -0.3, 0.0, 0.4, half - 1e-9, half],
        [-1.1, 0.0, 0.6, 1.2, half],
    )
    for ha, dec, lat in dense_grid(list(grid)):
        az, alt = fm.eq_to_hor_o(mpf(ha), mpf(dec), mpf(lat))
        saz, salt = fm.eq_to_hor_s(mpf(ha), mpf(dec), mpf(lat))
        agree("equatorial_to_horizontal", alt, salt, 1e-30)
        xa, xh = fm.x_eq_to_hor(ha, dec, lat)
        ca = float(mp.cos(alt).real)
        if ca < 1e-6:
            continue
        agree("equatorial_to_horizontal", az, saz, 1e-25, period=True)
        add(
            "equatorial_to_horizontal",
            "azimuth",
            [ha, dec, lat],
            o=az,
            tol=1e-14 + 8 * EPS / ca,
            period="tau",
            x=xa,
        )
        add("equatorial_to_horizontal", "altitude", [ha, dec, lat], o=alt, tol=1e-14, x=xh)
    for args, name in [
        ((math.nan, 0.0, 0.4), "hour_angle"),
        ((math.inf, 0.0, 0.4), "hour_angle"),
        ((0.0, 1.6, 0.4), "declination"),
        ((0.0, math.nan, 0.4), "declination"),
        ((0.0, 0.0, math.nan), "latitude"),
        ((0.0, 0.0, -1.6), "latitude"),
    ]:
        for v in ("azimuth", "altitude"):
            add("equatorial_to_horizontal", v, list(args), error=f"InvalidInput:{name}")


def gen_frames(rng: random.Random) -> None:
    """Generate the frame functions of the seed, in fixture and random-sample order."""
    for jd in jd_grid(rng, 20):
        o = fm.rad(fm.mean_obliquity_deg(mpf(jd)))
        add("mean_obliquity", "-", [jd], o=o, tol=1e-14)
        dpsi, deps = fm.nutation_deg(mpf(jd))
        add("nutation", "longitude", [jd], o=fm.rad(dpsi), tol=1e-14)
        add("nutation", "obliquity", [jd], o=fm.rad(deps), tol=1e-14)
    jd_errors("mean_obliquity", "jd_tt", ["-"])
    jd_errors("nutation", "jd_tt", ["longitude", "obliquity"])

    gen_coordinates()
    half = math.pi / 2
    for jd in jd_grid(rng, 30):
        o = fm.gmst_s(mpf(jd))
        agree(
            "greenwich_mean_sidereal_time",
            o,
            fm.wrap_tau(fm.rad(fm.gmst_deg(mpf(jd)))),
            1e-30,
            period=True,
        )
        tol = 1e-13 + 4 * EPS * (abs(0.98564736629 * (jd - J2000)) + 1000) * DEG
        add("greenwich_mean_sidereal_time", "-", [jd], o=o, tol=tol, period="tau", x=fm.x_gmst(jd))
        jd_tt = jd + 69.0 / 86400 if jd + 69.0 / 86400 <= J2000 + JD_SPAN else jd - 69.0 / 86400
        o = fm.gast_rad(mpf(jd), mpf(jd_tt))
        add(
            "greenwich_apparent_sidereal_time", "-", [jd, jd_tt], o=o, tol=tol + 1e-14, period="tau"
        )
    jd_errors("greenwich_mean_sidereal_time", "jd_ut1", ["-"])
    jd_errors("greenwich_apparent_sidereal_time", "jd_ut1", ["-"], [J2000])
    for bad in [math.nan, J2000 + JD_SPAN + 1]:
        add("greenwich_apparent_sidereal_time", "-", [J2000, bad], error="InvalidInput:jd_tt")
    pairs = [
        (0.0, 0.0, 1e-10, 0.0),
        (1.0, 0.5, 1.0, 0.5 + 1e-12),
        (0.3, -0.2, 0.3 + math.pi, 0.2 - 1e-9),
        (0.0, half, 3.0, half - 1e-8),
        (2.0, 0.1, 2.5, -0.4),
        (6.2, 1.0, 0.1, -1.0),
        (1.0, 0.0, 1.0 + math.pi, 0.0),
        (0.5, 0.3, 4.0, 0.7),
        (5.0, -half, 1.0, half),
    ]
    pairs.extend(
        (
            rng.uniform(0, 2 * math.pi),
            rng.uniform(-half, half),
            rng.uniform(0, 2 * math.pi),
            rng.uniform(-half, half),
        )
        for _ in range(20)
    )
    for a in dense_grid(pairs):
        o = fm.separation_o(*[mpf(v) for v in a])
        agree("angular_separation", o, fm.separation_s(*[mpf(v) for v in a]), 1e-18)
        add(
            "angular_separation",
            "-",
            list(a),
            o=o,
            tol=1e-15 + 4 * EPS * float(o),
            x=fm.x_separation(*a),
        )
    for args, name in [
        ((math.nan, 0, 0, 0), "ra1"),
        ((0, 2.0, 0, 0), "dec1"),
        ((0, 0, math.inf, 0), "ra2"),
        ((0, 0, 0, math.nan), "dec2"),
    ]:
        add("angular_separation", "-", [float(v) for v in args], error=f"InvalidInput:{name}")


# ---------------------------------------------------------------- Sun and Moon


SUN_TOL = {
    "true_longitude": 1e-11,
    "apparent_longitude": 1e-11,
    "distance": 2e-13,
    "right_ascension": 1e-11,
    "declination": 1e-11,
}
MOON_TOL = {
    "longitude": 2e-10,
    "latitude": 1e-10,
    "distance": 1e-6,
    "parallax": 1e-14,
    "apparent_longitude": 2e-10,
    "right_ascension": 2e-10,
    "declination": 1e-10,
}
ANGLE = {"true_longitude", "apparent_longitude", "longitude", "right_ascension"}


def mirror_sun(jd: float) -> dict[str, float]:
    """Mirror in float64 the stated Sun method (degrees reduced with fmod before radians)."""
    t = (jd - J2000) / 36525.0
    l0 = 280.46646 + 36000.76983 * t + 0.0003032 * t * t
    m = 357.52911 + 35999.05029 * t - 0.0001537 * t * t
    e = 0.016708634 - 0.000042037 * t - 0.0000001267 * t * t
    mr = math.fmod(m, 360.0) * DEG
    c = (1.914602 - 0.004817 * t - 0.000014 * t * t) * math.sin(mr)
    c += (0.019993 - 0.000101 * t) * math.sin(2 * mr) + 0.000289 * math.sin(3 * mr)
    tl = math.fmod(l0, 360.0) + c
    r = 1.000001018 * (1 - e * e) / (1 + e * math.cos(mr + c * DEG))
    om = math.fmod(125.04 - 1934.136 * t, 360.0) * DEG
    app = tl - 0.00569 - 0.00478 * math.sin(om)
    return {
        "true_longitude": tl * DEG % (2 * math.pi),
        "apparent_longitude": app * DEG % (2 * math.pi),
        "distance": r,
    }


def gen_sun_moon(rng: random.Random) -> list[float]:
    """sun_position and moon_position."""
    grid = jd_grid(rng, 32)
    for jd in grid:
        o = fm.sun_o(mpf(jd))
        s = fm.sun_s(mpf(jd))
        agree("sun_position", o["true_longitude"], s["true_longitude"], 1e-6, period=True)
        agree("sun_position/distance", o["distance"], s["distance"], 5e-8)
        mir = mirror_sun(jd)
        for v in ("true_longitude", "apparent_longitude", "distance"):
            check_x("sun_position", mir[v], o[v], SUN_TOL[v], period=v in ANGLE)
        for v, tol in SUN_TOL.items():
            add(
                "sun_position",
                v,
                [jd],
                o=o[v],
                tol=tol,
                period="tau" if v in ANGLE else "-",
                x=mir.get(v),
            )
        m = fm.moon_o(mpf(jd))
        r = fm.moon_o(mpf(jd), reverse=True)
        s = fm.moon_s(mpf(jd))
        agree("moon_position/order", m["longitude"], r["longitude"], 1e-25, period=True)
        agree("moon_position/order", m["distance"], r["distance"], 1e-20)
        agree("moon_position/longitude", m["longitude"], s["longitude"], 0.5 * DEG, period=True)
        agree("moon_position/latitude", m["latitude"], s["latitude"], 0.3 * DEG)
        agree("moon_position/distance", m["distance"], s["distance"], 1500)
        for v, tol in MOON_TOL.items():
            add("moon_position", v, [jd], o=m[v], tol=tol, period="tau" if v in ANGLE else "-")
    jd_errors("sun_position", "jd_tt", list(SUN_TOL))
    jd_errors("moon_position", "jd_tt", list(MOON_TOL))
    return grid


# ------------------------------------------------------- parallax, refraction, illumination


def gen_parallax() -> None:
    """geocentric_observer and topocentric_equatorial."""
    half = math.pi / 2
    grid = product(
        [-half, -1.0, -0.3, 0.0, 0.5, 51.4769 * DEG, 1.4, half],
        [-400.0, 0.0, 2000.0, 8848.0, 100000.0],
    )
    for lat, h in dense_grid(list(grid)):
        rs, rc = fm.observer_o(mpf(lat), mpf(h))
        ss, sc = fm.observer_s(mpf(lat), mpf(h))
        agree("geocentric_observer", rs, ss, 1e-30)
        agree("geocentric_observer", rc, sc, 1e-30)
        add("geocentric_observer", "rho_sin", [lat, h], o=rs, tol=1e-15)
        add("geocentric_observer", "rho_cos", [lat, h], o=rc, tol=1e-15)
    for args, name in [
        ((math.nan, 0.0), "latitude"),
        ((1.6, 0.0), "latitude"),
        ((0.0, math.nan), "height_m"),
        ((0.0, -20000.0), "height_m"),
        ((0.0, 2e5), "height_m"),
    ]:
        for v in ("rho_sin", "rho_cos"):
            add("geocentric_observer", v, list(args), error=f"InvalidInput:{name}")
    cases = []
    for dist in [356500.0, 384400.0, 406700.0, 42164.0, 10000.0, 1.496e8]:
        for ra, dec in [(0.3, 0.2), (2.0, -0.45), (4.5, 1.55), (6.0, -1.5), (1.0, 0.0)]:
            for lat, h, lst in [
                (0.9, 50.0, 0.1),
                (-0.6, 3000.0, 2.2),
                (0.0, 0.0, 4.4),
                (1.5, 0.0, 1.0),
            ]:
                cases.append((ra, dec, dist, lat, h, lst))
    for c in dense_grid(cases):
        ra, dec = fm.topocentric_o(*[mpf(v) for v in c])
        sra, sdec = fm.topocentric_s(*[mpf(v) for v in c])
        agree("topocentric_equatorial", ra, sra, 1e-28, period=True)
        agree("topocentric_equatorial", dec, sdec, 1e-28)
        cd = float(mp.cos(dec).real)
        add(
            "topocentric_equatorial",
            "right_ascension",
            list(c),
            o=ra,
            tol=1e-14 + 8 * EPS / cd,
            period="tau",
        )
        add("topocentric_equatorial", "declination", list(c), o=dec, tol=1e-14)
    ok = [0.3, 0.2, 384400.0, 0.9, 50.0, 0.1]
    for i, name, bad in [
        (0, "right_ascension", math.nan),
        (1, "declination", 1.6),
        (2, "distance_km", 9000.0),
        (2, "distance_km", math.inf),
        (3, "latitude", math.nan),
        (4, "height_m", -2e4),
        (5, "local_sidereal_time", math.inf),
    ]:
        args = list(ok)
        args[i] = bad
        for v in ("right_ascension", "declination"):
            add("topocentric_equatorial", v, args, error=f"InvalidInput:{name}")


def gen_refraction() -> None:
    """refraction_from_apparent and refraction_from_true."""
    hs = [-2.0, -1.0, -0.5, 0.0, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 45.0, 80.0, 89.0, 89.9, 90.0]
    grid = product(hs, [(1010.0, 10.0), (0.0, 10.0), (700.0, -40.0), (1030.0, 35.0)])
    cases = [(hd, p, t) for hd, (p, t) in grid]
    for hd, p, t in dense_grid(cases):
        h = hd * DEG
        o = fm.refraction_apparent_o(mpf(h), mpf(p), mpf(t))
        add(
            "refraction_from_apparent",
            "-",
            [h, p, t],
            o=o,
            tol=1e-17 + 64 * EPS * float(o),
            x=fm.x_refraction_apparent(h, p, t),
        )
        ot = fm.refraction_true_o(mpf(h), mpf(p), mpf(t))
        add(
            "refraction_from_true",
            "-",
            [h, p, t],
            o=ot,
            tol=1e-17 + 64 * EPS * float(ot),
            x=fm.x_refraction_true(h, p, t),
        )
        if hd >= 0 and (p, t) == (1010.0, 10.0):
            back = fm.refraction_true_o(mpf(h) - o, mpf(p), mpf(t))
            agree("refraction/consistency", o, back, 0.1 / 60 * DEG)
    for fn in ("refraction_from_apparent", "refraction_from_true"):
        for args, name in [
            ((math.nan, 1010.0, 10.0), "altitude"),
            ((-2.1 * DEG, 1010.0, 10.0), "altitude"),
            ((1.6, 1010.0, 10.0), "altitude"),
            ((0.1, -1.0, 10.0), "pressure_hpa"),
            ((0.1, math.nan, 10.0), "pressure_hpa"),
            ((0.1, 1010.0, -273.0), "temperature_c"),
            ((0.1, 1010.0, math.inf), "temperature_c"),
        ]:
            add(fn, "-", list(args), error=f"InvalidInput:{name}")


def gen_illumination(rng: random.Random) -> None:
    """phase_angle, illuminated_fraction, bright_limb_angle."""
    grid = product(
        [1e-8, 1e-4, 0.1, 0.5, 1.0, math.pi / 2, 2.0, 3.0, math.pi - 1e-4, math.pi - 1e-8],
        [(1.471e8, 356500.0), (1.496e8, 384400.0), (1.521e8, 406700.0)],
    )
    for elong, r, d in dense_grid([(e, r, d) for e, (r, d) in grid]):
        o = fm.phase_angle_o(mpf(elong), mpf(r), mpf(d))
        agree("phase_angle", o, fm.phase_angle_s(mpf(elong), mpf(r), mpf(d)), 1e-28)
        add("phase_angle", "-", [elong, r, d], o=o, tol=1e-12)
    for args, name in [
        ((math.nan, 1.5e8, 4e5), "elongation"),
        ((-0.1, 1.5e8, 4e5), "elongation"),
        ((3.2, 1.5e8, 4e5), "elongation"),
        ((1.0, 0.0, 4e5), "sun_distance_km"),
        ((1.0, 1.5e8, math.inf), "moon_distance_km"),
    ]:
        add("phase_angle", "-", list(args), error=f"InvalidInput:{name}")
    for i in dense_grid(
        [
            0.0,
            1e-8,
            0.3,
            1.0,
            math.pi / 2,
            2.5,
            3.0,
            math.pi - 1e-3,
            math.pi - 1e-6,
            math.pi - 1e-9,
            math.pi,
        ]
    ):
        o = mp.cos(mpf(i) / 2) ** 2
        add(
            "illuminated_fraction",
            "-",
            [i],
            o=o,
            tol=1e-300 + 16 * EPS * float(o),
            x=fm.x_fraction(i),
        )
    for args, name in [
        ((math.nan,), "phase_angle"),
        ((-0.1,), "phase_angle"),
        ((3.2,), "phase_angle"),
    ]:
        add("illuminated_fraction", "-", list(args), error=f"InvalidInput:{name}")
    cases = [
        (0.0, 0.0, 1.0, 0.1),
        (1.0, 0.3, 4.0, -0.2),
        (3.0, -0.4, 3.2, -0.3),
        (5.0, 0.2, 2.0, 0.4),
    ]
    cases.extend(
        (
            rng.uniform(0, 6.28),
            rng.uniform(-0.45, 0.45),
            rng.uniform(0, 6.28),
            rng.uniform(-0.5, 0.5),
        )
        for _ in range(16)
    )
    for c in dense_grid(cases):
        o = fm.limb_o(*[mpf(v) for v in c])
        agree("bright_limb_angle", o, fm.limb_s(*[mpf(v) for v in c]), 1e-28, period=True)
        sep = float(fm.separation_o(*[mpf(v) for v in c]))
        add(
            "bright_limb_angle",
            "-",
            list(c),
            o=o,
            tol=1e-14 + 8 * EPS / math.sin(sep),
            period="tau",
        )
    for args, name in [
        ((math.nan, 0, 1, 0), "sun_right_ascension"),
        ((0, 2.0, 1, 0), "sun_declination"),
        ((0, 0, math.inf, 0), "moon_right_ascension"),
        ((0, 0, 1, -2.0), "moon_declination"),
    ]:
        add("bright_limb_angle", "-", [float(v) for v in args], error=f"InvalidInput:{name}")


# ---------------------------------------------------------------- events

PLACES = [
    (0.0, 0.0),
    (51.4769, 0.0),
    (40.7, -74.0),
    (-33.9, 151.2),
    (64.1, -21.9),
    (69.6, 18.9),
    (78.2, 15.6),
    (-77.8, 166.7),
    (35.0, 139.7),
]


def event_rows(
    fn: str,
    prefix: str,
    args: list[float],
    res: dict,
    body: Callable[[mp.mpf], tuple[mp.mpf, mp.mpf, mp.mpf]],
) -> bool:
    """Add the rise, transit and set rows of one search (False when samples are near a tie)."""
    if res["min_g"] < 1e-7 or res["min_h"] < 1e-7:
        return False
    start, dt, lat, lon = (mpf(v) for v in args[:4])
    rows = []
    for kind in ("rise", "transit", "set"):
        t = res[kind]
        if t is None:
            rows.append((kind, None, 0.0))
            continue
        s = fm.newton_event(t, dt, lat, lon, body, kind)
        agree(fn, t, s, 1e-15)
        idx = 1 if kind == "transit" else 0
        h = mp.mpf("1e-6")
        slope = (
            fm.altitude_rad(t + h, dt, lat, lon, body)[idx]
            - fm.altitude_rad(t - h, dt, lat, lon, body)[idx]
        ) / (2 * h)
        rows.append((kind, t, 1e-8 + 1e-11 / float(abs(slope))))
    for kind, t, tol in rows:
        v = f"{prefix}{kind}"
        if t is None:
            add(fn, v, args, error="Absent")
        else:
            add(fn, v, args, o=t, tol=tol)
    _ = start
    return True


def start_of(year: int, month: int, day: int) -> float:
    """Return the UT1 Julian day of 0 h of a date."""
    return float(fm.julian_day_o(year, month, mp.mpf(day)))


def gen_fixed_events() -> None:
    """Generate the rise_transit_set rows of fixed objects."""
    half = math.pi / 2
    fixed = [
        (1.0, 0.3, -0.5667 * DEG),
        (4.0, -1.2, 0.0),
        (2.5, 1.45, -0.5667 * DEG),
        (5.5, 0.0, 0.1),
    ]
    for (lat, lon), (y, m, d) in zip(
        PLACES[:6],
        [(2000, 1, 1), (2024, 3, 20), (1950, 6, 1), (2100, 9, 23), (1800, 12, 31), (2024, 6, 21)],
        strict=True,
    ):
        for ra, dec, h0 in dense_grid(fixed):
            start = start_of(y, m, d)
            dt = float(fm.delta_t_o(mp.mpf(y)))
            args = [start, dt, lat * DEG, lon * DEG, ra, dec, h0]
            body = fm.fixed_body(mpf(ra), mpf(dec), mpf(h0))
            res = fm.events_o(*[mpf(v) for v in args[:4]], body)
            xs = fm.x_fixed_events(start, dt, lat * DEG, lon * DEG, ra, dec, h0)
            if not event_rows("rise_transit_set", "", args, res, body):
                continue
            for kind in ("rise", "transit", "set"):
                if res[kind] is not None and xs[kind] is not None:
                    ROWS[-3 + ("rise", "transit", "set").index(kind)][-1] = text(
                        xs[kind] if abs(xs[kind] - float(res[kind])) < 1e-6 else None
                    )
    ok = [start_of(2024, 3, 20), 69.0, 0.9, 0.1, 1.0, 0.3, 0.0]
    for i, name, bad in [
        (0, "jd_ut1_start", math.nan),
        (0, "jd_ut1_start", J2000 + JD_SPAN + 1),
        (1, "delta_t", math.nan),
        (1, "delta_t", 2e6),
        (2, "latitude", half + 0.01),
        (3, "longitude", math.inf),
        (3, "longitude", 7.0),
    ]:
        args = list(ok)
        args[i] = bad
        for v in ("rise", "transit", "set"):
            add("rise_transit_set", v, args, error=f"InvalidInput:{name}")
    for v in ("rise", "transit", "set"):
        add("rise_transit_set", v, [*ok[:5], math.nan, 0.0], error="NoValue")


def gen_sun_events() -> None:
    """Generate the sun_rise_set and twilight rows and the error rows of three functions."""
    dates =[(2000, 1, 1), (2024, 6, 21), (2024, 12, 21), (1900, 7, 1), (1600, 5, 5)]
    for lat, lon in PLACES[1:8]:
        for start, dt in dense_grid(
            [(start_of(y, m, d), float(fm.delta_t_o(mp.mpf(y)))) for y, m, d in dates]
        ):
            args = [start, dt, lat * DEG, lon * DEG]
            for kind in ("rise_set", "civil", "nautical", "astronomical"):
                body = fm.sun_body(kind)
                res = fm.events_o(*[mpf(v) for v in args], body)
                if kind == "rise_set":
                    event_rows("sun_rise_set", "", args, res, body)
                else:
                    event_rows("twilight", f"{kind}/", args, res, body)
    for fn, pre in (("sun_rise_set", ""), ("twilight", "civil/"), ("moon_rise_set", "")):
        for i, name, bad in [
            (0, "jd_ut1_start", math.nan),
            (1, "delta_t", math.inf),
            (2, "latitude", math.nan),
            (3, "longitude", -7.0),
        ]:
            args = [start_of(2024, 3, 20), 69.0, 0.9, 0.1]
            args[i] = bad
            for v in ("rise", "transit", "set"):
                add(fn, f"{pre}{v}", args, error=f"InvalidInput:{name}")


def gen_moon_events() -> None:
    """Generate the moon_rise_set rows."""
    mdates = [(2024, 1, d) for d in range(1, 31, 4)] + [(1990, 7, 4), (2150, 2, 2), (1700, 8, 8)]
    for lat, lon in [PLACES[1], PLACES[3], PLACES[5], PLACES[0]]:
        for start, dt in dense_grid(
            [(start_of(y, m, d), float(fm.delta_t_o(mp.mpf(y)))) for y, m, d in mdates]
        ):
            args = [start, dt, lat * DEG, lon * DEG]
            res = fm.events_o(*[mpf(v) for v in args], fm.moon_body)
            event_rows("moon_rise_set", "", args, res, fm.moon_body)


def gen_events() -> None:
    """Generate rise_transit_set (fixed objects), sun_rise_set, twilight, moon_rise_set."""
    gen_fixed_events()
    gen_sun_events()
    gen_moon_events()


def gen_phases(rng: random.Random) -> None:
    """moon_illumination and next_moon_quarter."""
    grid = [J2000, 2460000.5, J2000 - 182625.0, J2000 + 182625.0]
    grid += [round(rng.uniform(J2000 - 182625, J2000 + 182625), 5) for _ in range(24)]
    grid = dense_grid(grid)
    news = []
    for jd in grid:
        q, t, g = fm.next_quarter_o(mpf(jd))
        s = mp.findroot(
            g, (t - mp.mpf("0.01"), t + mp.mpf("0.01")), solver="secant", tol=mp.mpf("1e-50")
        )
        agree("next_moon_quarter", t, s, 1e-15)
        add("next_moon_quarter", "quarter", [jd], o=mp.mpf(q), tol=0.0)
        add("next_moon_quarter", "jd_tt", [jd], o=t, tol=1e-8)
        if q == 0:
            news.append(float(t))
    jd_errors("next_moon_quarter", "jd_tt", ["quarter", "jd_tt"])
    pts = grid + dense_grid([n + dlt for n in news[:3] for dlt in (-0.5, 0.0, 0.25)])
    for jd in pts:
        o = fm.illumination_o(mpf(jd))
        add("moon_illumination", "elongation", [jd], o=o["elongation"], tol=3e-10)
        add("moon_illumination", "phase_angle", [jd], o=o["phase_angle"], tol=3e-10)
        add(
            "moon_illumination",
            "illuminated_fraction",
            [jd],
            o=o["illuminated_fraction"],
            tol=2e-10,
        )
    jd_errors("moon_illumination", "jd_tt", ["elongation", "phase_angle", "illuminated_fraction"])


# ---------------------------------------------------------------- output


def header(date: str) -> list[str]:
    """Return the header lines of the fixture file."""
    py = ".".join(str(v) for v in sys.version_info[:3])
    lines = [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {py}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}"
        ),
        (
            f"# file: f64 values of every function of the plan; {len(ROWS)} rows; "
            "route O: mpmath at 40 digits"
        ),
        (
            "# columns: function variant a1 .. a7: variant is '-' or the field of the result "
            "(rise, transit, set, kind/field); a1 .. a7 are the numeric arguments in the order "
            "of the signature ('-': none)"
        ),
        (
            "# error: '-' (a value), NoValue, InvalidInput:<name>, or Absent (the function gives "
            "Ok with no event: None); o: the oracle value rounded to the nearest float64; "
            "o_dec: 30 digits"
        ),
        (
            "# route O check: |y - o| <= tol (absolute); period tau: the difference is first "
            "reduced to (-pi, pi]; tol is the bound of the spec of the function "
            "(PLAN.md design point C9)"
        ),
        "# route X check (rows with an x value): |y - x| <= tol + |x - o|",
    ]
    return lines + ([f"# density: {DENSITY[0]}"] if DENSITY[0] > 1 else [])


def main() -> None:
    """Run every generator part and writes the files."""
    args = parse_args()
    DENSITY[0] = args.density
    date = args.date
    output = args.out or FIX
    t0 = time.time()
    rng = SeededRandom(20261201)
    gen_time(rng)
    gen_frames(rng)
    gen_sun_moon(rng)
    gen_parallax()
    gen_refraction()
    gen_illumination(rng)
    gen_events()
    gen_phases(rng)
    lines = header(date) + ["\t".join(COLUMNS)] + ["\t".join(r) for r in ROWS]
    output.mkdir(parents=True, exist_ok=True)
    path = output / "values.tsv"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    man = [
        (
            "# sha256 of each fixture file and of the generator sources; rows = data rows "
            "(0 for a source file). Written by tools/oracle/gen_fixtures.py; "
            "checked by tools/check_fixtures.py."
        )
    ]
    # A --out set is used by copying it into tests/fixtures/, so it lists the file by that name.
    fixture_name = "tests/fixtures/values.tsv"
    man.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {len(ROWS)}  {fixture_name}")
    man += [f"{hashlib.sha256((ROOT / s).read_bytes()).hexdigest()}  0  {s}" for s in SOURCES]
    (output / "MANIFEST").write_text("\n".join(man) + "\n", encoding="utf-8")
    counts: dict[str, int] = {}
    for r in ROWS:
        counts[r[0]] = counts.get(r[0], 0) + 1
    for k in sorted(counts):
        print(f"{k}: {counts[k]} rows")
    for k in sorted(STATS):
        print(f"largest |O - S| {k}: {STATS[k]:.3e}")
    print(f"{len(ROWS)} rows in {time.time() - t0:.0f} s")


if __name__ == "__main__":
    main()
