"""Seams of the plain functions: step and slopes on both sides, mpmath at 50 digits.

Prints the markdown rows of the seam tables of docs/uncertainty-scope.md.
The formulas are written again here from src/time.rs (delta_t) and src/refraction.rs
(refraction_from_apparent and refraction_from_true); the crate is not called.

Run: python3 tools/oracle/uncertainty_seams.py > /dev/stdout

Rule of the result: corner when the step is at most 1 % of the typical std_dev of the
result, else jump. The typical std_dev below is an assumption of this document, not a
measured value, and is printed in the header line of each table.
"""

from __future__ import annotations

from functools import partial
from typing import TYPE_CHECKING

import mpmath

if TYPE_CHECKING:
    from collections.abc import Callable


mpmath.mp.dps = 50
mpf = mpmath.mpf

# (first, end, origin, coefficients) as in SEGMENTS of src/time.rs
SEGMENTS = [
    (
        1900,
        1920,
        1900,
        [mpf("-2.79"), mpf("1.494119"), mpf("-0.0598939"), mpf("0.0061966"), mpf("-0.000197")],
    ),
    (1920, 1941, 1920, [mpf("21.20"), mpf("0.84493"), mpf("-0.076100"), mpf("0.0020936")]),
    (1941, 1961, 1950, [mpf("29.07"), mpf("0.407"), -mpf(1) / 233, mpf(1) / 2547]),
    (1961, 1986, 1975, [mpf("45.45"), mpf("1.067"), -mpf(1) / 260, -mpf(1) / 718]),
    (
        1986,
        2005,
        2000,
        [
            mpf("63.86"),
            mpf("0.3345"),
            mpf("-0.060374"),
            mpf("0.0017275"),
            mpf("0.000651814"),
            mpf("0.00002373599"),
        ],
    ),
    (2005, 2050, 2000, [mpf("62.92"), mpf("0.32217"), mpf("0.005589")]),
]

DELTA_T_STD = mpf("0.1")  # assumed typical std_dev of delta_t in seconds
REFRACTION_STD = mpf("0.5") * mpmath.pi / 180 / 60  # assumed 0.5 arcminute in radians


def poly(seg: tuple[int, int, int, list[mpmath.mpf]], y: mpmath.mpf) -> mpmath.mpf:
    """Evaluate the polynomial of a delta-T segment."""
    t = y - seg[2]
    return sum((c * t**i for i, c in enumerate(seg[3])), mpf(0))


def parabola(y: mpmath.mpf, *, with_tail: bool) -> mpmath.mpf:
    """Evaluate the long-term parabola and optional linear tail."""
    u = (y - 1820) / 100
    v = 32 * u * u - 20
    return v + (mpf("0.5628") * (y - 2150) if with_tail else 0)


def delta_t_side(y: mpmath.mpf, side: int) -> Callable[[mpmath.mpf], mpmath.mpf]:
    """Return the branch just below (side=-1) or at/above (side=+1) y."""
    probe = y + side * mpf("1e-30")
    for seg in SEGMENTS:
        if seg[0] <= probe < seg[1]:
            return partial(poly, seg)
    tail = 2050 <= probe < 2150
    return partial(parabola, with_tail=tail)


def seam_row(
    name: str,
    at: mpmath.mpf,
    sides: tuple[Callable[[mpmath.mpf], mpmath.mpf], Callable[[mpmath.mpf], mpmath.mpf]],
    *,
    std: mpmath.mpf,
    unit: str,
) -> str:
    """Format a seam's step, one-sided slopes and classification."""
    left, right = sides
    vl, vr = left(at), right(at)
    sl = mpmath.diff(left, at)
    sr = mpmath.diff(right, at)
    step = abs(vr - vl)
    verdict = "corner" if step <= std / 100 else "jump"
    return (
        f"| {name} | {mpmath.nstr(at, 8)} | {mpmath.nstr(step, 6)} {unit} | "
        f"{mpmath.nstr(sl, 8)} | {mpmath.nstr(sr, 8)} | {verdict} |"
    )


def main() -> None:
    """Print the delta-T and refraction seam tables."""
    print("delta_t seams (std_dev assumed 0.1 s; corner when step <= 0.001 s)")
    print("| function | year | step | slope below | slope above | result |")
    print("|---|---|---|---|---|---|")
    for year in (1900, 1920, 1941, 1961, 1986, 2005, 2050, 2150):
        y = mpf(year)
        print(
            seam_row(
                "delta_t", y, (delta_t_side(y, -1), delta_t_side(y, +1)), std=DELTA_T_STD, unit="s"
            )
        )
    print()
    print(
        "refraction clamp seams (std_dev assumed 0.5 arcminute; "
        "the clamp max(raw, 0) starts where the bend reaches 90 degrees)"
    )
    print("| function | altitude (deg) | step | slope below | slope above | result |")
    print("|---|---|---|---|---|---|")
    for name, a, b, k in (
        ("refraction_from_apparent", mpf("7.31"), mpf("4.4"), mpf(1)),
        ("refraction_from_true", mpf("10.3"), mpf("5.11"), mpf("1.02")),
    ):
        print(refraction_row(name, a, b, k))


def refraction_row(name: str, a: mpmath.mpf, b: mpmath.mpf, k: mpmath.mpf) -> str:
    """Calculate a refraction clamp seam with locally bound coefficients."""

    def bend(h: mpmath.mpf) -> mpmath.mpf:
        return h + a / (h + b) - 90

    def raw(h: mpmath.mpf) -> mpmath.mpf:
        return k / mpmath.tan(mpmath.radians(h + a / (h + b)))

    h0 = mpmath.findroot(bend, 89)
    # The altitude range ends at 90 degrees; only lower seams are inside the domain.
    inside = "inside" if h0 < 90 else "outside the domain"
    step = abs(raw(h0))
    return (
        f"| {name} | {mpmath.nstr(h0, 10)} ({inside}) | {mpmath.nstr(step, 6)} | "
        f"{mpmath.nstr(mpmath.diff(raw, h0), 8)} | 0 | corner |"
    )


if __name__ == "__main__":
    main()
