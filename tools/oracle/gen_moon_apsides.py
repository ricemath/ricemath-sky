"""Generate lunar event references: python -I tools/oracle/gen_moon_apsides.py --date YYYY-MM-DD."""

from __future__ import annotations

import argparse
import pathlib
import platform
import runpy

LOW, HIGH = 2451545 - 365250, 2451545 + 365250
GEN = runpy.run_path(str(pathlib.Path(__file__).with_name("gen_fixtures.py")))
FM = GEN["fm"]
mp = GEN["mp"]
add = GEN["add"]
H = mp.mpf(1) / 128

def residual(t: mp.mpf, *, apsis: bool) -> mp.mpf:
    """Evaluate the finite distance difference or latitude."""
    if apsis:
        return FM.moon_o(t + H)["distance"] - FM.moon_o(t - H)["distance"]
    return FM.moon_o(t)["latitude"]

def event(start: mp.mpf, *, apsis: bool) -> tuple[mp.mpf, bool, mp.mpf, mp.mpf]:
    """Bracket the first crossing and verify it with an independent root solve."""
    step, count = (mp.mpf("0.25"), 80) if apsis else (mp.mpf(1), 16)
    a = start
    ga = residual(a, apsis=apsis)
    for _ in range(count):
        b = a + step
        gb = residual(b, apsis=apsis)
        if (ga < 0 <= gb) or (ga > 0 >= gb):
            rising = ga < 0
            while b - a > mp.mpf(2) ** -30:
                mid = (a + b) / 2
                if (residual(mid, apsis=apsis) < 0) == rising:
                    a = mid
                else:
                    b = mid
            root = (a + b) / 2
            slope = abs(mp.diff(lambda t: residual(t, apsis=apsis), root))
            exact = (lambda t: mp.diff(lambda u: FM.moon_o(u)["distance"], t)) if apsis else (
                lambda t: FM.moon_o(t)["latitude"])
            second = mp.findroot(exact, (root - H, root + H))
            # The finite difference defines the API; its O(h^2) bias is not roundoff.
            bias = abs(second - root)
            assert bias < (mp.mpf("0.00002") if apsis else mp.mpf("1e-9"))
            return root, rising, slope, bias
        a, ga = b, gb
    message = "no lunar event bracketed"
    raise RuntimeError(message)

def main() -> None:
    """Write thirty epochs, boundary errors, and route S diagnostics."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    starts = [float(LOW + 1), float(HIGH - 21), 2451545.0, 2461041.5]
    starts += [LOW + 30 + (HIGH - LOW - 60) * i / 25 for i in range(26)]
    biases = []
    for apsis in (True, False):
        function = "next_moon_apsis" if apsis else "next_moon_node"
        flag = "perigee" if apsis else "ascending"
        for start in starts:
            root, rising, slope, bias = event(mp.mpf(start), apsis=apsis)
            biases.append(bias)
            tol = mp.mpf("1e-8") + mp.mpf("1e-11") / slope
            add(function, flag, [start], o=mp.mpf(int(rising)))
            add(function, "jd_tt", [start], o=root, tol=tol)
            if apsis:
                add(function, "distance", [start], o=FM.moon_o(root)["distance"], tol=1e-6)
        invalid = [float("nan"), float("inf"), float("-inf"), float(LOW - 1), float(HIGH + 1),
                   float(HIGH), float(HIGH) - 0.001]
        if apsis:
            invalid.append(float(LOW))
        for start in invalid:
            add(function, "jd_tt", [start], error="InvalidInput:jd_tt")
    header = [
        (f"# generator: tools/oracle/gen_moon_apsides.py 1.0; python {platform.python_version()}; "
        f"mpmath {mp.__version__}; numpy {GEN['np'].__version__}; "
        f"date {args.date}; precision 40 digits"),
        "# route O: stated scans and bisection; |y - o| <= tol; x '-' (no route X values)",
        "# bounds: time 1e-8 + 1e-11 / |g'| day; distance 1e-6 km; flags exact",
        ("# route S: findroot of exact distance derivative or latitude; "
         "apsis O(h^2) bias <= 2e-5 day"),
        f"# maximum route O/S time difference (day): {mp.nstr(max(biases), 12)}",
        "\t".join(GEN["COLUMNS"]),
    ]
    lines = ["\t".join(r) for r in GEN["ROWS"]]
    path = GEN["ROOT"] / "tests" / "data" / "moon_apsides.tsv"
    path.parent.mkdir(exist_ok=True)
    path.write_text("\n".join(header + lines) + "\n", encoding="utf-8")

if __name__ == "__main__":
    main()
