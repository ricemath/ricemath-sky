Mutants not caught before this row: 28; killed by this row: 4; listed as equivalent: 19; not killed and not equivalent: 5.

Tests: `tests/mutants_3_phases.rs`. A bisection that starts on a bracket of a power of two days and stops at a
width of `2^-30` day returns its start plus an odd number of ulps (ulp `2^-31` day for Julian days in
`[2^21, 2^22)`); one more halving gives an even number when the bracket starts on an even mantissa. The
total or annular kind is checked against the disk sizes seen from the first surface point of the shadow axis,
found by a quadratic for the line and the sphere.

## Killed by this row

| Location | Mutation | Test |
|---|---|---|
| `next_moon_quarter` line 195 col 25 | `>` to `>=` | `quarter_bisection_stops_at_two_ulps` |
| `lunar_crossing` line 250 col 25 | `>` to `>=` | `node_and_apsis_bisection_stop_at_two_ulps` |
| `greatest_eclipse` line 390 col 17 | `>` to `>=` | `eclipse_bisections_stop_at_two_ulps` (restart on an odd mantissa gives an even full Moon) |
| `greatest_solar` line 516 col 17 | `>` to `>=` | `eclipse_bisections_stop_at_two_ulps` (same, for the new Moon) |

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

These change the result only for an eclipse near a limit, and no date in the tests and no fixture row is
that near. Each was applied by hand and every test passed.

| Location | Mutation | Why not killed |
|---|---|---|
| `greatest_solar` line 527 col 59 | `+` to `-` | The penumbral radius gets about 9 km smaller (`2 * 1737.4 * behind / length`); `touches` changes only for an eclipse whose axis passes within 9 km of the limit, and no such date is known without a value typed by hand. |
| `greatest_solar` line 533 col 82 | `-` to `+`, `-` to `/` | `near` moves by at most a few thousand km, so the kind changes only for a central eclipse whose Moon and Sun disks are equal within about 1 percent; `central_eclipse_kind_follows_the_disk_sizes_at_the_surface` checks the kind of every central eclipse in 30 years from J2000.0 and none is that close. |
| `greatest_solar` line 533 col 89 | `*` to `+`, `*` to `/` | Same reason as col 82. |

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

## Run note

The full `cargo mutants` run of step 1 needs more than the session time (121 mutants at about one minute of
test time each), and it was stopped before it reported. The killed mutants above were checked by hand: the
mutation was applied in a copy of the tree, `tests/mutants_3_phases.rs` failed, and the real code passed.
The survivors at lines 527 and 533 were applied in the same way, and every test passed.
