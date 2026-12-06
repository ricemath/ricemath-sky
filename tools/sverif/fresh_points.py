"""Generate disjoint release verification references without calling the library."""
from __future__ import annotations

import argparse
import csv
import datetime as dt
import importlib.util
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def load(name: str) -> object:
    """Import one authorized oracle module without running its CLI."""
    spec = importlib.util.spec_from_file_location(name, ROOT / f"tools/oracle/{name}.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def points(gen, inv, pre, aps, sea, lunar, solar, add) -> None:
    """Evaluate three dates and fresh nonsingular directions."""
    fm, mp = gen.fm, gen.mp
    for index, jd in enumerate([2086295.125, 2451743.375, 2816394.625]):
        j, z = mp.mpf(jd), mp.mpf
        direction = [0.321 + index, -0.421 + index / 4, 0.407]
        a, b, c = map(z, direction)
        year, month, day = fm.calendar_date_o(j)
        add("julian_day", [year, month, float(day)], {"value": fm.julian_day_o(year, month, day)}, 4 * gen.EPS * jd)
        add("calendar_date", [jd], dict(zip(["year", "month", "day"], (year, month, day), strict=True)), 2 * gen.EPS * jd)
        for fn, sign in [("tt_from_ut1", 1), ("ut1_from_tt", -1)]:
            add(fn, [jd, 71.3], {"value": j + sign * z(71.3) / 86400}, 2 * gen.EPS * jd)
        add("mean_obliquity", [jd], {"value": fm.rad(fm.mean_obliquity_deg(j))})
        add("nutation", [jd], dict(zip(["longitude", "obliquity"], map(fm.rad, fm.nutation_deg(j)), strict=True)))
        add("greenwich_mean_sidereal_time", [jd], {"hour_angle": fm.rad(fm.gmst_deg(j))}, 1e-11)
        add("greenwich_apparent_sidereal_time", [jd, jd], {"hour_angle": fm.gast_rad(j, j)}, 1e-11)
        for field, value in fm.sun_o(j).items():
            add("sun_position", [jd], {field: value}, 2e-13 if field == "distance" else 1e-11)
        moon = fm.moon_o(j)
        for field, value in moon.items():
            add("moon_position", [jd], {field: value}, 1e-6 if field == "distance" else 3e-10)
        add("moon_illumination", [jd], fm.illumination_o(j), 2e-10)
        for fn, oracle, fields in [
            ("ecliptic_to_equatorial", fm.ecl_to_eq_o, ["right_ascension", "declination"]),
            ("equatorial_to_horizontal", fm.eq_to_hor_o, ["azimuth", "altitude"]),
            ("equatorial_to_ecliptic", getattr(inv, "_inverse_ecliptic"), ["longitude", "latitude"]),
            ("horizontal_to_equatorial", getattr(inv, "_inverse_horizontal"), ["hour_angle", "declination"])]:
            add(fn, direction, dict(zip(fields, oracle(a, b, c), strict=True)))
        add("parallactic_angle", direction, {"value": mp.atan2(mp.sin(a), mp.tan(c)*mp.cos(b)-mp.sin(b)*mp.cos(a))})
        add("angular_separation", [*direction[:2], 2.19, 0.71], {"value": fm.separation_o(a, b, z(2.19), z(0.71))})
        add("geocentric_observer", [float(b), 123.4], dict(zip(["rho_sin", "rho_cos"], fm.observer_o(b, z(123.4)), strict=True)), 1e-15)
        top = [float(a), float(b), 384123.4, 0.62, 123.4, 1.73]
        add("topocentric_equatorial", top, dict(zip(["right_ascension", "declination"], fm.topocentric_o(*map(z, top)), strict=True)))
        for fn, oracle in [("refraction_from_apparent", fm.refraction_apparent_o), ("refraction_from_true", fm.refraction_true_o)]:
            h = [-2 * math.pi / 180 + 1e-9, 0.371, math.pi / 2 - 1e-9][index]
            value = oracle(z(h), z(987.6), z(7.3))
            add(fn, [h, 987.6, 7.3], {"value": value}, 1e-17 + 64 * gen.EPS * float(value))
        add("phase_angle", [float(a), 149123456, 384123], {"value": fm.phase_angle_o(a, z(149123456), z(384123))})
        add("illuminated_fraction", [float(a)], {"value": mp.cos(a / 2)**2}, 4e-16)
        limb = [float(a), float(b), 2.19, 0.71]
        add("bright_limb_angle", limb, {"bright_limb_angle": fm.limb_o(*map(z, limb))})
        add("precess_equatorial", [float(a), float(b), 2451545, jd], dict(zip(["right_ascension", "declination"], pre.precess_o(float(a), float(b), 2451545, jd), strict=True)))
        for fn, oracle, fields in [("equatorial_to_galactic", pre.gal_o, ["longitude", "latitude"]), ("galactic_to_equatorial", pre.gal_inv_o, ["right_ascension", "declination"])]:
            add(fn, direction[:2], dict(zip(fields, oracle(float(a), float(b)), strict=True)))
        searches(fm, mp, aps, sea, lunar, solar, add, j, jd, index)
        extras(gen, add, j, jd, index)

def searches(fm, mp, aps, sea, lunar, solar, add, j, jd, index) -> None:
    """Evaluate independent event searches with prescribed bounds."""
    z = mp.mpf
    q, root, _ = fm.next_quarter_o(j)
    add("next_moon_quarter", [jd], {"quarter": q, "jd_tt": root}, 1e-8)
    for is_apsis, fn in [(True, "next_moon_apsis"), (False, "next_moon_node")]:
        root, rising, slope = aps.event(j, apsis=is_apsis)
        add(fn, [jd], {"jd_tt": root}, float(z("1e-8") + z("1e-11") / slope))
        add(fn, [jd], {"perigee" if is_apsis else "ascending": int(rising)})
        if is_apsis:
            add(fn, [jd], {"distance": fm.moon_o(root)["distance"]}, 1e-6)
    target = 0.27 + index
    root, _ = sea.roots(jd, target)
    add("next_solar_longitude", [jd, target], {"value": root}, 1e-8)
    for fn, module, fields, bounds in [
        ("next_lunar_eclipse", lunar, ["kind", "jd_tt", "separation", "umbral_magnitude", "penumbral_magnitude"], [0, 1e-8, 1e-10, 1e-8, 1e-8]),
        ("next_solar_eclipse", solar, ["kind", "jd_tt", "axis_distance"], [0, 1e-8, 1e-9])]:
        for field, value, tol in zip(fields, module.eclipse(j, module.BACKENDS[0]), bounds, strict=True):
            add(fn, [jd], {field: value}, tol)
    add("lunar_shadow_radii", [jd], dict(zip(["umbra", "penumbra"], lunar.geometry(j, lunar.BACKENDS[0])[2:], strict=True)), 1e-10)

def main() -> None:
    """Write float64 references and reject input collisions with the seed fixture."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    args = parser.parse_args()
    if args.upstream_src:
        parser.error("SKIPPED: upstream adapter unavailable; omit --upstream-src for route O")
    gen = load("gen_fixtures")
    fm, mp = gen.fm, gen.mp
    inv, pre = load("gen_frame_inverses"), load("gen_precession")
    aps, sea = load("gen_moon_apsides"), load("gen_seasons")
    lunar, solar = load("gen_lunar_eclipse"), load("gen_solar_eclipse")
    load("gen_sun_local")
    load("gen_moon_local")
    # gen_calendar requires python-dateutil, which is not an authorized reference source.
    rows = []

    def add(fn: str, inputs: list, values: dict, tol: float = 1e-14) -> None:
        for field, value in values.items():
            period = "tau" if field in {"right_ascension", "longitude", "azimuth",
                                        "hour_angle", "apparent_longitude", "bright_limb_angle"} else "-"
            bound = 0 if field in {"year", "month", "quarter", "kind", "perigee", "ascending"} else tol
            rows.append([fn, field, *[format(float(v), ".17g") for v in inputs],
                         *["-"] * (7 - len(inputs)), "-", format(float(value), ".17g"),
                         mp.nstr(value, 40), str(bound), period, "-"])

    points(gen, inv, pre, aps, sea, lunar, solar, add)
    for year in [1899.875, 1900.125, 1919.875, 1920.125, 1940.875, 1941.125, 1960.875, 1961.125, 1985.875, 1986.125, 2004.875, 2005.125, 2049.875, 2050.125, 2149.875, 2150.125]:
        value = fm.delta_t_o(mp.mpf(year))
        add("delta_t", [year], {"value": value}, 1e-12 * max(abs(float(value)), 100))
    largest = float.fromhex("0x1.fffffffffffffp+1023")
    add("phase_angle_extreme", [2.2, largest, largest], {"value": fm.phase_angle_o(mp.mpf(2.2), mp.mpf(largest), mp.mpf(largest))})
    with (ROOT / "tests/fixtures/values.tsv").open() as stream:
        old = list(csv.DictReader((s for s in stream if not s.startswith("#")), delimiter="\t"))
    occupied = {(r["function"], tuple(float(r[f"a{i}"]) for i in range(1, 8) if r[f"a{i}"] != "-")) for r in old}
    assert all((r[0], tuple(float(v) for v in r[2:9] if v != "-")) not in occupied for r in rows)
    header = f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(dt.UTC).date()} mpmath {mp.__version__} upstream none"
    output = ROOT / "tests/sverif/generated/fresh_points.tsv"
    output.write_text("\n".join([header, "# precision: 40 digits; f64 only; route O; upstream SKIPPED", "\t".join(gen.COLUMNS), *["\t".join(r) for r in rows]]) + "\n")


if __name__ == "__main__":
    main()
