"""Fixture generator of the constellation lookup rows: tests/fixtures/constellations.tsv.

Run from the repository root:
python3 -I tools/oracle/gen_constellations.py --date YYYY-MM-DD
It uses only mpmath. It does not import the crate or its results. The boundary rows are MADE UP
(not the IAU boundary table). Route O: precession of the input to B1875.0 with the IAU 1976
angles in the spherical form (mpmath, 40 digits), then the first-row lookup rule; route S: the
rotation matrix form of the same precession (the generator stops if routes differ by 1e-30);
route X: float64 math of the spherical form (a coarse check of the label).
"""

from __future__ import annotations

import argparse
import math
import pathlib
import sys

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
VERSION = "1.0"
mp.mp.dps = 40
ARCSEC = mp.pi / 648000
J2000 = mp.mpf(2451545)
JD_B1875 = float(mp.mpf("2415020.31352") - 25 * mp.mpf("365.242198781"))
TAU = 2 * math.pi
HALF_PI = math.pi / 2
MARGIN = 1e-7
COLUMNS = ["function", "case", "a_ra", "a_dec", "a_jd", "rows", "error", "match"]
OUT: list[list[str]] = []

# Made-up rows in the B1875.0 frame: ra_low, ra_high, dec_low, label. Not the IAU table.
TABLE = [(0.0, TAU, 1.2, "Npa"), (0.0, math.pi, 0.3, "Nea"), (math.pi, TAU, 0.3, "Nwb"),
         (0.0, TAU, -0.3, "Eqa"), (0.0, TAU, -1.2, "Sth"), (0.0, TAU, -HALF_PI, "Spl")]


def rows_text(table: list[tuple[float, float, float, str]] | None) -> str:
    """Encode rows as ra_low,ra_high,dec_low,label joined by ';'; '-' is an empty table."""
    if not table:
        return "-"
    return ";".join(f"{a!r},{b!r},{c!r},{n}" for a, b, c, n in table)


def angles_of(t0: mp.mpf, t: mp.mpf) -> tuple[mp.mpf, mp.mpf, mp.mpf]:
    """IAU 1976 precession angles zeta, z, theta in radians (T0, T in Julian centuries)."""
    base = 2306.2181 + 1.39656 * t0 - 0.000139 * t0**2
    zeta = base * t + (0.30188 - 0.000344 * t0) * t**2 + 0.017998 * t**3
    z = base * t + (1.09468 + 0.000066 * t0) * t**2 + 0.018203 * t**3
    th = (2004.3109 - 0.85330 * t0 - 0.000217 * t0**2) * t - (0.42665 + 0.000217 * t0) * t**2 \
        - 0.041833 * t**3
    return zeta * ARCSEC, z * ARCSEC, th * ARCSEC


def precess_o(ra: float, dec: float, j0: float, j1: float) -> tuple[mp.mpf, mp.mpf]:
    """Route O: spherical form."""
    t0 = (mp.mpf(j0) - J2000) / 36525
    t = (mp.mpf(j1) - mp.mpf(j0)) / 36525
    zeta, z, th = angles_of(t0, t)
    ra, dec = mp.mpf(ra), mp.mpf(dec)
    a = mp.cos(dec) * mp.sin(ra + zeta)
    b = mp.cos(th) * mp.cos(dec) * mp.cos(ra + zeta) - mp.sin(th) * mp.sin(dec)
    c = mp.sin(th) * mp.cos(dec) * mp.cos(ra + zeta) + mp.cos(th) * mp.sin(dec)
    return (mp.atan2(a, b) + z) % (2 * mp.pi), mp.atan2(c, mp.sqrt(a * a + b * b))


def precess_s(ra: float, dec: float, j0: float, j1: float) -> tuple[mp.mpf, mp.mpf]:
    """Route S: rotation matrices R3(-z) R2(theta) R3(-zeta) on the unit vector."""
    t0 = (mp.mpf(j0) - J2000) / 36525
    t = (mp.mpf(j1) - mp.mpf(j0)) / 36525
    zeta, z, th = angles_of(t0, t)

    def r3(a: mp.mpf) -> mp.matrix:
        return mp.matrix([[mp.cos(a), mp.sin(a), 0], [-mp.sin(a), mp.cos(a), 0], [0, 0, 1]])

    r2 = mp.matrix([[mp.cos(th), 0, -mp.sin(th)], [0, 1, 0], [mp.sin(th), 0, mp.cos(th)]])
    ra, dec = mp.mpf(ra), mp.mpf(dec)
    v = mp.matrix([mp.cos(dec) * mp.cos(ra), mp.cos(dec) * mp.sin(ra), mp.sin(dec)])
    w = r3(-z) * r2 * r3(-zeta) * v
    return mp.atan2(w[1], w[0]) % (2 * mp.pi), mp.atan2(w[2], mp.sqrt(w[0] ** 2 + w[1] ** 2))


def precess_x(ra: float, dec: float, j0: float, j1: float) -> tuple[float, float]:
    """Route X: float64 spherical form."""
    zeta, z, th = (float(v) for v in angles_of((mp.mpf(j0) - J2000) / 36525,
                                               (mp.mpf(j1) - mp.mpf(j0)) / 36525))
    a = math.cos(dec) * math.sin(ra + zeta)
    b = math.cos(th) * math.cos(dec) * math.cos(ra + zeta) - math.sin(th) * math.sin(dec)
    c = math.sin(th) * math.cos(dec) * math.cos(ra + zeta) + math.cos(th) * math.sin(dec)
    return (math.atan2(a, b) + z) % TAU, math.atan2(c, math.hypot(a, b))


def lookup(ra: mp.mpf, dec: mp.mpf, table: list[tuple[float, float, float, str]]) -> str:
    """First row with ra_low <= ra < ra_high and dec >= dec_low; '-' for no row."""
    for lo, hi, dl, name in table:
        if mp.mpf(lo) <= ra < mp.mpf(hi) and dec >= mp.mpf(dl):
            return name
    return "-"


def margin(ra: mp.mpf, dec: mp.mpf, table: list[tuple[float, float, float, str]]) -> mp.mpf:
    """Least distance of a place to any edge value of the rows."""
    edges_ra = {mp.mpf(v) for r in table for v in r[:2]}
    edges_dec = {mp.mpf(r[2]) for r in table}
    return min([abs(ra - e) for e in edges_ra] + [abs(dec - e) for e in edges_dec])


def add(fn: str, case: str, ra: float, dec: float, jd: float | None, *cells: str) -> None:
    """Append one row; cells are the table, the error and the match."""
    OUT.append([fn, case, repr(ra), repr(dec), "-" if jd is None else repr(jd), *cells])


def b1875_rows() -> None:
    """Rows of constellation_at_b1875: no precession, exact float comparison with the edges."""
    fn = "constellation_at_b1875"
    pts = [("inside_nea", 1.0, 0.5), ("inside_nwb", 4.0, 0.5), ("inside_eqa", 2.0, 0.0),
           ("inside_sth", 3.0, -0.8), ("wrap_negative_ra", -1.0, 0.5),
           ("ra_edge_pi", math.pi, 0.5), ("ra_zero", 0.0, 0.5), ("dec_on_low_edge", 1.0, 0.3),
           ("dec_edge_minus_03", 5.0, -0.3), ("pole_north", 1.0, HALF_PI),
           ("near_north_pole", 2.0, HALF_PI - 1e-9), ("pole_south", 1.0, -HALF_PI),
           ("near_south_pole", 2.0, -HALF_PI + 1e-9), ("below_cap_edge", 1.0, 1.2 - 1e-9),
           ("cap_edge_exact", 4.0, 1.2)]
    for case, ra, dec in pts:
        wrapped = mp.mpf(ra) % (2 * mp.pi) if ra < 0 else mp.mpf(ra)
        add(fn, case, ra, dec, None, rows_text(TABLE), "-", lookup(wrapped, mp.mpf(dec), TABLE))
    add(fn, "empty_table", 1.0, 0.5, None, "-", "-", "-")
    add(fn, "partial_table_no_row", 1.0, -0.9, None, rows_text(TABLE[:4]), "-", "-")
    add(fn, "null_rows_nonzero_count", 1.0, 0.5, None, "NULL:3", "InvalidInput:boundaries", "-")
    add(fn, "ra_nan", math.nan, 0.5, None, rows_text(TABLE), "InvalidInput:right_ascension", "-")
    add(fn, "dec_too_big", 1.0, 1.6, None, rows_text(TABLE), "InvalidInput:declination", "-")
    bad = [TABLE[3], TABLE[0]]
    add(fn, "rows_not_ordered", 1.0, 0.5, None, rows_text(bad), "InvalidInput:boundaries", "-")
    bad = [(1.0, 0.5, 0.0, "Bad")]
    add(fn, "row_ra_range", 1.0, 0.5, None, rows_text(bad), "InvalidInput:boundaries", "-")


def precessed_rows() -> None:
    """Rows of constellation_at: B1875 inputs that need precession."""
    fn = "constellation_at"
    epochs = [("j2000", 2451545.0), ("y1900", 2415020.0), ("y2100", 2488070.0),
              ("y1500", 2268920.0)]
    targets = [("below_dec_edge", 0.1, 0.3 - 0.002), ("above_dec_edge", 0.1, 0.3 + 0.002),
               ("west_of_ra_edge", math.pi - 0.003, 0.8), ("east_of_ra_edge", math.pi + 0.003, 0.8),
               ("near_north_cap", 1.0, 1.2 + 0.002), ("below_north_cap", 1.0, 1.2 - 0.002),
               ("near_south_pole", 4.0, -HALF_PI + 0.003),
               ("near_north_pole", 2.0, HALF_PI - 0.003),
               ("equator_edge", 5.0, -0.3 + 0.002), ("below_equator_edge", 5.0, -0.3 - 0.002)]
    differ = 0
    for ename, jd in epochs:
        for tname, tra, tdec in targets:
            ra_in, dec_in = (float(v) for v in precess_o(tra, tdec, JD_B1875, jd))
            o_ra, o_dec = precess_o(ra_in, dec_in, jd, JD_B1875)
            s_ra, s_dec = precess_s(ra_in, dec_in, jd, JD_B1875)
            tol = mp.mpf("1e-30")
            if abs(o_ra - s_ra) * mp.cos(o_dec) > tol or abs(o_dec - s_dec) > tol:
                sys.exit("gen_constellations: routes O and S differ")
            m = margin(o_ra, o_dec, TABLE)
            if m < MARGIN:
                sys.exit(f"gen_constellations: {ename} {tname} is {mp.nstr(m, 3)} from an edge")
            label = lookup(o_ra, o_dec, TABLE)
            x_ra, x_dec = precess_x(ra_in, dec_in, jd, JD_B1875)
            if label != lookup(mp.mpf(x_ra), mp.mpf(x_dec), TABLE):
                sys.exit("gen_constellations: route X gives another label")
            if label != lookup(mp.mpf(ra_in), mp.mpf(dec_in), TABLE):
                differ += 1
            add(fn, f"{ename}_{tname}", ra_in, dec_in, jd, rows_text(TABLE), "-", label)
    if differ < 10:
        sys.exit("gen_constellations: too few inputs need precession")
    add(fn, "same_epoch_as_b1875", 1.0, 0.5, JD_B1875, rows_text(TABLE), "-",
        lookup(mp.mpf(1.0), mp.mpf(0.5), TABLE))
    add(fn, "empty_table", 1.0, 0.5, 2451545.0, "-", "-", "-")
    add(fn, "null_rows_nonzero_count", 1.0, 0.5, 2451545.0, "NULL:2", "InvalidInput:boundaries",
        "-")
    add(fn, "ra_inf", math.inf, 0.5, 2451545.0, rows_text(TABLE), "InvalidInput:right_ascension",
        "-")
    add(fn, "dec_nan", 1.0, math.nan, 2451545.0, rows_text(TABLE), "InvalidInput:declination", "-")
    add(fn, "jd_nan", 1.0, 0.5, math.nan, rows_text(TABLE), "InvalidInput:jd_tt", "-")
    add(fn, "jd_out_of_range", 1.0, 0.5, 2451545.0 + 365251.0, rows_text(TABLE),
        "InvalidInput:jd_tt", "-")


def main() -> None:
    """Write tests/fixtures/constellations.tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    b1875_rows()
    precessed_rows()
    py = ".".join(str(v) for v in sys.version_info[:3])
    head = [
        (
            f"# generator: tools/oracle/gen_constellations.py {VERSION}; python {py}; "
            f"mpmath {mp.__version__}; date {date}"
        ),
        (
            f"# file: constellation lookup rows; {len(OUT)} rows; route O: mpmath at 40 digits; "
            "route S: rotation matrices; route X: float64 spherical form"
        ),
        "# the boundary rows are MADE UP for these tests; they are not the IAU boundary table",
        (
            "# rows: '-' empty table; 'NULL:n' null pointer with count n; else "
            "ra_low,ra_high,dec_low,label joined by ';' (B1875.0 frame, radians, north to south)"
        ),
        "# error: '-' (status 0) or InvalidInput:<name>; match: label, or '-' for no row",
        "# inputs are kept away from every edge by 1e-7 rad, except the B1875 edge cases",
    ]
    lines = head + ["\t".join(COLUMNS)] + ["\t".join(r) for r in OUT]
    out = ROOT / "tests" / "fixtures" / "constellations.tsv"
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(OUT)} rows")


if __name__ == "__main__":
    main()
