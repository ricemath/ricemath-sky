"""The oracle of ricemath-sky: route O, route S and route X of every function of the plan.

Route O evaluates the model that the crate states (the formulas of the specs and of the stub
module docs) in mpmath at 40 digits. Route S is a second calculation in mpmath that does not
use the same formula (a rotation matrix for a formula of spherical trigonometry, the Kepler
equation for the equation of the centre of the Sun, a second and smaller lunar series, a
vector subtraction for the parallax, Python's own calendar for the Julian day, a Newton
iteration for an event that route O finds by bracketing). Route X is numpy float64 of the
textbook form of each formula: a coarse check. No route calls the code under test.

All angles inside this file are in degrees unless a name ends in `_rad`; the public results
(`*_o`, `*_s`, `*_x`) are in the units of the crate (radians, days, seconds, kilometres,
astronomical units).
"""

from __future__ import annotations

import datetime as dt

import mpmath as mp
import numpy as np

mp.mp.dps = 40

J2000 = mp.mpf(2451545)
DAYS_PER_CENTURY = mp.mpf(36525)
SECONDS_PER_DAY = mp.mpf(86400)
EARTH_RADIUS_KM = mp.mpf("6378.14")
FLATTENING = 1 / mp.mpf("298.257")
AU_KM = mp.mpf("149597870.7")
SUN_RISE_ALTITUDE = -mp.mpf(50) / 60
SUN_TWILIGHT = {"civil": mp.mpf(-6), "nautical": mp.mpf(-12), "astronomical": mp.mpf(-18)}


def rad(d: mp.mpf) -> mp.mpf:
    """Degrees to radians."""
    return d * mp.pi / 180


def deg(r: mp.mpf) -> mp.mpf:
    """Radians to degrees."""
    return r * 180 / mp.pi


def wrap_tau(r: mp.mpf) -> mp.mpf:
    """Reduce an angle in radians to [0, 2 pi)."""
    v = mp.fmod(r, 2 * mp.pi)
    return v + 2 * mp.pi if v < 0 else v


def wrap_pi(r: mp.mpf) -> mp.mpf:
    """Reduce an angle in radians to (-pi, pi]."""
    v = wrap_tau(r)
    return v - 2 * mp.pi if v > mp.pi else v


def centuries(jd: mp.mpf) -> mp.mpf:
    """Julian centuries of TT (or UT1) from J2000.0."""
    return (mp.mpf(jd) - J2000) / DAYS_PER_CENTURY


# ---------------------------------------------------------------- time


def jdn(year: int, month: int, day: int) -> int:
    """Return the Julian day number (noon) of a proleptic Gregorian date, exact integers."""
    a = (14 - month) // 12
    y = year + 4800 - a
    m = month + 12 * a - 3
    return day + (153 * m + 2) // 5 + 365 * y + y // 4 - y // 100 + y // 400 - 32045


def days_in_month(year: int, month: int) -> int:
    """Return the days of a month of the proleptic Gregorian calendar."""
    if month == 2:
        leap = year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)
        return 29 if leap else 28
    return 30 if month in (4, 6, 9, 11) else 31


def julian_day_o(year: int, month: int, day: mp.mpf) -> mp.mpf:
    """Route O: JD = JDN(year, month, floor(day)) - 1/2 + (day - floor(day))."""
    d = int(mp.floor(day))
    return mp.mpf(jdn(year, month, d)) - mp.mpf("0.5") + (mp.mpf(day) - d)


def julian_day_s(year: int, month: int, day: mp.mpf) -> mp.mpf:
    """Route S: Python's proleptic Gregorian ordinal (years 1 .. 9999).

    The year is shifted by 400-year cycles.
    """
    shift = 0
    while year + 400 * shift < 1:
        shift += 1
    d = int(mp.floor(day))
    ordinal = dt.date(year + 400 * shift, month, d).toordinal()
    return mp.mpf(ordinal) + mp.mpf("1721424.5") - 146097 * shift + (mp.mpf(day) - d)


def calendar_date_o(jd: mp.mpf) -> tuple[int, int, mp.mpf]:
    """Route O: the inverse integer algorithm with floor division."""
    z = int(mp.floor(jd + mp.mpf("0.5")))
    f = jd + mp.mpf("0.5") - z
    a = z + 32044
    b = (4 * a + 3) // 146097
    c = a - 146097 * b // 4
    d = (4 * c + 3) // 1461
    e = c - 1461 * d // 4
    m = (5 * e + 2) // 153
    day = e - (153 * m + 2) // 5 + 1
    month = m + 3 - 12 * (m // 10)
    year = 100 * b + d - 4800 + m // 10
    return year, month, day + f


def calendar_date_s(jd: mp.mpf) -> tuple[int, int, mp.mpf]:
    """Route S: Python's date.fromordinal (shifted by 400-year cycles)."""
    z = int(mp.floor(jd + mp.mpf("0.5")))
    f = jd + mp.mpf("0.5") - z
    ordinal = z - 1721425
    shift = 0
    while ordinal + 146097 * shift < 1:
        shift += 1
    date = dt.date.fromordinal(ordinal + 146097 * shift)
    return date.year - 400 * shift, date.month, date.day + f


DELTA_T_SEGMENTS = [
    (1900, 1920, 1900, ["-2.79", "1.494119", "-0.0598939", "0.0061966", "-0.000197"]),
    (1920, 1941, 1920, ["21.20", "0.84493", "-0.076100", "0.0020936"]),
    (1941, 1961, 1950, ["29.07", "0.407", "-1/233", "1/2547"]),
    (1961, 1986, 1975, ["45.45", "1.067", "-1/260", "-1/718"]),
    (1986, 2005, 2000, [
        "63.86", "0.3345", "-0.060374", "0.0017275", "0.000651814", "0.00002373599",
    ]),
    (2005, 2050, 2000, ["62.92", "0.32217", "0.005589"]),
]


def coef(text: str) -> mp.mpf:
    """Return a coefficient written as a decimal or as 1/n."""
    if text.startswith(("1/", "-1/")):
        sign = -1 if text.startswith("-") else 1
        return sign / mp.mpf(text.split("/")[1])
    return mp.mpf(text)


def delta_t_o(year: mp.mpf) -> mp.mpf:
    """Route O: the delta-T rule of the crate, in seconds (power sums)."""
    y = mp.mpf(year)
    u = (y - 1820) / 100
    parabola = -20 + 32 * u * u
    for lo, hi, t0, cs in DELTA_T_SEGMENTS:
        if lo <= y < hi:
            t = y - t0
            return mp.fsum(coef(c) * t**i for i, c in enumerate(cs))
    if 2050 <= y < 2150:
        return parabola - mp.mpf("0.5628") * (2150 - y)
    return parabola


def delta_t_s(year: mp.mpf) -> mp.mpf:
    """Route S: the same rule by Horner steps, from the highest power down."""
    y = mp.mpf(year)
    for lo, hi, t0, cs in DELTA_T_SEGMENTS:
        if lo <= y < hi:
            t = y - t0
            acc = mp.mpf(0)
            for c in reversed(cs):
                acc = acc * t + coef(c)
            return acc
    u = (y - 1820) / 100
    acc = 32 * u * u - 20
    if 2050 <= y < 2150:
        acc += mp.mpf("0.5628") * (y - 2150)
    return acc


# ---------------------------------------------------------------- frames


def mean_obliquity_deg(jd_tt: mp.mpf) -> mp.mpf:
    """Return the mean obliquity of the ecliptic (IAU 1980 polynomial), degrees."""
    t = centuries(jd_tt)
    arcsec = mp.mpf("84381.448") - mp.mpf("46.8150") * t - mp.mpf("0.00059") * t**2
    arcsec += mp.mpf("0.001813") * t**3
    return arcsec / 3600


def nutation_deg(jd_tt: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Return the nutation in longitude and in obliquity (the four-term series), degrees."""
    t = centuries(jd_tt)
    om = mp.mpf("125.04452") - mp.mpf("1934.136261") * t + mp.mpf("0.0020708") * t**2
    om += t**3 / 450000
    sl = mp.mpf("280.4665") + mp.mpf("36000.7698") * t
    ml = mp.mpf("218.3165") + mp.mpf("481267.8813") * t
    s, c = mp.sin, mp.cos
    dpsi = (
        mp.mpf("-17.20") * s(rad(om))
        - mp.mpf("1.32") * s(rad(2 * sl))
        - mp.mpf("0.23") * s(rad(2 * ml))
        + mp.mpf("0.21") * s(rad(2 * om))
    )
    deps = (
        mp.mpf("9.20") * c(rad(om))
        + mp.mpf("0.57") * c(rad(2 * sl))
        + mp.mpf("0.10") * c(rad(2 * ml))
        - mp.mpf("0.09") * c(rad(2 * om))
    )
    return dpsi / 3600, deps / 3600


def ecl_to_eq_o(lon: mp.mpf, lat: mp.mpf, obl: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Route O (radians in and out): the spherical trigonometry form of the crate."""
    x = mp.cos(lat) * mp.cos(lon)
    y = mp.sin(lon) * mp.cos(lat) * mp.cos(obl) - mp.sin(lat) * mp.sin(obl)
    z = mp.sin(lat) * mp.cos(obl) + mp.cos(lat) * mp.sin(obl) * mp.sin(lon)
    return wrap_tau(mp.atan2(y, x)), mp.atan2(z, mp.sqrt(x * x + y * y))


def rot_x(v: mp.matrix, a: mp.mpf) -> mp.matrix:
    """Rotate the vector v about the x axis by the angle a (frame rotation by -a)."""
    m = mp.matrix([[1, 0, 0], [0, mp.cos(a), -mp.sin(a)], [0, mp.sin(a), mp.cos(a)]])
    return m * v


def unit(lon: mp.mpf, lat: mp.mpf) -> mp.matrix:
    """Return the unit vector of a longitude and a latitude (radians)."""
    return mp.matrix([mp.cos(lat) * mp.cos(lon), mp.cos(lat) * mp.sin(lon), mp.sin(lat)])


def angles(v: mp.matrix) -> tuple[mp.mpf, mp.mpf]:
    """Return the longitude in [0, 2 pi) and the latitude of a vector."""
    return wrap_tau(mp.atan2(v[1], v[0])), mp.atan2(v[2], mp.sqrt(v[0] ** 2 + v[1] ** 2))


def ecl_to_eq_s(lon: mp.mpf, lat: mp.mpf, obl: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Route S: the rotation of the ecliptic unit vector about the x axis by the obliquity."""
    return angles(rot_x(unit(lon, lat), obl))


def eq_to_hor_o(ha: mp.mpf, dec: mp.mpf, lat: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Route O: azimuth from the north towards the east, and the altitude (atan2 forms)."""
    x = mp.sin(dec) * mp.cos(lat) - mp.cos(dec) * mp.sin(lat) * mp.cos(ha)
    y = -mp.cos(dec) * mp.sin(ha)
    z = mp.sin(lat) * mp.sin(dec) + mp.cos(lat) * mp.cos(dec) * mp.cos(ha)
    return wrap_tau(mp.atan2(y, x)), mp.atan2(z, mp.sqrt(x * x + y * y))


def eq_to_hor_s(ha: mp.mpf, dec: mp.mpf, lat: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Route S: rotation matrices.

    Local frame: x south, y west, z zenith; then az = atan2(-y, -x).
    """
    v = unit(ha, dec)
    a = mp.pi / 2 - lat
    m = mp.matrix([[mp.cos(a), 0, -mp.sin(a)], [0, 1, 0], [mp.sin(a), 0, mp.cos(a)]])
    w = m * v
    az = wrap_tau(mp.atan2(-w[1], -w[0]))
    return az, mp.atan2(w[2], mp.sqrt(w[0] ** 2 + w[1] ** 2))


def gmst_deg(jd_ut1: mp.mpf) -> mp.mpf:
    """Return the Greenwich mean sidereal time (IAU 1982 rule), degrees in [0, 360)."""
    d = mp.mpf(jd_ut1) - J2000
    t = d / DAYS_PER_CENTURY
    th = mp.mpf("280.46061837") + mp.mpf("360.98564736629") * d
    th += mp.mpf("0.000387933") * t**2 - t**3 / 38710000
    return mp.fmod(mp.fmod(th, 360) + 360, 360)


def gmst_s(jd_ut1: mp.mpf) -> mp.mpf:
    """Route S of the sidereal time: the same rule with the day split as the crate splits it."""
    d = mp.mpf(jd_ut1) - J2000
    di = mp.floor(d)
    t = d / DAYS_PER_CENTURY
    th = mp.mpf("280.46061837") + 360 * (d - di) + mp.mpf("0.98564736629") * d
    th += mp.mpf("0.000387933") * t**2 - t**3 / 38710000
    return wrap_tau(rad(th))


def gast_rad(jd_ut1: mp.mpf, jd_tt: mp.mpf) -> mp.mpf:
    """Return the apparent sidereal time: GMST + dpsi cos(eps0 + deps), radians in [0, 2 pi)."""
    dpsi, deps = nutation_deg(jd_tt)
    eps = mean_obliquity_deg(jd_tt) + deps
    return wrap_tau(rad(gmst_deg(jd_ut1) + dpsi * mp.cos(rad(eps))))


def separation_o(ra1: mp.mpf, d1: mp.mpf, ra2: mp.mpf, d2: mp.mpf) -> mp.mpf:
    """Route O: the atan2 (Vincenty) form."""
    da = ra2 - ra1
    num = mp.hypot(
        mp.cos(d2) * mp.sin(da), mp.cos(d1) * mp.sin(d2) - mp.sin(d1) * mp.cos(d2) * mp.cos(da)
    )
    den = mp.sin(d1) * mp.sin(d2) + mp.cos(d1) * mp.cos(d2) * mp.cos(da)
    return mp.atan2(num, den)


def separation_s(ra1: mp.mpf, d1: mp.mpf, ra2: mp.mpf, d2: mp.mpf) -> mp.mpf:
    """Route S: twice the arcsine of half the chord of the two unit vectors."""
    u, v = unit(ra1, d1), unit(ra2, d2)
    chord = mp.sqrt(sum((u[i] - v[i]) ** 2 for i in range(3)))
    return 2 * mp.asin(chord / 2)


# ---------------------------------------------------------------- Sun


def sun_o(jd_tt: mp.mpf) -> dict[str, mp.mpf]:
    """Route O: the Sun of the crate (equation of the centre series, degrees inside)."""
    t = centuries(jd_tt)
    l0 = mp.mpf("280.46646") + mp.mpf("36000.76983") * t + mp.mpf("0.0003032") * t**2
    m = mp.mpf("357.52911") + mp.mpf("35999.05029") * t - mp.mpf("0.0001537") * t**2
    e = mp.mpf("0.016708634") - mp.mpf("0.000042037") * t - mp.mpf("0.0000001267") * t**2
    c = (mp.mpf("1.914602") - mp.mpf("0.004817") * t - mp.mpf("0.000014") * t**2) * mp.sin(rad(m))
    c += (mp.mpf("0.019993") - mp.mpf("0.000101") * t) * mp.sin(rad(2 * m))
    c += mp.mpf("0.000289") * mp.sin(rad(3 * m))
    true_lon = l0 + c
    nu = m + c
    r = mp.mpf("1.000001018") * (1 - e * e) / (1 + e * mp.cos(rad(nu)))
    om = mp.mpf("125.04") - mp.mpf("1934.136") * t
    app = true_lon - mp.mpf("0.00569") - mp.mpf("0.00478") * mp.sin(rad(om))
    eps = mean_obliquity_deg(jd_tt) + mp.mpf("0.00256") * mp.cos(rad(om))
    ra, dec = ecl_to_eq_o(rad(app), mp.mpf(0), rad(eps))
    return {
        "true_longitude": wrap_tau(rad(true_lon)),
        "apparent_longitude": wrap_tau(rad(app)),
        "distance": r,
        "right_ascension": ra,
        "declination": dec,
    }


def sun_s(jd_tt: mp.mpf) -> dict[str, mp.mpf]:
    """Route S: the Kepler equation of the mean orbit (no equation of the centre series)."""
    t = centuries(jd_tt)
    l0 = mp.mpf("280.46646") + mp.mpf("36000.76983") * t + mp.mpf("0.0003032") * t**2
    m = rad(mp.mpf("357.52911") + mp.mpf("35999.05029") * t - mp.mpf("0.0001537") * t**2)
    e = mp.mpf("0.016708634") - mp.mpf("0.000042037") * t - mp.mpf("0.0000001267") * t**2
    ea = mp.findroot(lambda x: x - e * mp.sin(x) - m, m)
    nu = 2 * mp.atan2(mp.sqrt(1 + e) * mp.sin(ea / 2), mp.sqrt(1 - e) * mp.cos(ea / 2))
    return {
        "true_longitude": wrap_tau(rad(l0) - m + nu),
        "distance": mp.mpf("1.000001018") * (1 - e * mp.cos(ea)),
    }


# ---------------------------------------------------------------- Moon

# The terms of the lunar series of the crate: D M M' F, the longitude coefficient (1e-6 degree,
# sine), the distance coefficient (1e-3 km, cosine). A term with M is multiplied by E,
# with 2M by E^2.
MOON_LR = """0 0 1 0 6288774 -20905355
2 0 -1 0 1274027 -3699111
2 0 0 0 658314 -2955968
0 0 2 0 213618 -569925
0 1 0 0 -185116 48888
0 0 0 2 -114332 -3149
2 0 -2 0 58793 246158
2 -1 -1 0 57066 -152138
2 0 1 0 53322 -170733
2 -1 0 0 45758 -204586
0 1 -1 0 -40923 -129620
1 0 0 0 -34720 108743
0 1 1 0 -30383 104755
2 0 0 -2 15327 10321
0 0 1 2 -12528 0
0 0 1 -2 10980 79661
4 0 -1 0 10675 -34782
0 0 3 0 10034 -23210
4 0 -2 0 8548 -21636
2 1 -1 0 -7888 24208
2 1 0 0 -6766 30824
1 0 -1 0 -5163 -8379
1 1 0 0 4987 -16675
2 -1 1 0 4036 -12831
2 0 2 0 3994 -10445
4 0 0 0 3861 -11650
2 0 -3 0 3665 14403
0 1 -2 0 -2689 -7003
2 0 -1 2 -2602 0
2 -1 -2 0 2390 10056
1 0 1 0 -2348 6322
2 -2 0 0 2236 -9884
0 1 2 0 -2120 5751
0 2 0 0 -2069 0
2 -2 -1 0 2048 -4950
2 0 1 -2 -1773 4130
2 0 0 2 -1595 0
4 -1 -1 0 1215 -3958
0 0 2 2 -1110 0
3 0 -1 0 -892 3258
2 1 1 0 -810 2616
4 -1 -2 0 759 -1897
0 2 -1 0 -713 -2117
2 2 -1 0 -700 2354
2 1 -2 0 691 0
2 -1 0 -2 596 0
4 0 1 0 549 -1423
0 0 4 0 537 -1117
4 -1 0 0 520 -1571
1 0 -2 0 -487 -1739
2 1 0 -2 -399 0
0 0 2 -2 -381 -4421
1 1 1 0 351 0
3 0 -2 0 -340 0
4 0 -3 0 330 0
2 -1 2 0 327 0
0 2 1 0 -323 1165
1 1 -1 0 299 0
2 0 3 0 294 0
2 0 -1 -2 0 8752"""

# D M M' F, the latitude coefficient (1e-6 degree, sine).
MOON_B = """0 0 0 1 5128122
0 0 1 1 280602
0 0 1 -1 277693
2 0 0 -1 173237
2 0 -1 1 55413
2 0 -1 -1 46271
2 0 0 1 32573
0 0 2 1 17198
2 0 1 -1 9266
0 0 2 -1 8822
2 -1 0 -1 8216
2 0 -2 -1 4324
2 0 1 1 4200
2 1 0 -1 -3359
2 -1 -1 1 2463
2 -1 0 1 2211
2 -1 -1 -1 2065
0 1 -1 -1 -1870
4 0 -1 -1 1828
0 1 0 1 -1794
0 0 0 3 -1749
0 1 -1 1 -1565
1 0 0 1 -1491
0 1 1 1 -1475
0 1 1 -1 -1410
0 1 0 -1 -1344
1 0 0 -1 -1335
0 0 3 1 1107
4 0 0 -1 1021
4 0 -1 1 833
0 0 1 -3 777
4 0 -2 1 671
2 0 0 -3 607
2 0 2 -1 596
2 -1 1 -1 491
2 0 -2 1 -451
0 0 3 -1 439
2 0 2 1 422
2 0 -3 -1 421
2 1 -1 1 -366
2 1 0 1 -351
4 0 0 1 331
2 -1 1 1 315
2 -2 0 -1 302
0 0 1 3 -283
2 1 1 -1 -229
1 1 0 -1 223
1 1 0 1 223
0 1 -2 -1 -220
2 1 -1 -1 -220
1 0 1 1 -185
2 -1 -2 -1 181
0 1 2 1 -177
4 0 -2 -1 176
4 -1 -1 -1 166
1 0 1 -1 -164
4 0 1 -1 132
1 0 -1 -1 -119
4 -1 0 -1 115
2 -2 0 1 107"""

LR_TERMS = [tuple(int(x) for x in line.split()) for line in MOON_LR.splitlines()]
B_TERMS = [tuple(int(x) for x in line.split()) for line in MOON_B.splitlines()]


def moon_arguments(t: mp.mpf) -> dict[str, mp.mpf]:
    """Return the fundamental arguments of the lunar series, degrees."""
    p = mp.mpf
    return {
        "Lp": p("218.3164477") + p("481267.88123421") * t - p("0.0015786") * t**2
        + t**3 / 538841 - t**4 / 65194000,
        "D": p("297.8501921") + p("445267.1114034") * t - p("0.0018819") * t**2
        + t**3 / 545868 - t**4 / 113065000,
        "M": p("357.5291092") + p("35999.0502909") * t - p("0.0001536") * t**2 + t**3 / 24490000,
        "Mp": p("134.9633964") + p("477198.8675055") * t + p("0.0087414") * t**2
        + t**3 / 69699 - t**4 / 14712000,
        "F": p("93.2720950") + p("483202.0175233") * t - p("0.0036539") * t**2
        - t**3 / 3526000 + t**4 / 863310000,
        "A1": p("119.75") + p("131.849") * t,
        "A2": p("53.09") + p("479264.290") * t,
        "A3": p("313.45") + p("481266.484") * t,
        "E": 1 - p("0.002516") * t - p("0.0000074") * t**2,
    }


def moon_sums(jd_tt: mp.mpf, *, reverse: bool = False) -> tuple[mp.mpf, mp.mpf, mp.mpf, dict]:
    """Return the sums of the lunar series (1e-6 degree, 1e-6 degree, 1e-3 km) and the arguments."""
    a = moon_arguments(centuries(jd_tt))
    d, m, mp_, f, e = a["D"], a["M"], a["Mp"], a["F"], a["E"]
    sl, sb, sr = [], [], []
    for cd, cm, cmp_, cf, kl, kr in LR_TERMS:
        arg = rad(cd * d + cm * m + cmp_ * mp_ + cf * f)
        w = e ** abs(cm)
        sl.append(kl * w * mp.sin(arg))
        sr.append(kr * w * mp.cos(arg))
    for cd, cm, cmp_, cf, kb in B_TERMS:
        arg = rad(cd * d + cm * m + cmp_ * mp_ + cf * f)
        sb.append(kb * e ** abs(cm) * mp.sin(arg))
    lp, a1, a2, a3 = a["Lp"], a["A1"], a["A2"], a["A3"]
    sl += [3958 * mp.sin(rad(a1)), 1962 * mp.sin(rad(lp - f)), 318 * mp.sin(rad(a2))]
    sb += [
        -2235 * mp.sin(rad(lp)),
        382 * mp.sin(rad(a3)),
        175 * mp.sin(rad(a1 - f)),
        175 * mp.sin(rad(a1 + f)),
        127 * mp.sin(rad(lp - mp_)),
        -115 * mp.sin(rad(lp + mp_)),
    ]
    if reverse:
        sl, sb, sr = sl[::-1], sb[::-1], sr[::-1]
    return mp.fsum(sl), mp.fsum(sb), mp.fsum(sr), a


def moon_o(jd_tt: mp.mpf, *, reverse: bool = False) -> dict[str, mp.mpf]:
    """Route O: the Moon of the crate."""
    sl, sb, sr, a = moon_sums(jd_tt, reverse=reverse)
    lon = a["Lp"] + sl / 1000000
    lat = sb / 1000000
    dist = mp.mpf("385000.56") + sr / 1000
    dpsi, deps = nutation_deg(jd_tt)
    app = lon + dpsi
    eps = mean_obliquity_deg(jd_tt) + deps
    ra, dec = ecl_to_eq_o(rad(app), rad(lat), rad(eps))
    return {
        "longitude": wrap_tau(rad(lon)),
        "latitude": rad(lat),
        "distance": dist,
        "parallax": mp.asin(EARTH_RADIUS_KM / dist),
        "apparent_longitude": wrap_tau(rad(app)),
        "right_ascension": ra,
        "declination": dec,
    }


def moon_s(jd_tt: mp.mpf) -> dict[str, mp.mpf]:
    """Route S: a second and smaller lunar series.

    Six longitude terms, four latitude terms and five parallax terms.

    It is accurate to some tenths of a degree only. The generator checks that route O is within
    0.5 degree (longitude), 0.3 degree (latitude) and 1500 km (distance) of it.
    """
    t = centuries(jd_tt)
    s = mp.sin
    p = mp.mpf

    def r(a: str, b: str) -> mp.mpf:
        return rad(p(a) + p(b) * t)

    lon = p("218.32") + p("481267.881") * t + p("6.29") * s(r("135.0", "477198.87"))
    lon += -p("1.27") * s(r("259.3", "-413335.36")) + p("0.66") * s(r("235.7", "890534.22"))
    lon += p("0.21") * s(r("269.9", "954397.74")) - p("0.19") * s(r("357.5", "35999.05"))
    lon += -p("0.11") * s(r("186.5", "966404.03"))
    lat = p("5.13") * s(r("93.3", "483202.02")) + p("0.28") * s(r("228.2", "960400.89"))
    lat += -p("0.28") * s(r("318.3", "6003.15")) - p("0.17") * s(r("217.6", "-407332.21"))
    c = mp.cos
    par = p("0.9508") + p("0.0518") * c(r("135.0", "477198.87")) + p("0.0095") * c(
        r("259.3", "-413335.36")
    )
    par += p("0.0078") * c(r("235.7", "890534.22")) + p("0.0028") * c(r("269.9", "954397.74"))
    return {
        "longitude": wrap_tau(rad(lon)),
        "latitude": rad(lat),
        "distance": EARTH_RADIUS_KM / mp.sin(rad(par)),
    }


# ---------------------------------------------------------------- parallax and refraction


def observer_o(lat: mp.mpf, height_m: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Route O: rho sin(phi'), rho cos(phi') in Earth equatorial radii."""
    ba = 1 - FLATTENING
    u = mp.atan2(ba * mp.sin(lat), mp.cos(lat))
    h = height_m / (EARTH_RADIUS_KM * 1000)
    return ba * mp.sin(u) + h * mp.sin(lat), mp.cos(u) + h * mp.cos(lat)


def observer_s(lat: mp.mpf, height_m: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Route S: the ellipse point by the prime vertical radius N, plus the height on the normal."""
    a = EARTH_RADIUS_KM * 1000
    e2 = FLATTENING * (2 - FLATTENING)
    n = a / mp.sqrt(1 - e2 * mp.sin(lat) ** 2)
    x = (n + height_m) * mp.cos(lat)
    z = (n * (1 - e2) + height_m) * mp.sin(lat)
    return z / a, x / a


def topocentric_o(*args: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Route O: the method of the crate, in the hour-angle frame (distances in units of dist).

    Arguments, in order: ra, dec, dist, lat, height, lst.
    x = cos(dec) cos(H) - rho cos(phi') s, y = cos(dec) sin(H), z = sin(dec) - rho sin(phi') s with
    s = a / dist and H = lst - ra; H' = atan2(y, x), ra' = lst - H', dec' = atan2(z, hypot(x, y)).
    """
    ra, dec, dist, lat, height, lst = args
    rs, rc = observer_o(lat, height)
    sp = EARTH_RADIUS_KM / dist
    h = lst - ra
    x = mp.cos(dec) * mp.cos(h) - rc * sp
    y = mp.cos(dec) * mp.sin(h)
    z = mp.sin(dec) - rs * sp
    return wrap_tau(lst - mp.atan2(y, x)), mp.atan2(z, mp.hypot(x, y))


def topocentric_s(*args: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Route S: the body vector minus the observer vector (kilometres).

    Arguments, in order: ra, dec, dist, lat, height, lst.
    """
    ra, dec, dist, lat, height, lst = args
    rs, rc = observer_s(lat, height)
    b = unit(ra, dec) * dist
    o = mp.matrix([rc * mp.cos(lst), rc * mp.sin(lst), rs]) * EARTH_RADIUS_KM
    return angles(b - o)


def refraction_apparent_o(h_rad: mp.mpf, p: mp.mpf, t: mp.mpf) -> mp.mpf:
    """Route O: the refraction from the apparent altitude (cotangent form, arcminutes)."""
    h = deg(h_rad)
    r = 1 / mp.tan(rad(h + mp.mpf("7.31") / (h + mp.mpf("4.4"))))
    r = max(r, mp.mpf(0)) * (p / 1010) * (283 / (273 + t))
    return rad(r / 60)


def refraction_true_o(h_rad: mp.mpf, p: mp.mpf, t: mp.mpf) -> mp.mpf:
    """Route O: the refraction from the true (airless) altitude (cotangent form, arcminutes)."""
    h = deg(h_rad)
    r = mp.mpf("1.02") / mp.tan(rad(h + mp.mpf("10.3") / (h + mp.mpf("5.11"))))
    r = max(r, mp.mpf(0)) * (p / 1010) * (283 / (273 + t))
    return rad(r / 60)


# ---------------------------------------------------------------- illumination


def phase_angle_o(elong: mp.mpf, r_km: mp.mpf, d_km: mp.mpf) -> mp.mpf:
    """Route O: i = atan2(R sin psi, delta - R cos psi)."""
    return mp.atan2(r_km * mp.sin(elong), d_km - r_km * mp.cos(elong))


def phase_angle_s(elong: mp.mpf, r_km: mp.mpf, d_km: mp.mpf) -> mp.mpf:
    """Route S: the angle at the Moon between the vectors to the Sun and to the Earth."""
    sun = mp.matrix([r_km, 0, 0])
    moon = mp.matrix([d_km * mp.cos(elong), d_km * mp.sin(elong), 0])
    a, b = sun - moon, -moon
    cr = a[0] * b[1] - a[1] * b[0]
    return mp.atan2(abs(cr), a[0] * b[0] + a[1] * b[1])


def limb_o(sra: mp.mpf, sdec: mp.mpf, mra: mp.mpf, mdec: mp.mpf) -> mp.mpf:
    """Route O: the position angle of the bright limb, [0, 2 pi)."""
    y = mp.cos(sdec) * mp.sin(sra - mra)
    x = mp.sin(sdec) * mp.cos(mdec) - mp.cos(sdec) * mp.sin(mdec) * mp.cos(sra - mra)
    return wrap_tau(mp.atan2(y, x))


def limb_s(sra: mp.mpf, sdec: mp.mpf, mra: mp.mpf, mdec: mp.mpf) -> mp.mpf:
    """Route S: the direction to the Sun in the local north-east frame of the Moon's position."""
    m, s = unit(mra, mdec), unit(sra, sdec)
    north = mp.matrix([-mp.sin(mdec) * mp.cos(mra), -mp.sin(mdec) * mp.sin(mra), mp.cos(mdec)])
    east = mp.matrix([-mp.sin(mra), mp.cos(mra), 0])
    proj = s - m * sum(s[i] * m[i] for i in range(3))
    return wrap_tau(
        mp.atan2(
            sum(proj[i] * east[i] for i in range(3)),
            sum(proj[i] * north[i] for i in range(3)),
        )
    )


# ---------------------------------------------------------------- events


def altitude_rad(
    jd_ut1: mp.mpf, delta_t: mp.mpf, lat: mp.mpf, lon: mp.mpf, body: callable
) -> tuple[mp.mpf, mp.mpf, mp.mpf]:
    """Return altitude minus standard altitude, and the hour angle in (-pi, pi].

    The values are at one UT1 time.
    """
    jd_tt = jd_ut1 + delta_t / SECONDS_PER_DAY
    ra, dec, h0 = body(jd_tt)
    ha = wrap_pi(gast_rad(jd_ut1, jd_tt) + lon - ra)
    sin_h = mp.sin(lat) * mp.sin(dec) + mp.cos(lat) * mp.cos(dec) * mp.cos(ha)
    return mp.asin(sin_h) - h0, ha, h0


def bisect(g: callable, a: mp.mpf, b: mp.mpf, ga: mp.mpf) -> mp.mpf:
    """Find a root of g in [a, b] (a sign change).

    The solver is the Illinois method of mpmath (bracketing) to 1e-25.
    """
    _ = ga
    return mp.findroot(g, (a, b), solver="illinois", tol=mp.mpf("1e-28"), maxsteps=200)


def events_o(
    start: mp.mpf, delta_t: mp.mpf, lat: mp.mpf, lon: mp.mpf, body: callable
) -> dict[str, mp.mpf | None]:
    """Route O: hourly samples over one day; the first rise, transit and set in it.

    Rise: g(t_i) < 0 <= g(t_i+1); set: g(t_i) >= 0 > g(t_i+1); transit: H(t_i) < 0 <= H(t_i+1)
    with H(t_i+1) - H(t_i) < pi. Each bracket is solved by bisection in mpmath to 1e-30 day.
    Returns also the smallest |g| and |H| of the samples (the caller avoids near-ties).
    """
    ts = [start + mp.mpf(i) / 24 for i in range(25)]
    vals = [altitude_rad(t, delta_t, lat, lon, body)[:2] for t in ts]
    out: dict[str, mp.mpf | None] = {"rise": None, "transit": None, "set": None}
    for i in range(24):
        (g0, h0), (g1, h1) = vals[i], vals[i + 1]
        if out["rise"] is None and g0 < 0 <= g1:
            out["rise"] = bisect(lambda t: altitude_rad(t, delta_t, lat, lon, body)[0], ts[i],
                                 ts[i + 1], g0)
        if out["set"] is None and g0 >= 0 > g1:
            out["set"] = bisect(lambda t: altitude_rad(t, delta_t, lat, lon, body)[0], ts[i],
                                ts[i + 1], g0)
        if out["transit"] is None and h0 < 0 <= h1 and h1 - h0 < mp.pi:
            out["transit"] = bisect(lambda t: altitude_rad(t, delta_t, lat, lon, body)[1], ts[i],
                                    ts[i + 1], h0)
    out["min_g"] = min(abs(v[0]) for v in vals)
    out["min_h"] = min(min(abs(v[1]), abs(abs(v[1]) - mp.pi)) for v in vals)
    return out


def newton_event(*args: object) -> mp.mpf:
    """Route S: a Newton iteration from the route O value moved by 2 min.

    The solver is the secant method of mpmath.findroot.
    Arguments, in order: guess, delta_t, lat, lon, body, kind.
    """
    guess, delta_t, lat, lon, body, kind = args
    idx = 1 if kind == "transit" else 0

    def g(t: mp.mpf) -> mp.mpf:
        return altitude_rad(t, delta_t, lat, lon, body)[idx]

    return mp.findroot(g, (guess - mp.mpf(2) / 1440, guess + mp.mpf(1) / 1440), solver="secant",
                       tol=mp.mpf("1e-50"))


def sun_body(kind: str) -> callable:
    """Return the body function of the Sun for one event kind.

    The kind is rise_set, civil, nautical or astronomical.
    """
    h0 = rad(SUN_RISE_ALTITUDE if kind == "rise_set" else SUN_TWILIGHT[kind])

    def body(jd_tt: mp.mpf) -> tuple[mp.mpf, mp.mpf, mp.mpf]:
        s = sun_o(jd_tt)
        return s["right_ascension"], s["declination"], h0

    return body


def moon_body(jd_tt: mp.mpf) -> tuple[mp.mpf, mp.mpf, mp.mpf]:
    """Return the body function of the Moon: h0 = 0.7275 parallax - 0.5667 degree."""
    m = moon_o(jd_tt)
    return m["right_ascension"], m["declination"], mp.mpf("0.7275") * m["parallax"] - rad(
        mp.mpf("0.5667")
    )


def fixed_body(ra: mp.mpf, dec: mp.mpf, h0: mp.mpf) -> callable:
    """Return the body function of a fixed object."""
    return lambda _jd_tt: (ra, dec, h0)


def elongation_q(jd_tt: mp.mpf) -> mp.mpf:
    """Return the Moon's apparent longitude minus the Sun's, in [0, 2 pi)."""
    return wrap_tau(moon_o(jd_tt)["apparent_longitude"] - sun_o(jd_tt)["apparent_longitude"])


def next_quarter_o(start: mp.mpf) -> tuple[int, mp.mpf, mp.mpf]:
    """Route O: the next quarter after start: day steps, then bisection in mpmath."""
    q0 = elongation_q(start)
    k = int(mp.floor(q0 / (mp.pi / 2))) + 1
    target = k * mp.pi / 2

    def g(t: mp.mpf) -> mp.mpf:
        return wrap_pi(elongation_q(t) - target)

    a, ga = start, g(start)
    for _ in range(10):
        b = a + 1
        gb = g(b)
        if ga < 0 <= gb:
            break
        a, ga = b, gb
    root = bisect(g, a, b, ga)
    return k % 4, root, g


def illumination_o(jd_tt: mp.mpf) -> dict[str, mp.mpf]:
    """Route O: elongation, phase angle and illuminated fraction of the Moon (geocentric)."""
    s, m = sun_o(jd_tt), moon_o(jd_tt)
    psi = separation_o(s["apparent_longitude"], mp.mpf(0), m["apparent_longitude"], m["latitude"])
    i = phase_angle_o(psi, s["distance"] * AU_KM, m["distance"])
    return {"elongation": psi, "phase_angle": i, "illuminated_fraction": mp.cos(i / 2) ** 2}


# ---------------------------------------------------------------- route X (numpy float64)


def x_ecl_to_eq(lon: float, lat: float, obl: float) -> tuple[float, float]:
    """Route X: the textbook form with tan(beta) and asin."""
    ra = np.arctan2(np.sin(lon) * np.cos(obl) - np.tan(lat) * np.sin(obl), np.cos(lon))
    dec = np.arcsin(np.sin(lat) * np.cos(obl) + np.cos(lat) * np.sin(obl) * np.sin(lon))
    return float(np.mod(ra, 2 * np.pi)), float(dec)


def x_eq_to_hor(ha: float, dec: float, lat: float) -> tuple[float, float]:
    """Route X: the textbook form (azimuth from the south, turned to the north) with asin."""
    az = np.arctan2(np.sin(ha), np.cos(ha) * np.sin(lat) - np.tan(dec) * np.cos(lat)) + np.pi
    alt = np.arcsin(np.sin(lat) * np.sin(dec) + np.cos(lat) * np.cos(dec) * np.cos(ha))
    return float(np.mod(az, 2 * np.pi)), float(alt)


def x_separation(ra1: float, d1: float, ra2: float, d2: float) -> float:
    """Route X: the arccosine form."""
    c = np.sin(d1) * np.sin(d2) + np.cos(d1) * np.cos(d2) * np.cos(ra2 - ra1)
    return float(np.arccos(np.clip(c, -1.0, 1.0)))


def x_gmst(jd: float) -> float:
    """Route X: the sidereal time rule in float64 without the split of the day."""
    d = jd - 2451545.0
    t = d / 36525.0
    th = 280.46061837 + 360.98564736629 * d + 0.000387933 * t * t - t**3 / 38710000.0
    return float(np.deg2rad(np.mod(th, 360.0)))


def x_fraction(i: float) -> float:
    """Route X: (1 + cos i) / 2."""
    return float((1 + np.cos(i)) / 2)


def x_refraction_apparent(h: float, p: float, t: float) -> float:
    """Route X: the cotangent form in float64."""
    hd = np.rad2deg(h)
    r = 1 / np.tan(np.deg2rad(hd + 7.31 / (hd + 4.4)))
    return float(np.deg2rad(max(r, 0.0) * (p / 1010) * (283 / (273 + t)) / 60))


def x_refraction_true(h: float, p: float, t: float) -> float:
    """Route X: the cotangent form in float64."""
    hd = np.rad2deg(h)
    r = 1.02 / np.tan(np.deg2rad(hd + 10.3 / (hd + 5.11)))
    return float(np.deg2rad(max(r, 0.0) * (p / 1010) * (283 / (273 + t)) / 60))


def x_fixed_events(*args: float) -> dict[str, float | None]:
    """Route X: closed-form hour angle of a fixed object, then three Newton steps.

    The steps run on the sidereal time (float64, mean sidereal time plus the
    nutation term of the crate). Arguments: start, delta_t, lat, lon, ra, dec, h0.
    """
    start, delta_t, lat, lon, ra, dec, h0 = args
    c = (np.sin(h0) - np.sin(lat) * np.sin(dec)) / (np.cos(lat) * np.cos(dec))
    out: dict[str, float | None] = {}
    rate = 2 * np.pi * 1.00273790935
    for kind, hour_angle in (("rise", None), ("transit", 0.0), ("set", None)):
        if kind != "transit" and abs(c) > 1:
            out[kind] = None
            continue
        if hour_angle is None:
            hh = float(np.arccos(c))
            target_h = -hh if kind == "rise" else hh
        else:
            target_h = hour_angle
        t = start
        for _ in range(4):
            jd_tt = t + delta_t / 86400.0
            gast = float(gast_rad(mp.mpf(t), mp.mpf(jd_tt)))
            ha = np.mod(gast + lon - ra - target_h + np.pi, 2 * np.pi) - np.pi
            t = t - ha / rate
        while t < start:
            t += 1 / 1.00273790935
        while t >= start + 1:
            t -= 1 / 1.00273790935
        out[kind] = float(t) if start <= t < start + 1 else None
    return out
