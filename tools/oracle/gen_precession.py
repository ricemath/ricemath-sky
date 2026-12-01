"""Fixture generator of the precession and galactic rows: tests/data/precession.tsv.

Run from the repository root:
nice -n 10 python3 -I tools/oracle/gen_precession.py --date YYYY-MM-DD
It imports formulas.py read-only. Route O: mpmath at 40 digits; route S: the inverse rotation
(precession back, galactic back); route X: numpy float64 rotation matrices.
"""

from __future__ import annotations

import argparse
import importlib.util
import math
import pathlib
import sys

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
VERSION = "1.0"
EPS = 2.0**-52
ARCSEC = mp.pi / 648000
J2000 = 2451545.0
EPOCHS = [2122820.0, 2415020.0, 2451545.0, 2488070.0, 2780270.0]
COLUMNS = ["function", "variant", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "error", "o", "o_dec",
           "tol", "period", "x"]
ROWS: list[list[str]] = []


def load_formulas() -> object:
    """Load tools/oracle/formulas.py by its path (read only)."""
    path = pathlib.Path(__file__).resolve().parent / "formulas.py"
    spec = importlib.util.spec_from_file_location("formulas", path)
    if spec is None or spec.loader is None:
        sys.exit("gen_precession: cannot load formulas.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


fm = load_formulas()
mp.mp.dps = 40
GP_RA = fm.rad(mp.mpf("192.85948"))
GP_DEC = fm.rad(mp.mpf("27.12825"))
NCP_L = fm.rad(mp.mpf("122.93192"))


def text(v: float | None) -> str:
    """Return a float64 as the shortest round-trip text, `-` for none."""
    return "-" if v is None else repr(float(v))


def rz(a: mp.mpf) -> mp.matrix:
    """Frame rotation R3(a) in mpmath."""
    c, s = mp.cos(a), mp.sin(a)
    return mp.matrix([[c, s, 0], [-s, c, 0], [0, 0, 1]])


def ry(a: mp.mpf) -> mp.matrix:
    """Frame rotation R2(a) in mpmath."""
    c, s = mp.cos(a), mp.sin(a)
    return mp.matrix([[c, 0, -s], [0, 1, 0], [s, 0, c]])


def angles_of(t0: mp.mpf, t: mp.mpf) -> tuple[mp.mpf, mp.mpf, mp.mpf]:
    """Return the IAU 1976 angles zeta, z, theta in radians."""
    base = 2306.2181 + 1.39656 * t0 - 0.000139 * t0**2
    zeta = base * t + (0.30188 - 0.000344 * t0) * t**2 + 0.017998 * t**3
    z = base * t + (1.09468 + 0.000066 * t0) * t**2 + 0.018203 * t**3
    th = (2004.3109 - 0.85330 * t0 - 0.000217 * t0**2) * t - (0.42665 + 0.000217 * t0) * t**2 \
        - 0.041833 * t**3
    return zeta * ARCSEC, z * ARCSEC, th * ARCSEC


def precess_o(ra: float, dec: float, j0: float, j1: float) -> tuple[mp.mpf, mp.mpf]:
    """Route O: the stated spherical form on the exact float inputs."""
    t0 = (mp.mpf(j0) - 2451545) / 36525
    t = (mp.mpf(j1) - mp.mpf(j0)) / 36525
    zeta, z, th = angles_of(t0, t)
    ra, dec = mp.mpf(ra), mp.mpf(dec)
    a = mp.cos(dec) * mp.sin(ra + zeta)
    b = mp.cos(th) * mp.cos(dec) * mp.cos(ra + zeta) - mp.sin(th) * mp.sin(dec)
    c = mp.sin(th) * mp.cos(dec) * mp.cos(ra + zeta) + mp.cos(th) * mp.sin(dec)
    return fm.wrap_tau(mp.atan2(a, b) + z), mp.atan2(c, mp.sqrt(a * a + b * b))


def precess_s(ra: mp.mpf, dec: mp.mpf, j0: float, j1: float) -> tuple[mp.mpf, mp.mpf]:
    """Route S: the inverse rotation applied to the oracle result gives the input back."""
    t0 = (mp.mpf(j0) - 2451545) / 36525
    t = (mp.mpf(j1) - mp.mpf(j0)) / 36525
    zeta, z, th = angles_of(t0, t)
    v = rz(zeta) * ry(-th) * rz(z) * fm.unit(ra, dec)
    return fm.angles(v)


def precess_x(ra: float, dec: float, j0: float, j1: float) -> tuple[float, float]:
    """Route X: numpy float64 rotation matrices."""
    t0 = (j0 - J2000) / 36525
    t = (j1 - j0) / 36525
    zeta, z, th = (float(v) for v in angles_of(mp.mpf(t0), mp.mpf(t)))
    m = rot3(-z) @ roty(th) @ rot3(-zeta)
    return vec_angles(m @ vec(ra, dec))


def rot3(a: float) -> np.ndarray:
    """Float64 frame rotation about the z axis."""
    c, s = math.cos(a), math.sin(a)
    return np.array([[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]])


def roty(a: float) -> np.ndarray:
    """Float64 frame rotation about the y axis."""
    c, s = math.cos(a), math.sin(a)
    return np.array([[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]])


def vec(lon: float, lat: float) -> np.ndarray:
    """Return the unit vector in float64."""
    return np.array([math.cos(lat) * math.cos(lon), math.cos(lat) * math.sin(lon), math.sin(lat)])


def vec_angles(v: np.ndarray) -> tuple[float, float]:
    """Longitude in [0, 2 pi) and latitude of a float64 vector."""
    return math.atan2(v[1], v[0]) % (2 * math.pi), math.atan2(v[2], math.hypot(v[0], v[1]))


def gal_matrix() -> mp.matrix:
    """Return the matrix from equatorial J2000 to galactic axes (routes S and X)."""
    return rz(mp.pi - NCP_L) * ry(mp.pi / 2 - GP_DEC) * rz(GP_RA)


def gal_o(ra: float, dec: float) -> tuple[mp.mpf, mp.mpf]:
    """Route O: the spherical trigonometry form."""
    ra, dec = mp.mpf(ra), mp.mpf(dec)
    da = ra - GP_RA
    sb = mp.sin(dec) * mp.sin(GP_DEC) + mp.cos(dec) * mp.cos(GP_DEC) * mp.cos(da)
    y = mp.cos(dec) * mp.sin(da)
    x = mp.sin(dec) * mp.cos(GP_DEC) - mp.cos(dec) * mp.sin(GP_DEC) * mp.cos(da)
    return fm.wrap_tau(NCP_L - mp.atan2(y, x)), mp.atan2(sb, mp.sqrt(x * x + y * y))


def gal_s(ra: float, dec: float) -> tuple[mp.mpf, mp.mpf]:
    """Route S: the rotation matrix form."""
    return fm.angles(gal_matrix() * fm.unit(mp.mpf(ra), mp.mpf(dec)))


def gal_inv_o(lon: float, lat: float) -> tuple[mp.mpf, mp.mpf]:
    """Route O of the inverse: the transposed matrix on the exact inputs."""
    return fm.angles(gal_matrix().T * fm.unit(mp.mpf(lon), mp.mpf(lat)))


def add(key: tuple[str, str], args: list[float], o: mp.mpf, lat_out: mp.mpf | None,
        x: float | None) -> None:
    """Append one value row; a longitude adds 16 eps / cos(latitude) to the tolerance."""
    fn, variant = key
    tol = 1e-13
    period = "-"
    if lat_out is not None:
        tol += 16 * EPS / max(float(mp.cos(lat_out)), 1e-300)
        period = "tau"
    of = float(o)
    if x is not None:
        d = abs(x - of)
        d = min(d, 2 * math.pi - d) if period == "tau" else d
        if d > 1e-6:
            x = None
    a = [text(v) for v in args] + ["-"] * (7 - len(args))
    ROWS.append([fn, variant, *a, "-", repr(of), mp.nstr(o, 30), text(min(tol, 10.0)), period,
                 text(x)])


def add_error(fn: str, args: list[float], name: str) -> None:
    """Append one error row."""
    a = [text(v) for v in args] + ["-"] * (7 - len(args))
    ROWS.append([fn, "-", *a, f"InvalidInput:{name}", "-", "-", "-", "-", "-"])


def check_s(back: tuple[mp.mpf, mp.mpf], ra: float, dec: float) -> None:
    """Stop when the inverse route misses the input."""
    d = abs(fm.wrap_pi(back[0] - mp.mpf(ra))) * mp.cos(mp.mpf(dec)) + abs(back[1] - mp.mpf(dec))
    if d > mp.mpf("1e-30"):
        sys.exit(f"gen_precession: route S differs by {mp.nstr(d, 5)}")


def directions() -> list[tuple[float, float]]:
    """Twelve directions: poles, galactic centre and pole, RA 0 and near 2 pi."""
    h = math.pi / 2
    gc = (float(fm.rad(mp.mpf("266.405"))), float(fm.rad(mp.mpf("-28.936"))))
    gp = (float(GP_RA), float(GP_DEC))
    return [(0.0, h), (1.0, -h), (0.0, 0.0), (0.0, 0.7), (0.0, -0.7), (math.tau - 1e-9, 0.3),
            (math.tau - 1e-9, -1.2), (1.0, 0.5), (3.0, -0.3), (5.5, 1.0), gc, gp]


def gen() -> None:
    """Make every row."""
    for ra, dec in directions():
        for j0 in EPOCHS:
            for j1 in EPOCHS:
                if j0 == j1:
                    continue
                o_ra, o_dec = precess_o(ra, dec, j0, j1)
                check_s(precess_s(o_ra, o_dec, j0, j1), ra, dec)
                x_ra, x_dec = precess_x(ra, dec, j0, j1)
                args = [ra, dec, j0, j1]
                add(("precess_equatorial", "right_ascension"), args, o_ra, o_dec, x_ra)
                add(("precess_equatorial", "declination"), args, o_dec, None, x_dec)
    m = np.array(gal_matrix().tolist(), dtype=float)
    for ra, dec in directions():
        lon, b = gal_o(ra, dec)
        sl, sb = gal_s(ra, dec)
        if abs(fm.wrap_pi(lon - sl)) * mp.cos(b) > mp.mpf("1e-30") or abs(b - sb) > mp.mpf("1e-30"):
            sys.exit("gen_precession: routes O and S differ (galactic)")
        xl, xb = vec_angles(m @ vec(ra, dec))
        add(("equatorial_to_galactic", "longitude"), [ra, dec], lon, b, xl)
        add(("equatorial_to_galactic", "latitude"), [ra, dec], b, None, xb)
        gl, gb = float(lon), float(b)
        ia, idec = gal_inv_o(gl, gb)
        xa, xd = vec_angles(m.T @ vec(gl, gb))
        add(("galactic_to_equatorial", "right_ascension"), [gl, gb], ia, idec, xa)
        add(("galactic_to_equatorial", "declination"), [gl, gb], idec, None, xd)
    for fn, names in (("equatorial_to_galactic", ["right_ascension", "declination"]),
                      ("galactic_to_equatorial", ["longitude", "latitude"])):
        add_error(fn, [math.nan, 0.0], names[0])
        add_error(fn, [math.inf, 0.0], names[0])
        add_error(fn, [0.0, math.nan], names[1])
        add_error(fn, [0.0, 1.6], names[1])
        add_error(fn, [0.0, -1.6], names[1])
    fn = "precess_equatorial"
    add_error(fn, [math.nan, 0.0, J2000, J2000], "right_ascension")
    add_error(fn, [0.0, 1.6, J2000, J2000], "declination")
    add_error(fn, [0.0, 0.0, math.nan, J2000], "jd_tt_from")
    add_error(fn, [0.0, 0.0, 2451545.0 + 365251.0, J2000], "jd_tt_from")
    add_error(fn, [0.0, 0.0, J2000, math.inf], "jd_tt_to")
    add_error(fn, [0.0, 0.0, J2000, 2451545.0 - 365251.0], "jd_tt_to")


def header(date: str) -> list[str]:
    """Return the header lines of the data file."""
    py = ".".join(str(v) for v in sys.version_info[:3])
    gen = f"# generator: tools/oracle/gen_precession.py {VERSION}; python {py}; "
    gen += f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}"
    desc = f"# file: precession and galactic rows; {len(ROWS)} rows; route O: mpmath at 40 digits; "
    desc += "route S: the inverse rotation; route X: numpy float64 rotation matrices"
    cols = "# columns: function variant a1 .. a4 (a5 .. a7 are '-'); error: '-' or "
    cols += "InvalidInput:<name>; o: the oracle value rounded to float64; o_dec: 30 digits"
    chk = "# route O check: |y - o| <= tol; period tau: the difference is first reduced to "
    chk += "(-pi, pi]; tol = 1e-13 plus 16 eps / cos(latitude) for a longitude (PLAN.md C9)"
    rx = "# route X check (rows with an x value): |y - x| <= tol + |x - o|"
    return [gen, desc, cols, chk, rx]


def main() -> None:
    """Write tests/data/precession.tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    gen()
    out = ROOT / "tests" / "data"
    out.mkdir(parents=True, exist_ok=True)
    lines = header(date) + ["\t".join(COLUMNS)] + ["\t".join(r) for r in ROWS]
    (out / "precession.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(ROWS)} rows")


if __name__ == "__main__":
    main()
