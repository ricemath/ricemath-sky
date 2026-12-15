Mutants not caught before this row: 22; killed by this row: 0; listed as equivalent: 22 (plus 18 time-out mutants, judged below).

# Mutants of `src/phases.rs`, `src/sun_events.rs`, `src/illumination.rs` and `src/sun.rs`

Tests: `tests/mutants_7_phases_sun_events.rs` (quarter order, solar longitude target, equal-distance phase
angle, solar eclipse axis distance). They pass with the real code. `cargo mutants` was not run in full in this
session (each time-out mutant costs more than 120 s); each mutant was judged from its code. Two were made by hand:
`axis_distance` `/` to `*` (tests still pass: equivalent) and the `next_moon_quarter` arm `0` (killed by
`quarters_follow_in_cycle_order`, after 65 s). Lines may have moved; places are named by function and operator.

## Equivalent (22)

| Location | Mutation | Reason |
|---|---|---|
| illumination.rs 78 (phase_angle) | `>` to `>=` | At equal distances both branches select the same value, so `scale` is identical. |
| phases.rs 133 (residual) | `>` to `>=` | `wrap_tau` returns a value in `[0, tau)`; a value exactly equal to `PI` gives `PI` or `-PI`, and only an exact float tie reaches it. |
| phases.rs 194 (next_moon_quarter) | `<` to `<=` | `ga == 0.0` needs a residual of exactly zero, which the float Moon and Sun series do not give. |
| phases.rs 197 (next_moon_quarter) | `<` to `<=` | `residual(mid) == 0.0` exactly does not occur for a bisection midpoint. |
| phases.rs 248 (lunar_crossing) | `<` to `<=`, `>` to `>=` | A latitude or distance slope of exactly 0.0 does not occur at a sample. |
| phases.rs 249 (lunar_crossing) | `<` to `<=` | `ga == 0.0` exactly does not occur, so `rising` is unchanged. |
| phases.rs 252 (lunar_crossing) | `<` to `<=` | `value(mid) == 0.0` exactly does not occur for a midpoint. |
| phases.rs 376 (shadow_separation) | `+` to `-` | `wrap_tau(x + PI)` and `wrap_tau(x - PI)` are equal modulo tau, and `angular_separation` uses the longitude only through sines and cosines. |
| phases.rs 392 (greatest_eclipse) | `<` to `<=` | `difference(mid) == 0.0` exactly does not occur. |
| phases.rs 404 (greatest_eclipse) | `<` to `<=` | `separation == umbra + radius` exactly does not occur for floats from `asin` and the Moon series. |
| phases.rs 445 (next_lunar_eclipse) | `>` to `>=` | Needs `eclipse.jd_tt == jd_tt` to the bit, and the search starts after `jd_tt`, so a tie needs a bisection midpoint to equal the start exactly. |
| phases.rs 492 (axis_geometry) | `-` to `+` | The mutated term is `m[2] - s[2]` where `s[2]` is the literal `0.0`. |
| phases.rs 504 (axis_distance) | `/` to `*` | `axis_distance` only feeds `difference`, the sign of which is the same for a positive constant factor (checked by hand: tests pass); the reported distance comes from `greatest_solar` itself. |
| phases.rs 518 (greatest_solar) | `<` to `<=` | `difference(a) == 0.0` exactly does not occur. |
| phases.rs 528 (greatest_solar) | `\|\|` to `&&` | `distance = perp / R`, so `distance >= 1.0` and `perp >= R` differ only by one rounding at the exact tie. |
| phases.rs 534 (greatest_solar) | `>` to `>=` | Equal lengths of the two cone sides need an exact float tie. |
| phases.rs 540 (greatest_solar) | `<` to `<=` | `perp == R + radius` exactly does not occur. |
| sun.rs 134 (equation_of_time) | `>` to `>=` | `e` is exactly `PI` only on an exact float tie. |
| sun_events.rs 213 (next_solar_longitude) | `-` to `+`, `-` to `/`, `<` to `<=` | Over a one-day step the Sun moves about 0.017 rad, so `rb - ra` is far below 1.0; with `ra < 0 <= rb` the sum and the quotient are also below 1.0; `rb - ra == 1.0` is not reachable. |

(Count: 22 mutants of the task list; rows with two mutations count two.)

## Time-out mutants (18): does a loop limit stop them?

| Location | Mutation | Limit? |
|---|---|---|
| phases.rs 183, 184, 186 (next_moon_quarter) | `%` to `+`, `%` to `/`, delete arm 0, delete arm 2 | Yes. The quarter label is wrong; callers like `next_lunar_eclipse` loop until Full, which is stopped by `check_jd` (range limit) after many calls, so the run is long but ends. |
| phases.rs 195 (next_moon_quarter) | `-` to `+`, `-` to `/` | **No limit.** `while b + a > 2^-30` or `b / a > 2^-30` stays true, so the bisection never stops. |
| phases.rs 197 (next_moon_quarter) | `<` to `==` | Bisection width halves each pass regardless of the branch, so it ends; the long run comes from the wrong quarter search. |
| phases.rs 250 (lunar_crossing) | `-` to `+`, `-` to `/` | **No limit** on the bisection `while`. |
| phases.rs 390 (greatest_eclipse) | `-` to `+`, `-` to `/` | **No limit** on the bisection `while`. |
| phases.rs 439 (next_lunar_eclipse) | `+` to `-` | The `loop` runs until `Full`; cursor moves back, so it may repeat the same quarter. The outer `for _ in 0..8` does not bound the inner `loop`. **No limit** on the inner loop. |
| phases.rs 516 (greatest_solar) | `-` to `+`, `-` to `/` | **No limit** on the bisection `while`. |
| sun.rs 85, 98 (sun_position) | `+` to `*`, `-` to `/` | Straight-line code; the long run comes from the callers that iterate on a wrong longitude. |
| sun_events.rs 214 (next_solar_longitude) | `-` to `+`, `-` to `/` | **No limit** on the bisection `while`. |

The code was not changed in this row. The unbounded loops are the bisection `while b - a > 2^-30` loops at
phases.rs 195, 250, 390, 516, sun_events.rs 214, and the inner `loop` at phases.rs 439.
