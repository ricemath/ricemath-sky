"""Generate solar local rows with mpmath O/S and a numpy float64 mirror X."""

import argparse
import importlib.util
import pathlib
import sys

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("formulas", ROOT / "tools/oracle/formulas.py")
if SPEC is None or SPEC.loader is None:
    sys.exit("Cannot load formulas.py")
fm = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fm)
mp.mp.dps = 40


def signed(value: mp.mpf) -> mp.mpf:
    """Reduce an angle to (-pi, pi]."""
    value = fm.wrap_tau(value)
    return value - 2 * mp.pi if value > mp.pi else value


def solar(jd: np.float64) -> tuple:
    """Evaluate the stated solar and nutation series in float64."""
    n = np
    t = (jd - 2451545) / 36525
    c = np.float64

    def rad(v: np.float64) -> np.float64:
        return v * np.pi / 180

    l0 = c("280.46646") + c("36000.76983") * t + c("0.0003032") * t**2
    m = rad(c("357.52911") + c("35999.05029") * t - c("0.0001537") * t**2)
    centre = (c("1.914602") - c("0.004817") * t - c("0.000014") * t**2) * n.sin(m)
    centre += (c("0.019993") - c("0.000101") * t) * n.sin(2 * m)
    centre += c("0.000289") * n.sin(3 * m)
    om = rad(c("125.04") - c("1934.136") * t)
    lon = rad(l0 + centre - c("0.00569") - c("0.00478") * n.sin(om))
    eps0 = rad((c("84381.448") - c("46.8150") * t - c("0.00059") * t**2
                + c("0.001813") * t**3) / 3600)
    eps = eps0 + rad(c("0.00256") * n.cos(om))
    ra = n.arctan2(n.cos(eps) * n.sin(lon), n.cos(lon)) % (2 * n.pi)
    dec = n.arctan2(n.sin(eps) * n.sin(lon), n.hypot(n.cos(lon), n.cos(eps) * n.sin(lon)))
    om = rad(c("125.04452") - c("1934.136261") * t + c("0.0020708") * t**2
             + t**3 / 450000)
    sl = rad(c("280.4665") + c("36000.7698") * t)
    ml = rad(c("218.3165") + c("481267.8813") * t)
    psi = (-c("17.20") * n.sin(om) - c("1.32") * n.sin(2 * sl)
           - c("0.23") * n.sin(2 * ml) + c("0.21") * n.sin(2 * om))
    deps = (c("9.20") * n.cos(om) + c("0.57") * n.cos(2 * sl)
            + c("0.10") * n.cos(2 * ml) - c("0.09") * n.cos(2 * om))
    return rad(l0 - c("0.0057183")), ra, dec, rad(psi / 3600) * n.cos(eps0 + rad(deps / 3600))


def row(function: str, variant: str, args: list, oracle: mp.mpf = 0,
        mirror: float = 0, *, error: str = "-", tol: float = 2e-11) -> str:
    """Serialize one replay row, preserving exact float64 arguments."""
    period = "tau" if variant in ("azimuth", "hour_angle") else "-"
    return "\t".join([function, variant, *[repr(float(a)) for a in args],
                      *["-"] * (7 - len(args)), error, repr(float(oracle)),
                      mp.nstr(oracle, 30), repr(tol), period, repr(float(mirror))])


def main() -> None:
    """Write reproducible rows and check the independent sidereal relation."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    dates = [float(fm.jdn(y, m, 1)) - 0.5 for y in (1000, 2026) for m in range(1, 13)]
    dates += [float(fm.jdn(3000, 1, 1)) - 0.5 + k / 2 for k in range(12)]
    dates += [2451545.0 + k * 15.5 for k in range(24)]
    rows = []
    for jd in dates:
        j = mp.mpf(jd)
        t = fm.centuries(j)
        l0 = mp.mpf("280.46646") + mp.mpf("36000.76983") * t + mp.mpf("0.0003032") * t**2
        psi, deps = fm.nutation_deg(j)
        eq = fm.rad(psi) * mp.cos(fm.rad(fm.mean_obliquity_deg(j) + deps))
        e = signed(fm.rad(l0 - mp.mpf("0.0057183")) - fm.sun_o(j)["right_ascension"] + eq)
        s = signed(fm.gast_rad(j, j) - fm.sun_o(j)["right_ascension"]
                   - fm.rad(fm.gmst_deg(j) - l0 + mp.mpf("0.0057183")))
        assert abs(signed(e - s)) < mp.mpf("1e-30")
        lon, ra, _, eqx = solar(np.float64(jd))
        rows.append(row("equation_of_time", "value", [jd], e, signed(lon - ra + eqx)))
    for k in range(40):
        jd = dates[k] + (k % 4) / 4
        dt = 0.0 if k < 12 else 69.0
        lat = [-np.pi / 2, 0.0, 0.7, np.pi / 2][k % 4]
        lon = [-np.pi, np.pi, 0.0, 1.2][k % 4]
        tt = jd + dt / 86400
        sun = fm.sun_o(mp.mpf(tt))
        ha = fm.wrap_tau(fm.gast_rad(mp.mpf(jd), mp.mpf(tt)) + mp.mpf(lon) - sun["right_ascension"])
        _, ra, dec, eqx = solar(np.float64(tt))
        hx = (fm.x_gmst(jd) + eqx + lon - ra) % (2 * np.pi)
        rows.append(row("sun_hour_angle", "hour_angle", [jd, dt, lon], ha, hx,
                        tol=1e-11 + 8 * 2**-52 * (1 + abs(0.9856 * (jd - 2451545))) * np.pi / 180))
        o = fm.eq_to_hor_o(ha, sun["declination"], mp.mpf(lat))
        x = fm.x_eq_to_hor(float(hx), float(dec), lat)
        for v, a, b in zip(("azimuth", "altitude"), o, x, strict=True):
            rows.append(row("sun_horizontal", v, [jd, dt, lat, lon], a, b, tol=1e-11 + 8 * 2**-52 * (1 + abs(0.9856 * (jd - 2451545)))
                            * np.pi / 180 + 8 * 2**-52 / max(float(mp.cos(o[1])), 1e-16)))
    bad = [float("nan"), float("inf"), -float("inf")]
    for function, args, names, limits in [
        ("equation_of_time", [2451545.0], ["jd_tt"], [2086294.0]),
        ("sun_hour_angle", [2451545.0, 0.0, 0.0], ["jd_ut1", "delta_t", "longitude"],
         [2086294.0, 1000001.0, None]),
        ("sun_horizontal", [2451545.0, 0.0, 0.0, 0.0], 
         ["jd_ut1", "delta_t", "latitude", "longitude"], [2086294.0, 1000001.0, 1.6, None]),
    ]:
        for i, (name, limit) in enumerate(zip(names, limits, strict=True)):
            for value in [*bad, *([] if limit is None else [limit])]:
                a = args.copy()
                a[i] = value
                rows.append(row(function, "value", a, error=f"InvalidInput:{name}"))
        if len(args) > 1:
            rows.append(row(function, "value", [2816795.0, 1.0, *args[2:]],
                            error="InvalidInput:jd_tt"))
    header = (f"# generator: tools/oracle/gen_sun_local.py 1.0; python {sys.version.split()[0]}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}\n"
              "# O: mpmath 40 digits; S: GAST - alpha - mean sidereal angle; X: float64 mirror\n"
              "# C9: E 2e-11 rad; Sun 1e-11 + frame conditioning + sidereal rounding; |y-o| <= tol\n"
              "# X: |y-x| <= tol + |x-o|; o_dec: 30 digits; errors name first bad argument\n"
              "function\tvariant\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\to_dec\ttol\tperiod\tx\n")
    (ROOT / "tests/data/sun_local.tsv").write_text(
        header + "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
