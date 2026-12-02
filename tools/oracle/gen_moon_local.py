"""Generate lunar local O (40 digits) and independent float64 X composition rows."""

import argparse
import importlib.util
import itertools
import pathlib
import sys

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("formulas", ROOT / "tools/oracle/formulas.py")
if SPEC is None or SPEC.loader is None:
    sys.exit("Cannot load formulas.py")
fm = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fm)
mp = fm.mp


def mirror(jd: float, dt: float) -> tuple:
    """Evaluate the lunar and frame series entirely in numpy float64."""
    t = np.float64((jd + dt / 86400 - 2451545) / 36525)
    coefficients = (
        (218.3164477, 481267.88123421, -0.0015786, 1 / 538841, -1 / 65194000),
        (297.8501921, 445267.1114034, -0.0018819, 1 / 545868, -1 / 113065000),
        (357.5291092, 35999.0502909, -0.0001536, 1 / 24490000),
        (134.9633964, 477198.8675055, 0.0087414, 1 / 69699, -1 / 14712000),
        (93.2720950, 483202.0175233, -0.0036539, -1 / 3526000, 1 / 863310000),
        (119.75, 131.849), (53.09, 479264.290), (313.45, 481266.484))
    lp, d, m, lunar_m, f, a1, a2, a3 = (
        np.deg2rad(np.polynomial.polynomial.polyval(t, c) % 360) for c in coefficients)
    e = 1 - 0.002516 * t - 0.0000074 * t**2
    lr, b = np.array(fm.LR_TERMS), np.array(fm.B_TERMS)
    arguments = np.array([d, m, lunar_m, f])
    sl = np.sum(lr[:, 4] * e**np.abs(lr[:, 1]) * np.sin(lr[:, :4] @ arguments))
    sr = np.sum(lr[:, 5] * e**np.abs(lr[:, 1]) * np.cos(lr[:, :4] @ arguments))
    sb = np.sum(b[:, 4] * e**np.abs(b[:, 1]) * np.sin(b[:, :4] @ arguments))
    sl += 3958 * np.sin(a1) + 1962 * np.sin(lp - f) + 318 * np.sin(a2)
    sb += (-2235 * np.sin(lp) + 382 * np.sin(a3) + 175 * np.sin(a1 - f)
           + 175 * np.sin(a1 + f) + 127 * np.sin(lp - lunar_m) - 115 * np.sin(lp + lunar_m))
    om, solar, lunar = np.deg2rad([
        125.04452 - 1934.136261 * t + 0.0020708 * t**2 + t**3 / 450000,
        280.4665 + 36000.7698 * t, 218.3165 + 481267.8813 * t])
    psi = (-17.20 * np.sin(om) - 1.32 * np.sin(2 * solar)
           - 0.23 * np.sin(2 * lunar) + 0.21 * np.sin(2 * om)) / 3600
    deps = (9.20 * np.cos(om) + 0.57 * np.cos(2 * solar)
            + 0.10 * np.cos(2 * lunar) - 0.09 * np.cos(2 * om)) / 3600
    eps = np.deg2rad((84381.448 - 46.8150 * t - 0.00059 * t**2 + 0.001813 * t**3)
                    / 3600 + deps)
    ra, dec = fm.x_ecl_to_eq(float(lp + np.deg2rad(sl / 1e6 + psi)),
                           float(np.deg2rad(sb / 1e6)), float(eps))
    return ra, dec, 385000.56 + sr / 1000, fm.x_gmst(jd) + np.deg2rad(psi) * np.cos(eps)


def local_x(body: tuple, observer: tuple) -> tuple:
    """Subtract ellipsoidal observer vector in the equatorial frame, then rotate."""
    ra, dec, distance, gast = body
    lat, lon, height = observer
    lst = gast + lon
    e2 = (1 / 298.257) * (2 - 1 / 298.257)
    n = 6378.14 / np.sqrt(1 - e2 * np.sin(lat)**2)
    radius = (n + height / 1000) * np.cos(lat)
    vector = distance * np.array([np.cos(dec) * np.cos(ra), np.cos(dec) * np.sin(ra),
                                  np.sin(dec)])
    vector -= [radius * np.cos(lst), radius * np.sin(lst),
               (n * (1 - e2) + height / 1000) * np.sin(lat)]
    ra = float(np.arctan2(vector[1], vector[0]) % (2 * np.pi))
    dec = float(np.arctan2(vector[2], np.hypot(vector[0], vector[1])))
    return ra, dec, *fm.x_eq_to_hor(float(lst - ra), dec, lat)


def main() -> None:
    """Write the full date/observer grid plus named input and check-order errors."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    lines = [(f"# generator: tools/oracle/gen_moon_local.py 1.0; date {date}; "
             f"python {sys.version.split()[0]}; mpmath {mp.__version__}; numpy {np.__version__}"),
             "# O: mpmath 40 digits, serialized to 30; X: numpy float64 vector subtraction",
             "# C9: Moon 2e-10 rad + 1e-10 rad declination, propagated by 1/(1-a/r).",
             "# Parallax term: 1e-14 rad; frame/sidereal: 1e-14 + 8 eps (1+0.9856|d|) deg.",
             "# RA/azimuth conditioning: divide directional bound by |cos(dec/alt)|.",
             "# |y-O| and |y-X| <= tol; cyclic differences modulo 2 pi; no refraction.",
             "function\tvariant\tjd_ut1\tdelta_t\tlatitude\tlongitude\theight_m\terror\to\tx\ttol\tperiod"]
    rows = []
    for date_value in np.linspace(fm.jdn(1950, 1, 1) - 0.5, fm.jdn(2050, 1, 1) - 0.5, 30):
        jd = float(date_value)
        tt = mp.mpf(jd) + mp.mpf(69) / 86400
        moon = fm.moon_o(tt)
        gast = fm.gast_rad(mp.mpf(jd), tt)
        body = mirror(jd, 69.0)
        for lat_deg, lon_deg, height in itertools.product((-89, -45, 0, 30, 60, 89),
                                                  (-170, 0, 100), (0.0, 2000.0)):
            lat, lon = float(np.deg2rad(lat_deg)), float(np.deg2rad(lon_deg))
            args = [jd, 69.0, lat, lon, height]
            lst = gast + mp.mpf(lon)
            eq = fm.topocentric_o(moon["right_ascension"], moon["declination"],
                                  moon["distance"], mp.mpf(lat), mp.mpf(height), lst)
            oracle = (*eq, *fm.eq_to_hor_o(lst - eq[0], eq[1], mp.mpf(lat)))
            mirror_values = local_x(body, (lat, lon, height))
            bound = 3e-10 / (1 - (6378.14 + height / 1000) / float(moon["distance"]))
            bound += 1e-14 + 1e-14 + 8 * 2**-52 * (1 + 0.9856 * abs(jd - 2451545)) * np.pi / 180
            for i, variant in enumerate(("right_ascension", "declination", "azimuth", "altitude")):
                tol = bound / max(1e-16, abs(float(mp.cos(oracle[1 if i < 2 else 3]))))
                rows.append((i // 2, variant, args, "-", oracle[i], mirror_values[i], tol))
    errors = [(0, float("nan"), "jd_ut1"), (0, 2086294.0, "jd_ut1"),
              (1, float("inf"), "delta_t"), (1, 1000001.0, "delta_t"),
              (2, float("nan"), "latitude"), (2, 1.6, "latitude"),
              (3, -float("inf"), "longitude"), (4, float("nan"), "height_m"),
              (4, -10001.0, "height_m"), (4, 100001.0, "height_m")]
    for function in (0, 1):
        for index, value, name in errors:
            args = [2451545.0, 69.0, 0.0, 0.0, 0.0]
            args[index] = value
            rows.append((function, "error", args, name, 0, 0, 0))
        rows.extend([(function, "error", [2816795.0, 1.0, 0.0, 0.0, 0.0], "jd_tt", 0, 0, 0),
                     (function, "error", [2816795.0, 1.0, 0.0, 0.0, 100001.0],
                      "height_m", 0, 0, 0)])
    lines.extend("\t".join([("moon_topocentric", "moon_horizontal")[fn], variant,
                            *map(repr, args), error, mp.nstr(o, 30), repr(float(x)),
                            repr(float(tol)), "tau" if variant in ("right_ascension", "azimuth")
                            else "-"]) for fn, variant, args, error, o, x, tol in rows)
    (ROOT / "tests/data/moon_local.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
