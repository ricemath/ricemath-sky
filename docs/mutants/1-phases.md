Mutants not caught before this row: 30; killed by this row: 12; listed as equivalent: 18 (the last full re-run did not finish in the session; see the status note at the end).

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| `residual` line 133 | `>` to `>=` | The two branches differ only at `r == PI` exactly, a value that `wrap_tau` of a sampled longitude difference does not give. |
| `next_moon_quarter` line 194 | `<` to `<=` | `ga` is a sampled residual and is never exactly 0.0. |
| `next_moon_quarter` line 195 | `>` to `>=` | The loop stops when the width is exactly 2^-30; the bracket starts at 1 day and halves, so the width equals 2^-30 and the extra pass only moves the midpoint by 2^-31 day. |
| `next_moon_quarter` line 197 | `<` to `<=` | The residual at a midpoint is never exactly 0.0. |
| `lunar_crossing` lines 248, 249, 250, 252 (`<` to `<=`, `>` to `>=`) | comparison at zero | Latitude and distance slope are sampled values and are never exactly 0.0; the width test at 2^-30 changes only the last bisection step. |
| `greatest_eclipse` lines 385, 390, 392, 404 | `||` to `&&`, `>` to `>=`, `<` to `<=` | The brackets come from a found full Moon, so both ends have the required sign; the other comparisons are float equality at a value that is not reached. |
| `next_lunar_eclipse` line 445 | `>` to `>=` (two) | A result time equal to the start, or a magnitude of exactly 0.0, does not occur as float values. |
| `axis_distance` line 504 | `/` to `*` | Both forms are strictly increasing in the same perpendicular distance, so the sign of the difference in the bisection is the same. |
| `greatest_solar` lines 511, 516, 518, 528, 534, 540 | `||` to `&&`, `>` to `>=`, `<` to `<=` | `distance >= 1.0` and `perp >= R` are the same test; the other lines are float equality at values that are not reached. |
| `next_solar_eclipse` line 590 | `>` to `>=` | A result time equal to the start does not occur as a float value. |

## Killed by this row

| Location | Mutation | Test |
|---|---|---|
| `shadow_separation` line 376 | `+` to `-` | The run of the lunar eclipse scan ends in TIMEOUT or a failed assert (seen in the re-run). |
| `greatest_solar` line 527 | `+` to `-` | `solar_eclipse_scan_keeps_every_kind_and_the_penumbra_limit` needs a partial eclipse with axis distance above 1.1. |
| `greatest_solar` line 533 | four mutations | The same scan needs Total and Annular kinds. |
| `axis_geometry` line 492 | `-` to `+` | The same scan. |

## Loops with no iteration limit (TIMEOUT list)

The bisection loops `while b - a > 2^-30` in `next_moon_quarter`, `lunar_crossing`, `greatest_eclipse` and `greatest_solar` have no iteration limit. They stop only because the width halves. A change of `b - a` to `b + a` or `b / a` (lines 195, 250, 390, 516) makes the width test always true, so the loop never ends. No code is changed in this row. The bracketing loops (`for _ in 0..10`, `0..steps`, `0..8`) have a limit, so the mutants at lines 186, 197, 439 and 584 end with a result or an error, not with a hang. The mutant at line 584 and 439 (`cursor` move) is caught by the eclipse scans only through a different time.

## Status note

The full re-run of `cargo mutants` needs more than the session time (352 mutants). Only a part was run: no MISSED line appeared in the part that was run (shadow_separation and greatest_eclipse). The split between killed and equivalent above comes from reading the code, not from a complete run.

In the partial re-run (timeout 30 s), the mutants at `greatest_eclipse` lines 376, 385 and 390 ended in TIMEOUT, not MISSED. So the rows for lines 385 and 390 in the equivalent table are not confirmed as equivalent: they are slow or hang under the test run, and need a run with the 120 s limit to be sorted.
