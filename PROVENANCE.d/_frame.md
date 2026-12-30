# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

## Citations

The [specifications](spec/) record each source below. The "Read" column says what was read. `none` means that no one read the source. This file gives no page reference and no equation reference. The coefficients and formulas come from memory, and the module documentation states them.

| Citation | Use | Read |
|---|---|---|
| Meeus, J., *Astronomical Algorithms* | Practical astronomy series and geometry. | none |
| Lieske et al. (1977) | IAU 1980 obliquity. | none |
| Delporte (1930) | Method only of the constellation lookup: boundaries in the B1875.0 frame. No table taken. | none |
| Roman (1987) | Method only of the constellation lookup: first-row rule on rows ordered by declination. No table taken. | none |
<!-- parts -->

Constellation fixtures (`tests/fixtures/constellations.tsv`, made by `tools/oracle/gen_constellations.py`): the boundary rows in the fixture and in the spec are made up. They are not the IAU boundary table, and no boundary table is in the repository. The generator uses mpmath only and does not use results of the crate.
| Aoki et al. (1982) | IAU 1982 sidereal time. | none |
| Espenak, F. and Meeus, J. (NASA, 2006) | Delta-T polynomials. | none |
| Morrison, L. V. and Stephenson, F. R. (2004) | Delta-T long-term parabola. | none |
| Bennett, G. G. (1982) | Refraction from apparent altitude. | none |
| Saemundsson, T. (1986) | Refraction from true altitude. | none |
| mpmath 1.3.0 (BSD-3-Clause) | Oracle values only. | documentation |
| numpy 2.3.5 (BSD-3-Clause) | Oracle values only. | documentation |
| Python standard library `datetime` (PSF) | Calendar check only. | documentation |
| Astronomy Engine (MIT) | Named by the original plan, not installed. | none: no code or test data read or copied |

## Sources that may be read

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.3.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms, a float64 mirror of the solar method) |
| Python standard library `datetime` | 3.14.4 | PSF | documentation | route S of the calendar functions (proleptic Gregorian ordinals) |
| Meeus, J., Astronomical Algorithms | as published | book (cite, no text copied) | text | the usual source of the series of the crate; not read for the seed (`read: none`), not on the machine of the seed session |
| Astronomy Engine | any | MIT | code, docs, test data (after a row adds it here as read) | named by the plan row ASTRO-1; not installed and not read for the seed |

The Rust code is written new from the stated series and formulas (a short solar series with the equation
of the centre, a truncated lunar series of 60 + 60 terms, the IAU 1980 obliquity, the IAU 1982 sidereal
time, a four-term nutation, the refraction formulas of Bennett and Saemundsson, the delta-T polynomials,
the proleptic Gregorian day number). The coefficients were written from memory in the seed session. The
lunar tables were checked in the seed session against a worked example of the usual textbook that the
session remembered (the sums of the three series agreed to the last printed unit); that example is not
in the repository and the book was not read. The solar series is checked in the generator against the
Kepler equation of the same orbit (route S), and the lunar series against a second, smaller lunar
series (route S, to some tenths of a degree). There is no independent astronomy package among the
routes: none is installed where the fixtures were made (astropy, skyfield, ephem, Astronomy Engine: none).

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any
other GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of Astronomy Engine while writing this repository. Nothing was downloaded. The
oracle venv packages of the build machines (fluids, ht, gsw, acoustics, miepython, scipy) were not used.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
