Mutants not caught before this row: 4; killed by this row: 0; listed as equivalent: 4.

# Mutants of `src/sun_events.rs` and `src/sun.rs`

The tests in `tests/mutants_4_sun_events_sun.rs` check the facts named in the reasons below over the
whole model range (365250 days each side of J2000.0).

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| `src/sun.rs` line 134, `equation_of_time` | `e > PI` to `e >= PI` | The two forms differ only at `e == PI`, and `e` (the wrapped equation of time) stays within 0.1 rad of 0 or of `TAU` over the model range, so `e == PI` cannot occur. |
| `src/sun_events.rs` line 213, `next_solar_longitude` | `rb - ra < 1.0` to `rb + ra < 1.0` | The test runs only when `ra < 0.0 && rb >= 0.0`, and then `rb` is one day of solar motion (under 0.02 rad) above `ra`, so `rb + ra < rb < 0.02 < 1.0` is always true, as the original is. |
| `src/sun_events.rs` line 213, `next_solar_longitude` | `rb - ra < 1.0` to `rb / ra < 1.0` | With `ra < 0.0` and `rb >= 0.0` the quotient is zero or negative, so it is always below 1.0, as `rb - ra` (under 0.02 rad) is. |
| `src/sun_events.rs` line 213, `next_solar_longitude` | `rb - ra < 1.0` to `rb - ra <= 1.0` | The two forms differ only at `rb - ra == 1.0`, and one day of solar motion is under 0.02 rad, so that value cannot occur. |

## Mutants with a test run over 120 seconds

| Location | Mutation | Iteration limit |
|---|---|---|
| `src/sun_events.rs` line 214, `next_solar_longitude` | `b - a > 2^-30` to `b + a > 2^-30` | No limit: the `while` bisection loop has no counter, and `b + a` (about twice a Julian day) never drops below `2^-30`, so the loop does not stop; only the outer `for` loop over 370 days has a limit. |
| `src/sun_events.rs` line 214, `next_solar_longitude` | `b - a > 2^-30` to `b / a > 2^-30` | No limit: the same `while` loop has no counter, and `b / a` stays near 1.0, so the loop does not stop. |

The real code of line 214 stops: each pass halves `b - a`, which starts at 1 day, so the loop ends after
30 passes. The timeouts show that the loop depends on its condition alone; the code is not changed in
this row.
