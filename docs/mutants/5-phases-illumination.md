Mutants not caught before this row: 35; killed by this row: 8; listed as equivalent: 21; not killed and not equivalent: 6.

# Mutants of `src/phases.rs`, `src/illumination.rs`, `src/sun_events.rs` and `src/sun.rs`

Tests: `tests/mutants_5_phases_illumination.rs` (public `phase_angle`) and the `#[cfg(test)]` module
of `src/phases.rs` (private `greatest_eclipse` and `greatest_solar`). Line and column numbers are
those of the mutation list of the row; the production lines did not move.

The `cargo mutants` command of the row could not be run in this session (the tool is installed, but
its run was not allowed). Each killed mutant below was made by hand, the named tests were run and
failed, and the file was restored, as the fallback of the row says.

## Killed

| Location | Mutation | Test |
|---|---|---|
| illumination.rs 78:36 (phase_angle) | `>` to `<` | `far_sun_and_near_moon_scale_by_the_larger_distance` |
| illumination.rs 78:36 (phase_angle) | `>` to `==` | `far_sun_and_near_moon_scale_by_the_larger_distance` |
| illumination.rs 84:32 (phase_angle) | `>` to `>=` | `scale_exactly_at_the_upper_limit_is_not_scaled` |
| illumination.rs 84:51 (phase_angle) | `<` to `<=` | `scale_exactly_at_the_lower_limit_is_not_scaled` |
| illumination.rs 84:51 (phase_angle) | `<` to `==` | `tiny_distances_are_scaled_up` |
| illumination.rs 84:51 (phase_angle) | `<` to `>` | `ordinary_distances_keep_the_unscaled_arithmetic` |
| phases.rs 385:30 (greatest_eclipse) | `\|\|` to `&&` | `phases::tests::lunar_bracket_without_a_minimum_is_rejected` |
| phases.rs 511:30 (greatest_solar) | `\|\|` to `&&` | `phases::tests::solar_bracket_without_a_minimum_is_rejected` |

## Equivalent

| Location | Mutation | Why no test can see it |
|---|---|---|
| illumination.rs 78:36 (phase_angle) | `>` to `>=` | When the two distances are equal, both branches give the same `scale` value. |
| phases.rs 133:13 (residual) | `>` to `>=` | Only a wrapped residual exactly equal to the double `PI` changes, and the longitude difference minus a multiple of `pi/2` reduced by `fmod` does not give that value at a sampled time. |
| phases.rs 194:15 (next_moon_quarter) | `<` to `<=` | Only a residual of exactly `0.0` at a one-day sample changes the bracket test. |
| phases.rs 197:43 (next_moon_quarter) | `<` to `<=` | Only a residual of exactly `0.0` at a bisection midpoint changes the side that is kept. |
| phases.rs 248:16 (lunar_crossing) | `<` to `<=` | Only a sampled value of exactly `0.0` (latitude or distance difference) changes the bracket test. |
| phases.rs 248:43 (lunar_crossing) | `>` to `>=` | Only a sampled value of exactly `0.0` changes the bracket test. |
| phases.rs 249:29 (lunar_crossing) | `<` to `<=` | The branch is entered only when `ga` is not zero (both bracket terms need `ga < 0` or `ga > 0`), so `ga <= 0` equals `ga < 0` there. |
| phases.rs 252:33 (lunar_crossing) | `<` to `<=` | Only a value of exactly `0.0` at a bisection midpoint changes the side that is kept. |
| phases.rs 392:29 (greatest_eclipse) | `<` to `<=` | Only a separation difference of exactly `0.0` at a midpoint changes the side that is kept. |
| phases.rs 404:26 (greatest_eclipse) | `<` to `<=` | Only a separation exactly equal to `umbra + radius` changes the kind. |
| phases.rs 445:65 (next_lunar_eclipse) | `>` to `>=` | Only a penumbral magnitude of exactly `0.0` changes the result. |
| phases.rs 492:45 (axis_geometry) | `-` to `+` | `s[2]` is the constant `0.0` (the Sun is on the ecliptic), so `m[2] - 0.0` and `m[2] + 0.0` give the same `w` and the same dot products. |
| phases.rs 504:32 (axis_distance) | `/` to `*` | `axis_distance` is used only through the sign of a difference in the bisection, and scaling by the positive constant `EARTH_EQUATORIAL_RADIUS_KM` or its inverse keeps every sign. |
| phases.rs 518:29 (greatest_solar) | `<` to `<=` | Only an axis distance difference of exactly `0.0` at a midpoint changes the side that is kept. |
| phases.rs 528:35 (greatest_solar) | `\|\|` to `&&` | `distance` is `perp / EARTH_EQUATORIAL_RADIUS_KM`, so `distance >= 1` and `perp >= EARTH_EQUATORIAL_RADIUS_KM` are the same test. |
| phases.rs 534:45 (greatest_solar) | `>` to `>=` | Only an exact equality of the two products at the total or annular limit changes the kind. |
| phases.rs 540:24 (greatest_solar) | `<` to `<=` | Only an axis distance exactly equal to the Earth radius plus the penumbral radius changes `touches`. |
| sun.rs 134:13 (equation_of_time) | `>` to `>=` | The wrapped value is the equation of time near `0` or near `2 pi`, never exactly the double `PI`. |
| sun_events.rs 213:40 (next_solar_longitude) | `-` to `+` | The branch needs `ra < 0 <= rb` with one day of solar motion (about 0.017 rad), so `rb + ra` is below `1.0` as `rb - ra` is. |
| sun_events.rs 213:40 (next_solar_longitude) | `-` to `/` | With `ra < 0 <= rb` the quotient `rb / ra` is at most `0`, so it is below `1.0` as `rb - ra` is. |
| sun_events.rs 213:45 (next_solar_longitude) | `<` to `<=` | `rb - ra` is about 0.017 rad at a true crossing, never exactly `1.0`. |

## Not killed and not equivalent

| Location | Mutation | Reason |
|---|---|---|
| phases.rs 376:41 (shadow_separation) | `+` to `-` | `wrap_tau(x - pi)` differs from `wrap_tau(x + pi)` only by the rounding of a `2 pi` shift, far below the tolerances of `tests/data/lunar_eclipse.tsv`; no exact reference exists. |
| phases.rs 527:59 (greatest_solar) | `+` to `-` | The penumbral radius changes by about 9 km; no eclipse of `tests/data/solar_eclipse.tsv` has its axis that close to the touch limit. |
| phases.rs 533:82 (greatest_solar) | `-` to `+` | The near point moves along the axis, but no eclipse of the fixtures is close enough to the total or annular limit to change its kind. |
| phases.rs 533:82 (greatest_solar) | `-` to `/` | The same as above. |
| phases.rs 533:89 (greatest_solar) | `*` to `+` | The same as above. |
| phases.rs 533:89 (greatest_solar) | `*` to `/` | The same as above. |

## Timeouts (test run over 120 s)

| Location | Mutation | Does a limit stop the loop? |
|---|---|---|
| phases.rs 183:27 (next_moon_quarter) | `%` to `+` | No limit: `k + 4` never selects `Full`, so the inner `loop` of `next_lunar_eclipse` (no iteration count) runs until the date leaves the model range. |
| phases.rs 183:27 (next_moon_quarter) | `%` to `/` | No limit: `k / 4` is 0 or 1, never `Full`; the same inner `loop` of `next_lunar_eclipse`. |
| phases.rs 186:9 (next_moon_quarter) | delete match arm 2 | No limit: `Full` is never returned; the same inner `loop` of `next_lunar_eclipse`. |
| phases.rs 195:21 (next_moon_quarter) | `-` to `+` | No limit: the bisection `while` ends only on the width, and `b + a` stays above `2^-30`. |
| phases.rs 195:21 (next_moon_quarter) | `-` to `/` | No limit: `b / a` is near 1 and stays above `2^-30`. |
| phases.rs 197:43 (next_moon_quarter) | `<` to `==` | The bisection ends, but it returns the start of the bracket, so the inner `loop` of `next_lunar_eclipse` advances by as little as `1e-7` day with no iteration count. |
| phases.rs 250:21 (lunar_crossing) | `-` to `+` | No limit: the bisection `while` ends only on the width. |
| phases.rs 250:21 (lunar_crossing) | `-` to `/` | No limit: the same bisection `while`. |
| phases.rs 390:13 (greatest_eclipse) | `-` to `+` | No limit: the same bisection `while`. |
| phases.rs 390:13 (greatest_eclipse) | `-` to `/` | No limit: the same bisection `while`. |
| phases.rs 439:30 (next_lunar_eclipse) | `+` to `-` | No limit: the cursor moves back and the same quarter is found again by the inner `loop`. |
| phases.rs 516:13 (greatest_solar) | `-` to `+` | No limit: the same bisection `while`. |
| phases.rs 516:13 (greatest_solar) | `-` to `/` | No limit: the same bisection `while`. |
| sun_events.rs 214:21 (next_solar_longitude) | `-` to `+` | No limit: the bisection `while` ends only on the width. |
| sun_events.rs 214:21 (next_solar_longitude) | `-` to `/` | No limit: the same bisection `while`. |
