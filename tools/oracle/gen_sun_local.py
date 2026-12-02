"""Generate solar local rows with mpmath O/S and a numpy float64 mirror X."""

import argparse
import importlib.util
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



def solar(mirror_dates: np.ndarray) -> tuple:
    """Evaluate the solar and nutation series together in float64 for both date sets."""
    t = (mirror_dates - 2451545) / 36525
    c = np.float64

    l0 = c("280.46646") + c("36000.76983") * t + c("0.0003032") * t**2
    m = np.deg2rad(c("357.52911") + c("35999.05029") * t - c("0.0001537") * t**2)
    centre = (c("1.914602") - c("0.004817") * t - c("0.000014") * t**2) * np.sin(m)
    centre += (c("0.019993") - c("0.000101") * t) * np.sin(2 * m)
    centre += c("0.000289") * np.sin(3 * m)
    om = np.deg2rad(c("125.04") - c("1934.136") * t)
    lon = np.deg2rad(l0 + centre - c("0.00569") - c("0.00478") * np.sin(om))
    eps0 = np.deg2rad((c("84381.448") - c("46.8150") * t - c("0.00059") * t**2
                + c("0.001813") * t**3) / 3600)
    eps = eps0 + np.deg2rad(c("0.00256") * np.cos(om))
    ra = np.arctan2(np.cos(eps) * np.sin(lon), np.cos(lon)) % (2 * np.pi)
    dec = np.arctan2(np.sin(eps) * np.sin(lon), np.hypot(np.cos(lon), np.cos(eps) * np.sin(lon)))
    om = np.deg2rad(c("125.04452") - c("1934.136261") * t + c("0.0020708") * t**2
             + t**3 / 450000)
    sl = np.deg2rad(c("280.4665") + c("36000.7698") * t)
    ml = np.deg2rad(c("218.3165") + c("481267.8813") * t)
    psi = (-c("17.20") * np.sin(om) - c("1.32") * np.sin(2 * sl)
           - c("0.23") * np.sin(2 * ml) + c("0.21") * np.sin(2 * om))
    deps = (c("9.20") * np.cos(om) + c("0.57") * np.cos(2 * sl)
            + c("0.10") * np.cos(2 * ml) - c("0.09") * np.cos(2 * om))
    mean_lon = np.deg2rad(l0 - c("0.0057183"))
    eqx = np.deg2rad(psi / 3600) * np.cos(eps0 + np.deg2rad(deps / 3600))
    return mean_lon, ra, dec, eqx


def main() -> None:
    """Write reproducible rows and check the independent sidereal relation."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    dates = [float(fm.jdn(y, m, 1)) - 0.5 for y in (1000, 2026) for m in range(1, 13)]
    dates += [float(fm.jdn(3000, 1, 1)) - 0.5 + k / 2 for k in range(12)]
    dates += [2451545.0 + k * 15.5 for k in range(24)]
    # Evaluate both date sets together; numpy keeps route X in float64.
    local_dates = [dates[k] + (k % 4) / 4 for k in range(40)]
    delta_times = [0.0 if k < 12 else 69.0 for k in range(40)]
    mirror_dates = np.array(dates + [jd + dt / 86400
                                    for jd, dt in zip(local_dates, delta_times, strict=True)])
    mean_lon, ra, dec, eqx = solar(mirror_dates)
    rows = []
    for k, jd in enumerate(dates):
        j = mp.mpf(jd)
        t = fm.centuries(j)
        l0 = mp.mpf("280.46646") + mp.mpf("36000.76983") * t + mp.mpf("0.0003032") * t**2
        psi, deps = fm.nutation_deg(j)
        eq = fm.rad(psi) * mp.cos(fm.rad(fm.mean_obliquity_deg(j) + deps))
        e = fm.wrap_pi(fm.rad(l0 - mp.mpf("0.0057183")) - fm.sun_o(j)["right_ascension"] + eq)
        s = fm.wrap_pi(fm.gast_rad(j, j) - fm.sun_o(j)["right_ascension"]
                   - fm.rad(fm.gmst_deg(j) - l0 + mp.mpf("0.0057183")))
        assert abs(fm.wrap_pi(e - s)) < mp.mpf("1e-30")
        rows.append(("equation_of_time", "value", [jd],
                     (e, fm.wrap_pi(mean_lon[k] - ra[k] + eqx[k]), 2e-11), "-"))
    for k in range(40):
        jd, dt = local_dates[k], delta_times[k]
        lat = [-np.pi / 2, 0.0, 0.7, np.pi / 2][k % 4]
        lon = [-np.pi, np.pi, 0.0, 1.2][k % 4]
        tt = jd + dt / 86400
        sun = fm.sun_o(mp.mpf(tt))
        ha = fm.wrap_tau(fm.gast_rad(mp.mpf(jd), mp.mpf(tt)) + mp.mpf(lon) - sun["right_ascension"])
        i = len(dates) + k
        hx = (fm.x_gmst(jd) + eqx[i] + lon - ra[i]) % (2 * np.pi)
        tol = 1e-11 + 8 * 2**-52 * (1 + abs(0.9856 * (jd - 2451545))) * np.pi / 180
        rows.append(("sun_hour_angle", "hour_angle", [jd, dt, lon], (ha, hx, tol), "-"))
        o = fm.eq_to_hor_o(ha, sun["declination"], mp.mpf(lat))
        x = fm.x_eq_to_hor(float(hx), float(dec[i]), lat)
        for v, a, b in zip(("azimuth", "altitude"), o, x, strict=True):
            bound = tol + 8 * 2**-52 / max(float(mp.cos(o[1])), 1e-16)
            rows.append(("sun_horizontal", v, [jd, dt, lat, lon], (a, b, bound), "-"))
    bad = [float("nan"), float("inf"), -float("inf")]
    for function, args, names, limits in (
        ("equation_of_time", [2451545.0], ["jd_tt"], [2086294.0]),
        ("sun_hour_angle", [2451545.0, 0.0, 0.0], ["jd_ut1", "delta_t", "longitude"],
         [2086294.0, 1000001.0, None]),
        ("sun_horizontal", [2451545.0, 0.0, 0.0, 0.0],
         ["jd_ut1", "delta_t", "latitude", "longitude"], [2086294.0, 1000001.0, 1.6, None]),
    ):
        for i, (name, limit) in enumerate(zip(names, limits, strict=True)):
            for value in (*bad, *(() if limit is None else (limit,))):
                a = args.copy()
                a[i] = value
                rows.append((function, "value", a, (0, 0, 2e-11), f"InvalidInput:{name}"))
        if len(args) > 1:
            rows.append((function, "value", [2816795.0, 1.0, *args[2:]],
                         (0, 0, 2e-11), "InvalidInput:jd_tt"))
    header = (f"# generator: tools/oracle/gen_sun_local.py 1.0; python {sys.version.split()[0]}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}\n"
              "# O: mpmath 40 digits; S: GAST - alpha - mean sidereal angle; X: float64 mirror\n"
              "# C9: E 2e-11 rad; Sun 1e-11 + conditioning + sidereal rounding; |y-o| <= tol\n"
              "# X: |y-x| <= tol + |x-o|; o_dec: 30 digits; errors name first bad argument\n"
              "function\tvariant\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\to_dec\ttol\tperiod\tx\n")
    # Serialize exact float64 arguments and high-precision oracle values once.
    lines = ["\t".join([function, variant, *[repr(float(a)) for a in args],
                        *["-"] * (7 - len(args)), error, repr(float(oracle)),
                        mp.nstr(oracle, 30), repr(tol),
                        "tau" if variant in ("azimuth", "hour_angle") else "-",
                        repr(float(mirror))])
             for function, variant, args, (oracle, mirror, tol), error in rows]
    (ROOT / "tests/data/sun_local.tsv").write_text(
        header + "\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(40):
        main()
