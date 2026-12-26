"""Generate the sun_times rows with route O (mpmath at 40 digits); no crate code is used."""

import argparse
import importlib.util
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("formulas", ROOT / "tools/oracle/formulas.py")
if SPEC is None or SPEC.loader is None:
    sys.exit("Cannot load formulas.py")
fm = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fm)
mp = fm.mp

CASES = [
    (2026, 6, 21, 1.0, 51.5, -0.1),
    (2026, 12, 21, 1.0, 69.65, 18.96),
    (2026, 3, 20, 0.0, 0.0, 0.0),
    (2024, 9, 22, -5.0, 40.7, -74.0),
    (2026, 1, 15, 11.0, -33.9, 151.2),
]
KINDS = [("sunrise", "rise_set", "rise"), ("noon", "rise_set", "transit"),
         ("sunset", "rise_set", "set"), ("civil_dawn", "civil", "rise"),
         ("civil_dusk", "civil", "set"), ("nautical_dawn", "nautical", "rise"),
         ("nautical_dusk", "nautical", "set"), ("astronomical_dawn", "astronomical", "rise"),
         ("astronomical_dusk", "astronomical", "set")]


def main() -> None:
    """Write tests/data/whole_task.tsv: the hours of each event, or '-' when it is absent."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    lines = []
    for year, month, day, off, lat, lon in CASES:
        start = fm.julian_day_o(year, month, mp.mpf(day_f(day))) - mp.mpf(off) / 24
        dt = fm.delta_t_o(mp.mpf(year) + (mp.mpf(month) - mp.mpf("0.5")) / 12)
        args = [start, dt, mp.mpf(lat) * mp.pi / 180, mp.mpf(lon) * mp.pi / 180]
        for name, body, event in KINDS:
            res = fm.events_o(*args, fm.sun_body(body))
            value = res[event]
            hours = "-" if value is None else repr(float((value - start) * 24))
            lines.append("\t".join(["sun_times", name, str(year), str(month), str(day),
                                    repr(off), repr(lat), repr(lon), hours, "1e-4"]))
    header = (f"# generator: tools/oracle/gen_whole_task.py 1.0; python {sys.version.split()[0]}; "
              f"mpmath {mp.__version__}; date {date}\n"
              "# O: mpmath 40 digits; hours of the local clock day; '-' means no event; "
              "|y-o| <= tol hours\n"
              "function\tvariant\tyear\tmonth\tday\toffset\tlatitude_deg\tlongitude_deg\to\ttol\n")
    (ROOT / "tests/data/whole_task.tsv").write_text(
        header + "\n".join(lines) + "\n", encoding="utf-8")


def day_f(day: int) -> float:
    """Return the day of the month as a float."""
    return float(day)


if __name__ == "__main__":
    with mp.workdps(40):
        main()
