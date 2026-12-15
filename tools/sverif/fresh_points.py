"""Generate disjoint release verification references without calling the library."""
from __future__ import annotations

import argparse
import csv
import datetime as dt
import importlib.util
import math
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
def load(name: str) -> ModuleType:
    """Import one authorized oracle module without running its CLI."""
    spec = importlib.util.spec_from_file_location(name, ROOT / f"tools/oracle/{name}.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module

# Reuse the oracle's numerical context and optional mpmath dependency.
mp = load("formulas").mp
# The authorized oracle expressions use floor division, removed by mpmath 1.4.
# Supply its mathematical definition locally without changing the oracle sources.
if not hasattr(mp.mpf, "__floordiv__"):
    mp.mpf.__floordiv__ = lambda self, other: mp.floor(self / other)

def points(modules: dict[str, ModuleType], add: Callable) -> None:
    """Evaluate three dates and fresh nonsingular directions."""
    gen, inv, pre = (modules[k] for k in ("gen_fixtures", "gen_frame_inverses", "gen_precession"))
    fm = gen.fm
    for index, jd in enumerate([2086295.125, 2451743.375, 2816394.625]):
        j, z = mp.mpf(jd), mp.mpf
        direction = [0.321 + index, -0.421 + index / 4, 0.407]
        a, b, c = map(z, direction)
        year, month, day = fm.calendar_date_o(j)
        add("julian_day", [year, month, float(day)], {"value": fm.julian_day_o(year, month,
            day)}, 4 * gen.EPS * jd)
        add("calendar_date", [jd], dict(zip(["year", "month", "day"], (year, month, day),
            strict=True)), 2 * gen.EPS * jd)
        for fn, sign in (("tt_from_ut1", 1), ("ut1_from_tt", -1)):
            add(fn, [jd, 71.3], {"value": j + sign * z(71.3) / 86400}, 2 * gen.EPS * jd)
        add("mean_obliquity", [jd], {"value": fm.rad(fm.mean_obliquity_deg(j))})
        add("nutation", [jd], dict(zip(["longitude", "obliquity"], map(fm.rad,
            fm.nutation_deg(j)), strict=True)))
        add("greenwich_mean_sidereal_time", [jd], {"hour_angle": fm.rad(fm.gmst_deg(j))}, 1e-11)
        add("greenwich_apparent_sidereal_time", [jd, jd], {"hour_angle": fm.gast_rad(j, j)}, 1e-11)
        for field, value in fm.sun_o(j).items():
            add("sun_position", [jd], {field: value}, 2e-13 if field == "distance" else 1e-11)
        moon = fm.moon_o(j)
        for field, value in moon.items():
            add("moon_position", [jd], {field: value}, gen.MOON_TOL[field])
        add("moon_illumination", [jd], fm.illumination_o(j), 2e-10)
        for fn, oracle, fields in (
            ("ecliptic_to_equatorial", fm.ecl_to_eq_o, ["right_ascension", "declination"]),
            ("equatorial_to_horizontal", fm.eq_to_hor_o, ["azimuth", "altitude"]),
            ("equatorial_to_ecliptic", vars(inv)["_inverse_ecliptic"], ["longitude", "latitude"]),
            ("horizontal_to_equatorial", vars(inv)["_inverse_horizontal"], ["hour_angle",
                "declination"])):
            add(fn, direction, dict(zip(fields, oracle(a, b, c), strict=True)))
        add("parallactic_angle", direction, {"value": mp.atan2(mp.sin(a),
            mp.tan(c)*mp.cos(b)-mp.sin(b)*mp.cos(a))})
        add("angular_separation", [*direction[:2], 2.19, 0.71], {"value": fm.separation_o(a, b,
            z(2.19), z(0.71))})
        add("geocentric_observer", [float(b), 123.4], dict(zip(["rho_sin", "rho_cos"],
            fm.observer_o(b, z(123.4)), strict=True)), 1e-15)
        top = [float(a), float(b), 384123.4, 0.62, 123.4, 1.73]
        add("topocentric_equatorial", top, dict(zip(["right_ascension", "declination"],
            fm.topocentric_o(*map(z, top)), strict=True)))
        for fn, oracle in (("refraction_from_apparent", fm.refraction_apparent_o),
            ("refraction_from_true", fm.refraction_true_o)):
            h = [-2 * math.pi / 180 + 1e-9, 0.371, math.pi / 2 - 1e-9][index]
            value = oracle(z(h), z(987.6), z(7.3))
            add(fn, [h, 987.6, 7.3], {"value": value}, 1e-17 + 64 * gen.EPS * float(value))
        add("phase_angle", [float(a), 149123456, 384123], {"value": fm.phase_angle_o(a,
            z(149123456), z(384123))})
        add("illuminated_fraction", [float(a)], {"value": mp.cos(a / 2)**2}, 4e-16)
        limb = [float(a), float(b), 2.19, 0.71]
        add("bright_limb_angle", limb, {"bright_limb_angle": fm.limb_o(*map(z, limb))})
        add("precess_equatorial", [float(a), float(b), 2451545, jd], dict(zip(["right_ascension",
            "declination"], pre.precess_o(float(a), float(b), 2451545, jd), strict=True)))
        for fn, oracle, fields in (("equatorial_to_galactic", pre.gal_o, ["longitude",
            "latitude"]), ("galactic_to_equatorial", pre.gal_inv_o, ["right_ascension",
                "declination"])):
            add(fn, direction[:2], dict(zip(fields, oracle(float(a), float(b)), strict=True)))
        searches(modules, add, jd, index)
        extras(modules, add, jd, index)
def searches(modules: dict[str, ModuleType], add: Callable, jd: float, index: int) -> None:
    """Evaluate independent event searches with prescribed bounds."""
    fm = modules["gen_fixtures"].fm
    aps, sea, lunar, solar = (modules[k] for k in ("gen_moon_apsides", "gen_seasons",
        "gen_lunar_eclipse", "gen_solar_eclipse"))
    j, z = mp.mpf(jd), mp.mpf
    q, root, _ = fm.next_quarter_o(j)
    add("next_moon_quarter", [jd], {"quarter": q, "jd_tt": root}, 1e-8)
    for is_apsis, fn in ((True, "next_moon_apsis"), (False, "next_moon_node")):
        root, rising, slope = aps.event(j, apsis=is_apsis)
        add(fn, [jd], {"jd_tt": root}, float(z("1e-8") + z("1e-11") / slope))
        add(fn, [jd], {"perigee" if is_apsis else "ascending": int(rising)})
        if is_apsis:
            add(fn, [jd], {"distance": fm.moon_o(root)["distance"]}, 1e-6)
    target = 0.27 + index
    root, _ = sea.roots(jd, target)
    add("next_solar_longitude", [jd, target], {"value": root}, 1e-8)
    for fn, module, fields, bounds in (
        ("next_lunar_eclipse", lunar, ["kind", "jd_tt", "separation", "umbral_magnitude",
            "penumbral_magnitude"], [0, 1e-8, 1e-10, 1e-8, 1e-8]),
        ("next_solar_eclipse", solar, ["kind", "jd_tt", "axis_distance"], [0, 1e-8, 1e-9])):
        for field, value, tol in zip(fields, module.eclipse(j, module.BACKENDS[0]), bounds,
            strict=True):
            add(fn, [jd], {field: value}, tol)
    add("lunar_shadow_radii", [jd], dict(zip(["umbra", "penumbra"], lunar.geometry(j,
        lunar.BACKENDS[0])[2:], strict=True)), 1e-10)
def extras(modules: dict[str, ModuleType], add: Callable, jd: float, index: int) -> None:
    """Evaluate calendar, local coordinates, and hourly-crossing compositions."""
    gen = modules["gen_fixtures"]
    fm, z = gen.fm, mp.mpf
    j, tt, lat, lon = z(jd), z(jd) + z(71.3) / 86400, z(0.63), z(-1.23)
    year, month, day = fm.calendar_date_o(j)
    n = fm.jdn(year, month, int(day))
    add("day_of_week", [jd], {"value": (n + 1) % 7}, 0)
    add("day_of_year", [year, month, int(day)], {"value": n - fm.jdn(year, 1, 1) + 1}, 0)
    y = 1777 + index * 221
    century = y // 100
    epact = (8 + century // 4 - century + (8 * century + 13) // 25 + 11 * (y % 19)) % 30
    paschal = 44 - epact + 30 * int(44 - epact < 21)
    paschal -= int(epact == 24 or (epact == 25 and y % 19 > 10))
    sunday = paschal + 7 - (fm.jdn(y, 3, 1) + paschal) % 7
    add("gregorian_easter", [y], {"month": 3 if sunday <= 31 else 4,
        "day": sunday if sunday <= 31 else sunday - 31}, 0)
    add("jd_from_unix", [1234567.89 + index],
        {"value": z("2440587.5") + z(1234567.89 + index) / 86400}, 4 * gen.EPS * jd)
    add("unix_from_jd", [jd], {"value": (j - z("2440587.5")) * 86400}, 4 * gen.EPS * jd * 86400)
    sun, moon = fm.sun_o(tt), fm.moon_o(tt)
    gast = fm.gast_rad(j, tt)
    ha = fm.wrap_tau(gast + lon - sun["right_ascension"])
    add("sun_hour_angle", [jd, 71.3, float(lon)], {"hour_angle": ha}, 1e-11)
    add("sun_horizontal", [jd, 71.3, float(lat), float(lon)], dict(zip(["azimuth", "altitude"],
        fm.eq_to_hor_o(ha, sun["declination"], lat), strict=True)), 1e-11)
    t = fm.centuries(j)
    l0 = z("280.46646") + z("36000.76983") * t + z("0.0003032") * t*t
    psi, deps = fm.nutation_deg(j)
    eq = fm.rad(psi) * mp.cos(fm.rad(fm.mean_obliquity_deg(j) + deps))
    add("equation_of_time", [jd],
        {"value": fm.wrap_pi(fm.rad(l0 - z("0.0057183")) - fm.sun_o(j)["right_ascension"] + eq)},
            2e-11)
    top = fm.topocentric_o(moon["right_ascension"], moon["declination"], moon["distance"], lat,
        z(123.4), gast + lon)
    local = [jd, 71.3, float(lat), float(lon), 123.4]
    add("moon_topocentric", local, dict(zip(["right_ascension", "declination"], top,
        strict=True)), 3e-10)
    add("moon_horizontal", local, dict(zip(["azimuth", "altitude"],
        fm.eq_to_hor_o(gast + lon - top[0], top[1], lat), strict=True)), 3e-10)
    for kind in range(4):
        target = float(mp.pi * kind / 2)
        root, _ = modules["gen_seasons"].roots(float(fm.julian_day_o(y, 1, z(1))), target)
        add("equinox_solstice", [y, kind], {"value": root}, 1e-8)
    fixed = [jd, 71.3, float(lat), float(lon), 1.23, 0.321, -0.01]
    for fn, prefix, body, inputs in (("rise_transit_set", "", fm.fixed_body(z(1.23), z(0.321),
        z(-0.01)), fixed), ("sun_rise_set", "", fm.sun_body("rise_set"), fixed[:4]),
            ("moon_rise_set", "", fm.moon_body, fixed[:4]), *[("twilight", k + "/",
                fm.sun_body(k), fixed[:4]) for k in ("civil", "nautical", "astronomical")]):
        before = len(gen.ROWS)
        result = fm.events_o(*map(z, inputs[:4]), body)
        assert gen.event_rows(fn, prefix, inputs, result, body)
        genrows = gen.ROWS[before:]
        for row in genrows:
            rowsink(add, row)
def rowsink(add: Callable, row: list[str]) -> None:
    """Forward event values; missing crossings are reported separately."""
    assert row[9] == "-", "fresh equatorial cases must contain all three events"
    add(row[0], [float(v) for v in row[2:9] if v != "-"], {row[1]: mp.mpf(row[10])}, float(row[12]))
def boundary_points(modules: dict[str, ModuleType], add: Callable) -> None:
    """Evaluate exact f64 join neighbors and singular directions independently."""
    fm = modules["gen_fixtures"].fm
    for join in (1900.0, 1920.0, 1941.0, 1961.0, 1986.0, 2005.0, 2050.0, 2150.0):
        for year in (math.nextafter(join, -math.inf), math.nextafter(join, math.inf)):
            value = fm.delta_t_o(mp.mpf(year))
            add("delta_t", [year], {"value": value}, 1e-12 * max(abs(float(value)), 100))
    for edge in (0.0, math.pi):
        for angle in (edge, math.nextafter(edge, math.pi / 2)):
            add("illuminated_fraction", [angle], {"value": mp.cos(mp.mpf(angle) / 2)**2}, 4e-16)
            add("phase_angle", [angle, 149123457.0, 384127.0],
                {"value": fm.phase_angle_o(mp.mpf(angle), mp.mpf(149123457), mp.mpf(384127))})
    for edge in (-math.pi / 2, math.pi / 2):
        for latitude in (edge, math.nextafter(edge, 0.0)):
            inputs = [0.731, latitude, 0.401]
            add("ecliptic_to_equatorial", inputs, dict(zip(
                ["right_ascension", "declination"], fm.ecl_to_eq_o(*map(mp.mpf, inputs)),
                strict=True)), 1e-14)
    for edge in (-2 * math.pi / 180, math.pi / 2):
        for altitude in (edge, math.nextafter(edge, 0.0)):
            for name, oracle in (("refraction_from_apparent", fm.refraction_apparent_o),
                ("refraction_from_true", fm.refraction_true_o)):
                value = oracle(mp.mpf(altitude), mp.mpf(987.3), mp.mpf(7.1))
                add(name, [altitude, 987.3, 7.1], {"value": value},
                    1e-17 + 64 * modules["gen_fixtures"].EPS * abs(float(value)))

def extreme_points(modules: dict[str, ModuleType], add: Callable) -> None:
    """Evaluate signed finite extremes and adjacent endpoints of the remaining arguments."""
    gen = modules["gen_fixtures"]
    fm, z = gen.fm, mp.mpf
    lo, hi = 2451545.0 - 365250.0, 2451545.0 + 365250.0
    edges = [lo, math.nextafter(lo, math.inf), math.nextafter(hi, -math.inf), hi]
    for jd in edges:
        j = z(jd)
        add("mean_obliquity", [jd], {"value": fm.rad(fm.mean_obliquity_deg(j))})
        add("nutation", [jd], dict(zip(["longitude", "obliquity"], map(fm.rad,
            fm.nutation_deg(j)), strict=True)))
        add("greenwich_mean_sidereal_time", [jd], {"hour_angle": fm.rad(fm.gmst_deg(j))}, 1e-11)
        add("greenwich_apparent_sidereal_time", [jd, jd], {"hour_angle": fm.gast_rad(j, j)}, 1e-11)
        for field, value in fm.sun_o(j).items():
            add("sun_position", [jd], {field: value}, 2e-13 if field == "distance" else 1e-11)
        for field, value in fm.moon_o(j).items():
            add("moon_position", [jd], {field: value}, 100 * gen.MOON_TOL[field])
        add("moon_illumination", [jd], fm.illumination_o(j), 2e-10)
        for fn, sign in (("tt_from_ut1", 1), ("ut1_from_tt", -1)):
            for offset in (-1e6, 1e6):
                add(fn, [jd, offset], {"value": j + sign * z(offset) / 86400},
                    2 * gen.EPS * jd)
    half = math.pi / 2
    for lat in (-half, math.nextafter(-half, 0.0), math.nextafter(half, 0.0), half):
        for height in (-500.0, 0.0, 9000.0):
            add("geocentric_observer", [lat, height], dict(zip(["rho_sin", "rho_cos"],
                fm.observer_o(z(lat), z(height)), strict=True)), 1e-15)
        for fn, oracle, fields in (
            ("equatorial_to_galactic", modules["gen_precession"].gal_o, ["longitude", "latitude"]),
            ("galactic_to_equatorial", modules["gen_precession"].gal_inv_o,
                ["right_ascension", "declination"])):
            add(fn, [0.3125, lat], dict(zip(fields, oracle(0.3125, lat), strict=True)))
        add("angular_separation", [0.3125, lat, 2.1875, -lat], {"value": fm.separation_o(
            z(0.3125), z(lat), z(2.1875), z(-lat))})

def main() -> None:
    """Write float64 references and reject input collisions with the seed fixture."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    args = parser.parse_args()
    if args.upstream_src:
        parser.error("SKIPPED: upstream adapter unavailable; omit --upstream-src for route O")
    modules = {name: load(name) for name in ("gen_fixtures", "gen_frame_inverses",
        "gen_precession", "gen_moon_apsides", "gen_seasons", "gen_lunar_eclipse",
        "gen_solar_eclipse", "gen_sun_local", "gen_moon_local")}
    gen = modules["gen_fixtures"]
    fm = gen.fm
    with (ROOT / "tests/fixtures/values.tsv").open() as stream:
        old = list(csv.DictReader((s for s in stream if not s.startswith("#")), delimiter="\t"))
    occupied = {(r["function"], tuple(float(r[f"a{i}"]) for i in range(1,
        8) if r[f"a{i}"] != "-")) for r in old}
    rows = []
    def add(fn: str, inputs: list, values: dict, tol: float = 1e-14) -> None:
        for field, value in values.items():
            period = "tau" if field in {"right_ascension", "longitude", "azimuth",
                                        "hour_angle", "apparent_longitude",
                                            "bright_limb_angle"} else "-"
            bound = 0 if field in {"year", "month", "quarter", "kind", "perigee",
                "ascending"} else tol
            rows.append([fn, field, *[format(float(v), ".17g") for v in inputs],
                         *["-"] * (7 - len(inputs)), "-", format(float(value), ".17g"),
                         mp.nstr(value, 40), str(bound), period, "-"])
    points(modules, add)
    before_boundary = len(rows)
    boundary_points(modules, add)
    extreme_points(modules, add)
    # Seed-covered exact endpoints retain their original independent reference.
    rows[before_boundary:] = [r for r in rows[before_boundary:]
        if (r[0], tuple(float(v) for v in r[2:9] if v != "-")) not in occupied]
    for year in (1899.875, 1900.125, 1919.875, 1920.125, 1940.875, 1941.125, 1960.875, 1961.125,
        1985.875, 1986.125, 2004.875, 2005.125, 2049.875, 2050.125, 2149.875, 2150.125):
        value = fm.delta_t_o(mp.mpf(year))
        add("delta_t", [year], {"value": value}, 1e-12 * max(abs(float(value)), 100))
    largest = float.fromhex("0x1.fffffffffffffp+1023")
    add("phase_angle_extreme", [2.2, largest, largest], {"value": fm.phase_angle_o(mp.mpf(2.2),
        mp.mpf(largest), mp.mpf(largest))})
    assert all((r[0], tuple(float(v) for v in r[2:9] if v != "-")) not in occupied for r in rows)
    header = (f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(dt.UTC).date()} "
              f"mpmath {mp.__version__} upstream none")
    output = ROOT / "tests/sverif/generated/fresh_points.tsv"
    output.write_text("\n".join([header,
        "# precision: 40 digits; f64 only; route O; upstream SKIPPED", "\t".join(gen.COLUMNS),
            *["\t".join(r) for r in rows]]) + "\n")
if __name__ == "__main__":
    main()
