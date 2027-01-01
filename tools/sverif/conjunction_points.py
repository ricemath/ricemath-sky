"""Generate phase-angle conjunction references from 80-digit triangle geometry."""

import datetime as dt
import hashlib
import math
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]


def main() -> None:
    """Write disjoint references without importing the library or its bindings."""
    mp.mp.dps = 80
    source = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    lines = [
        f"# generator: tools/sverif/conjunction_points.py sha256 {source}",
        f"# date {dt.datetime.now(dt.UTC).date()} mpmath {mp.__version__}; precision: 80 digits",
        "# bound: spec/illumination.yaml and PLAN C9, 1e-14 rad; route O",
        "elongation\tsun_distance_km\tmoon_distance_km\tphase_angle\ttol",
    ]
    for distance in (1e-300, 384127.0, float.fromhex("0x1.fffffffffffffp+1023")):
        for moon in (
            math.nextafter(distance, 0),
            distance,
            math.nextafter(distance, math.inf),
            distance * 0.75,
        ):
            if not math.isfinite(moon):
                continue
            for angle in (1e-12, 1e-10, 1e-8, 1e-6, 1e-4, 0.01, math.pi):
                psi, sun, delta = map(mp.mpf, [angle, distance, moon])
                # Direct high-precision triangle formula; no half-angle rearrangement.
                expected = mp.atan2(sun * mp.sin(psi), delta - sun * mp.cos(psi))
                row = [angle, distance, moon, float(expected), 1e-14]
                lines.append("\t".join(format(v, ".17g") for v in row))
    output = ROOT / "tests/sverif/generated/conjunction.tsv"
    output.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
