"""Generate independent fixtures for inverse frame functions."""

from __future__ import annotations

import argparse
import importlib.util
import math
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "tests/data/frame_inverses.tsv"
EPS = 2.0**-52
TAU = 2.0 * math.pi
VERSION = "1.0"
ROWS: list[list[str]] = []


def _load_formulas() -> object:
    path = pathlib.Path(__file__).with_name("formulas.py")
    spec = importlib.util.spec_from_file_location("formulas", path)
    if spec is None or spec.loader is None:
        sys.exit("gen_frame_inverses: cannot load formulas.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


fm = _load_formulas()
mp.mp.dps = 40


def _wrap(x: mp.mpf) -> mp.mpf:
    return mp.fmod(mp.fmod(x, 2 * mp.pi) + 2 * mp.pi, 2 * mp.pi)


def _values() -> list[tuple[float, float]]:
    special = [
        (0.0, 0.0),
        (1e-12, 0.4),
        (TAU - 1e-12, -0.4),
        (0.7, math.pi / 2),
        (2.1, -math.pi / 2),
        (math.pi, 0.0),
        (4.2, 1.2),
        (5.4, -1.2),
    ]
    return special + [((i * 2.399963229728653) % TAU, -1.45 + i * (2.9 / 31)) for i in range(32)]


def _add(
    function: str,
    args: tuple[float, float, float],
    variant: str,
    oracle: mp.mpf,
    x: float,
    *,
    period: bool = False,
    conditioning: float = 1.0,
) -> None:
    tol = 1e-14 + 8 * EPS / max(conditioning, 1e-16)
    ROWS.append(
        [
            function,
            *(repr(v) for v in args),
            variant,
            repr(float(oracle)),
            repr(tol),
            "tau" if period else "-",
            repr(float(x)),
            "-",
        ]
    )


def _inverse_ecliptic(ra: mp.mpf, dec: mp.mpf, obl: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    x = mp.cos(dec) * mp.cos(ra)
    y = mp.cos(dec) * mp.sin(ra) * mp.cos(obl) + mp.sin(dec) * mp.sin(obl)
    z = mp.sin(dec) * mp.cos(obl) - mp.cos(dec) * mp.sin(ra) * mp.sin(obl)
    return _wrap(mp.atan2(y, x)), mp.atan2(z, mp.sqrt(x * x + y * y))


def _inverse_horizontal(az: mp.mpf, alt: mp.mpf, lat: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    x, y, z = mp.cos(alt) * mp.cos(az), mp.cos(alt) * mp.sin(az), mp.sin(alt)
    sd = mp.cos(lat) * x + mp.sin(lat) * z
    ch = -mp.sin(lat) * x + mp.cos(lat) * z
    return _wrap(mp.atan2(-y, ch)), mp.atan2(sd, mp.sqrt(y * y + ch * ch))


def _row_error(function: str, args: tuple[float, float, float], name: str) -> None:
    ROWS.append(
        [function, *(repr(v) for v in args), name, "-", "-", "-", "-", f"InvalidInput:{name}"]
    )


def _make_rows() -> None:
    epsilons = [0.0, 0.409, 1.5, -1.5]
    for i, (ra, dec) in enumerate(_values()):
        obl = epsilons[i % len(epsilons)]
        for variant, index in (("longitude", 0), ("latitude", 1)):
            o_pair = _inverse_ecliptic(*(mp.mpf(v) for v in (ra, dec, obl)))
            # Route S applies the independent forward rotation of formulas.py.
            s_pair = fm.ecl_to_eq_s(o_pair[0], o_pair[1], mp.mpf(obl))
            if abs(dec) < math.pi / 2:
                delta_ra = abs(s_pair[0] - ra)
                assert min(delta_ra, abs(2 * mp.pi - delta_ra)) < mp.mpf("1e-30")
            assert abs(s_pair[1] - dec) < mp.mpf("1e-35")
            c, s = math.cos(obl), math.sin(obl)
            vec = np.array(
                [math.cos(dec) * math.cos(ra), math.cos(dec) * math.sin(ra), math.sin(dec)]
            )
            rot = np.array([[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]])
            xx, yy, zz = rot @ vec
            xp = float(
                (math.atan2(yy, xx) % TAU) if index == 0 else math.atan2(zz, math.hypot(xx, yy))
            )
            _add(
                "equatorial_to_ecliptic",
                (ra, dec, obl),
                variant,
                o_pair[index],
                xp,
                period=index == 0,
                conditioning=math.cos(float(o_pair[1])),
            )

    latitudes = [0.0, 0.409, 1.5, -1.5]
    for i, (az, alt) in enumerate(_values()):
        lat = latitudes[i % len(latitudes)]
        pair = _inverse_horizontal(*(mp.mpf(v) for v in (az, alt, lat)))
        # Route S uses the independent forward function in formulas.py.
        back = fm.eq_to_hor_s(pair[0], pair[1], mp.mpf(lat))
        assert abs(back[1] - alt) < mp.mpf("1e-30")
        if abs(alt) < math.pi / 2:
            delta_az = abs(back[0] - az)
            assert min(delta_az, abs(2 * mp.pi - delta_az)) < mp.mpf("1e-30")
        c = math.cos(lat)
        local = np.array(
            [math.cos(alt) * math.cos(az), math.cos(alt) * math.sin(az), math.sin(alt)]
        )
        rot = np.array([[c, 0.0, math.sin(lat)], [0.0, 1.0, 0.0], [-math.sin(lat), 0.0, c]])
        xx, yy, zz = rot @ local
        hx, dec = (math.atan2(-yy, zz) % TAU), math.atan2(xx, math.hypot(yy, zz))
        for variant, index in (("hour_angle", 0), ("declination", 1)):
            _add(
                "horizontal_to_equatorial",
                (az, alt, lat),
                variant,
                pair[index],
                (hx, dec)[index],
                period=index == 0,
                conditioning=math.cos(float(pair[1])),
            )

    for i in range(30):
        hour = -math.pi + i * (TAU / 30)
        dec = -1.4 + (i % 15) * 0.2
        lat = [-1.5, -0.409, 0.0, 0.409, 1.5][i % 5]
        h, d, p = (mp.mpf(v) for v in (hour, dec, lat))
        o = mp.atan2(
            mp.sin(h) * mp.cos(p), mp.sin(p) * mp.cos(d) - mp.cos(p) * mp.sin(d) * mp.cos(h)
        )
        x = math.atan2(
            math.sin(hour) * math.cos(lat),
            math.sin(lat) * math.cos(dec) - math.cos(lat) * math.sin(dec) * math.cos(hour),
        )
        _add("parallactic_angle", (hour, dec, lat), "angle", o, x)

    _row_error("equatorial_to_ecliptic", (math.nan, 0.0, 0.0), "right_ascension")
    _row_error("horizontal_to_equatorial", (0.0, math.inf, 0.0), "altitude")
    _row_error("parallactic_angle", (0.0, 0.0, 2.0), "latitude")


def main() -> None:
    """Generate the frame inverse fixture."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    _make_rows()
    header = [
        f"# generator: tools/oracle/gen_frame_inverses.py {VERSION}; python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}; date {date}",
        f"# rows: {len(ROWS)}; route O: mpmath at 40 digits; route S: inverse checked by forward formulas; route X: numpy float64 rotation",
        "# C9 frame bound: 1e-14 rad + 8 eps / cos(latitude-type output); angles reduced modulo tau",
        "# columns: function a1 a2 a3 variant o tol period x error; error: - or InvalidInput:<name>",
        "function\ta1\ta2\ta3\tvariant\to\ttol\tperiod\tx\terror",
    ]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(header + ["\t".join(row) for row in ROWS]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
