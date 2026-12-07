Mutants not caught before this row: 28; killed by this row: KILLED; listed as equivalent: EQUIV; not killed and not equivalent: SURV.

Tests: `tests/mutants_3_phases.rs`. A bisection that starts on a bracket of a power of two days and stops at a
width of `2^-30` day returns its start plus an odd number of ulps (ulp `2^-31` day for Julian days in
`[2^21, 2^22)`); one more halving gives an even number when the bracket starts on an even mantissa. The
total or annular kind is checked against the disk sizes seen from the first surface point of the shadow axis,
found by a quadratic for the line and the sphere.

## Killed by this row

| Location | Mutation | Test |
|---|---|---|
KILLEDROWS

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| `residual` line 133 col 13 | `>` to `>=` | The branches differ only at `r == PI` exactly, and a wrapped difference of two sampled longitudes is not exactly `PI` at any sampled time. |
| `next_moon_quarter` line 194 col 15 | `<` to `<=` | `ga` is a sampled residual of a series, and it is never exactly `0.0`. |
| `next_moon_quarter` line 197 col 43 | `<` to `<=` | The residual at a bisection midpoint is never exactly `0.0`, so both comparisons give the same branch. |
| `lunar_crossing` line 248 cols 16 and 43 | `<` to `<=`, `>` to `>=` | Latitude and distance slope samples are never exactly `0.0`. |
| `lunar_crossing` line 249 col 29 | `<` to `<=` | `ga` is never exactly `0.0`, so `rising` is the same. |
| `lunar_crossing` line 252 col 33 | `<` to `<=` | The sample at a midpoint is never exactly `0.0`. |
| `shadow_separation` line 376 col 41 | `+` to `-` | `wrap_tau(x - PI)` and `wrap_tau(x + PI)` are the same angle modulo `TAU`; they differ only in the last bits of rounding, far below the `1e-10` rad and `1e-8` day tolerance of `tests/data/lunar_eclipse.tsv`, the only reference. |
| `greatest_eclipse` line 385 col 30 | `\|\|` to `&&` | The error branch is reached only when the minimum is outside full Moon +/- 0.25 day, and the minimum of the separation is within a few hours of the full Moon, so both forms skip it. |
| `greatest_eclipse` line 390 col 17 | `>` to `>=` | `full` comes from `next_moon_quarter` with a cursor of `q.jd_tt + 1e-7` (215 ulps), so every full Moon has an odd mantissa and the extra halving rounds back to the same midpoint (the test `eclipse_bisections_stop_at_two_ulps` shows that the scan restarts on an even phase only after an odd start, and the lunar case still returns the same bits, see the run note). |
| `greatest_eclipse` line 392 col 29 | `<` to `<=` | The slope difference at a midpoint is never exactly `0.0`. |
| `greatest_eclipse` line 404 col 26 | `<` to `<=` | The separation is never exactly equal to `umbra + radius`. |
| `next_lunar_eclipse` line 445 col 65 | `>` to `>=` | A penumbral magnitude of exactly `0.0` does not occur at a computed minimum. |
| `axis_geometry` line 492 col 45 | `-` to `+` | `s[2]` is the literal `0.0`, so `m[2] + 0.0` equals `m[2] - 0.0`. |
| `axis_distance` line 504 col 32 | `/` to `*` | `axis_distance` is used only for the sign of a difference in the bisection, and dividing or multiplying by the positive constant gives the same sign. |
| `greatest_solar` line 511 col 30 | `\|\|` to `&&` | The axis minimum is within a few hours of the new Moon, so both bracket ends have the right sign and the error branch is not reached by either form. |
| `greatest_solar` line 518 col 29 | `<` to `<=` | The slope difference at a midpoint is never exactly `0.0`. |
| `greatest_solar` line 528 col 35 | `\|\|` to `&&` | `distance` is `perp / R`, so `distance >= 1.0` and `perp >= R` are the same test. |
| `greatest_solar` line 534 col 45 | `>` to `>=` | The two products are never exactly equal at a computed minimum. |
| `greatest_solar` line 540 col 24 | `<` to `<=` | `perp` is never exactly equal to `R + radius`. |

## Not killed and not equivalent

SURVROWS

## TIMEOUT mutants (loops with and without a limit)

| Location | Mutation | Has the loop an iteration limit? |
|---|---|---|
| `next_moon_quarter` line 183 col 27 | `%` to `+`, `%` to `/` | The search loops have limits, but the quarter label is wrong (never `Full`), so the `let full = loop` at line 437 in `next_lunar_eclipse` has no iteration limit; it stops only at the `InvalidInput` error at the edge of the model range, after about 50000 quarters. |
| `next_moon_quarter` line 186 col 9 | delete match arm 2 | Same: no quarter is labelled `Full`, and the loop at line 437 has no iteration limit. |
| `next_moon_quarter` line 195 col 21 | `-` to `+`, `-` to `/` | No limit: `b + a` and `b / a` stay above `2^-30`, so the `while` bisection never ends. |
| `next_moon_quarter` line 197 col 43 | `<` to `==` | The bisection has a limit (the width halves), but the result lies near the bracket start, so the cursor of the loop at line 437 moves only about 1e-7 day each time; that loop has no iteration limit. |
| `lunar_crossing` line 250 col 21 | `-` to `+`, `-` to `/` | No limit: the `while` bisection never ends. |
| `greatest_eclipse` line 390 col 13 | `-` to `+`, `-` to `/` | No limit: the `while` bisection never ends. |
| `next_lunar_eclipse` line 439 col 30 | `+` to `-` | No limit: `next_moon_quarter(q - 1e-7)` returns the same quarter again, so the loop at line 437 repeats forever when that quarter is not `Full`. |
| `greatest_solar` line 516 col 13 | `-` to `+`, `-` to `/` | No limit: the `while` bisection never ends. |

The bisection loops at lines 195, 250, 390 and 516 and the phase loops at lines 437 and 582 have no
iteration limit. A changed line can make them run with no end. This row does not change the code.
