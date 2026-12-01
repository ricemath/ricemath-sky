# Changelog

## Unreleased

- Repository seeded from the ricemath-ht-hx seed (gate, rules, licences) with lint standard v1.
- Shared API: `Error` with the input checks, the angle helpers and the constants of the models.
- `time` (Julian day and calendar date, the delta-T rule, UT1 and TT) and `frames` (obliquity, nutation,
  ecliptic, equatorial and horizontal coordinates, sidereal time, angular separation), with unit tests
  and the replay of every fixture row.
- Stub modules and specs for the other 15 functions (Sun, Moon, parallax, refraction, rise and set,
  twilight, illumination, Moon phases); fixtures for all 27 functions with an mpmath oracle, an
  independent mpmath route and numpy values; fixture, spec and lint checks in the gate.
