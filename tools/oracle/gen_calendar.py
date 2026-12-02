"""Generate independent calendar references with exact arithmetic and library cross-checks."""

import argparse
import datetime as dt
import platform
from fractions import Fraction
from pathlib import Path

from dateutil import __version__ as dateutil_version
from dateutil.easter import easter


def ordinal(year: int, month: int, day: int) -> int:
    """Count Gregorian days from January 1 of year 1 using integer arithmetic."""
    y = year - 1
    leap = year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)
    lengths = [31, 28 + leap, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    return 365 * y + y // 4 - y // 100 + y // 400 + sum(lengths[:month - 1]) + day


def easter_o(year: int) -> tuple[int, int]:
    """Find Easter from the corrected epact and the following Sunday."""
    century = year // 100
    epact = (8 + century // 4 - century + (8 * century + 13) // 25
             + 11 * (year % 19)) % 30
    paschal = 44 - epact
    if paschal < 21:
        paschal += 30
    if epact == 24 or (epact == 25 and year % 19 > 10):
        paschal -= 1
    sunday = paschal + 7 - (ordinal(year, 3, 1) + paschal - 1) % 7
    return (3, sunday) if sunday <= 31 else (4, sunday - 31)


def main() -> None:
    """Write the table after checking exact results against independent libraries."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    date = parser.parse_args().date
    rows = []

    def emit(function: str, args: tuple, o: tuple, x: tuple = ("-", "-"),
             tol: float = 0) -> None:
        rows.append("\t".join(map(str, (function, *args, *(["-"] * (3 - len(args))),
                                        "-", *o, tol, *x))))

    dates = [(y, m, d) for y in (-9999, -4713, -400, -1, 0, 1, 1583, 1900, 2000, 9999)
             for m, d in ((1, 1), (2, 28), (3, 1), (12, 31))] + [(2000, 2, 29)]
    for y, m, d in dates:
        n = ordinal(y, m, d)
        jd = Fraction(3442849, 2) + n
        doy = n - ordinal(y, 1, 1) + 1
        x = dt.date(y, m, d) if y > 0 else None
        assert x is None or ((x.weekday() + 1) % 7, x.timetuple().tm_yday) == (n % 7, doy)
        emit("day_of_week", (float(jd),), (n % 7, "-"),
             ((x.weekday() + 1) % 7, "-") if x else ("-", "-"))
        emit("day_of_year", (y, m, d), (doy, "-"),
             (x.timetuple().tm_yday, "-") if x else ("-", "-"))
    years = sorted({1583, 1818, 2285, 9999, *(1600 + 42 * i for i in range(56))})
    for y in years:
        o = easter_o(y)
        x = easter(y) if y <= 4099 else None
        assert x is None or o == (x.month, x.day)
        emit("gregorian_easter", (y,), o, (x.month, x.day) if x else ("-", "-"))
    for jd in (-1930999.5, -0.500001, -0.5, 0, 0.499999, 0.5, 5373484.499999):
        emit("day_of_week", (jd,), ((Fraction(jd) + Fraction(3, 2)).__floor__() % 7, "-"))
    epoch = Fraction(4881175, 2)
    for s in (0, -1e9, 1e9, 1.7e9 + 0.5, -377705116800, 253402300799):
        jd = epoch + Fraction(s) / 86400
        if s < -62135596800:
            emit("jd_from_unix", (s,), (float(jd), "-"), tol=4 * 2**-52 * abs(float(jd)))
            emit("unix_from_jd", (float(jd),), (s, "-"), tol=0)
            continue
        x = dt.datetime.fromtimestamp(s, dt.UTC)
        xjd = Fraction(3442849, 2) + x.toordinal() + Fraction(
            x.hour * 3600 + x.minute * 60 + x.second, 86400) + Fraction(x.microsecond, 86400000000)
        assert xjd == jd
        tol = 4 * 2**-52 * abs(float(jd))
        emit("jd_from_unix", (s,), (float(jd), "-"), (float(xjd), "-"), tol)
        seconds = (Fraction(float(jd)) - epoch) * 86400
        emit("unix_from_jd", (float(jd),), (float(seconds), "-"), (s, "-"), tol * 86400)
    errors = [("day_of_year", args, name) for args, name in (
        ((-10000, 0, 0), "year"), ((10000, 13, 0), "year"),
        ((2000, 0, 0), "month"), ((2000, 4294967295, 0), "month"),
        ((1900, 2, 29), "day"), ((2000, 1, 0), "day"), ((2000, 2, 30), "day"))]
    errors += [("gregorian_easter", (y,), "year") for y in (1582, 10000, -1)]
    for f, name, limits in (("day_of_week", "jd", (-1931000, 5373484.5)),
                            ("unix_from_jd", "jd", (-1931000, 5373484.5)),
                            ("jd_from_unix", "seconds", (-377705116801, 253402300800))):
        errors += [(f, (v,), name) for v in ("nan", "inf", "-inf", *limits)]
    for f, args, name in errors:
        rows.append("\t".join(map(str, (f, *args, *(["-"] * (3 - len(args))),
                                        f"InvalidInput:{name}", "-", "-", 0, "-", "-"))))
    header = (f"# gen_calendar.py v1; Python {platform.python_version()}; "
              f"dateutil {dateutil_version}; "
              f"{date}; exact integers/fractions; O and X; tol: 4 eps |JD| (seconds: times 86400)\n"
              "# function\ta\tb\tc\terror\to\to_day\ttol\tx\tx_day\n")
    (Path(__file__).resolve().parents[2] / "tests/data/calendar.tsv").write_text(
        header + "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
