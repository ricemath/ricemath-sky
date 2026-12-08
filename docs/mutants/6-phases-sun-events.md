Mutants not caught before this row: 27; killed by this row: 1; listed as equivalent: 21; not killed and not equivalent: 5.

# Mutants of `src/phases.rs`, `src/sun_events.rs`, `src/illumination.rs` and `src/sun.rs`

Tests: the `#[cfg(test)]` module of `src/phases.rs` (private `greatest_solar`):
`solar_kind_agrees_with_exact_disk_sizes` and `solar_touch_agrees_with_exact_cone_near_the_limit`.
They compare the kind and the touch flag of `greatest_solar` with an independent exact geometry: a
ray-sphere intersection with the disk sizes from `asin`, and the exact tangent cone of the Sun and
Moon spheres (half angle `asin((R_sun + R_moon) / length)`). The near-limit start days were found
by a one-time scan of the model range with that exact geometry; they are inputs, not reference values.

The `cargo mutants` command of the row was not allowed to run in this session. Each mutant below
was judged by its code; the killed one was made by hand, the named test failed, and the file was
restored, as the fallback of the row says.

## Killed

| Location | Mutation | Test |
|---|---|---|
| phases.rs 527:59 (greatest_solar) | `+` to `-` | `phases::tests::solar_touch_agrees_with_exact_cone_near_the_limit` (three new Moons with a penumbral margin of 6 to 8 km; the mutant reduces the radius by about 8.8 km) |

## Equivalent

| Location | Mutation | Why no test can see it |
|---|---|---|
| illumination.rs 78:36 (phase_angle) | `>` to `>=` | When the two distances are equal, both branches give the same `scale` value. |
| phases.rs 133:13 (residual) | `>` to `>=` | Only a wrapped residual exactly equal to the double `PI` changes, and `fmod` of a longitude difference does not give that value at a sampled time. |
| phases.rs 194:15 (next_moon_quarter) | `<` to `<=` | Only a residual of exactly `0.0` at a one-day sample changes the bracket test. |
| phases.rs 197:43 (next_moon_quarter) | `<` to `<=` | Only a residual of exactly `0.0` at a bisection midpoint changes the side that is kept. |
| phases.rs 248:16 (lunar_crossing) | `<` to `<=` | Only a sampled value of exactly `0.0` changes the bracket test. |
| phases.rs 248:43 (lunar_crossing) | `>` to `>=` | Only a sampled value of exactly `0.0` changes the bracket test. |
| phases.rs 249:29 (lunar_crossing) | `<` to `<=` | The branch is entered only when `ga` is not zero, so `ga <= 0` equals `ga < 0` there. |
| phases.rs 252:33 (lunar_crossing) | `<` to `<=` | Only a value of exactly `0.0` at a bisection midpoint changes the side that is kept. |
| phases.rs 392:29 (greatest_eclipse) | `<` to `<=` | Only a separation difference of exactly `0.0` at a midpoint changes the side that is kept. |
| phases.rs 404:26 (greatest_eclipse) | `<` to `<=` | Only a separation exactly equal to `umbra + radius` changes the kind. |
| phases.rs 445:65 (next_lunar_eclipse) | `>` to `>=` | Only a penumbral magnitude of exactly `0.0` changes the result. |
| phases.rs 492:45 (axis_geometry) | `-` to `+` | `s[2]` is the constant `0.0` (line 486), so `m[2] - 0.0` and `m[2] + 0.0` are equal. |
| phases.rs 504:32 (axis_distance) | `/` to `*` | `axis_distance` is used only through the sign of a difference, and scaling by a positive constant keeps every sign. |
| phases.rs 518:29 (greatest_solar) | `<` to `<=` | Only an axis distance difference of exactly `0.0` at a midpoint changes the side that is kept. |
| phases.rs 528:35 (greatest_solar) | `\|\|` to `&&` | `distance` is `perp / EARTH_EQUATORIAL_RADIUS_KM` (line 526), so the two tests agree except within one rounding of the limit. |
| phases.rs 534:45 (greatest_solar) | `>` to `>=` | Only an exact equality of the two products at the total or annular limit changes the kind. |
| phases.rs 540:24 (greatest_solar) | `<` to `<=` | Only an axis distance exactly equal to the Earth radius plus the penumbral radius changes `touches`. |
| sun.rs 134:13 (equation_of_time) | `>` to `>=` | The wrapped value is near `0` or near `2 pi`, never exactly the double `PI`. |
| sun_events.rs 213:40 (next_solar_longitude) | `-` to `+` | With `ra < 0 <= rb` and one day of solar motion (about 0.017 rad), `rb + ra` is below `1.0` as `rb - ra` is. |
| sun_events.rs 213:40 (next_solar_longitude) | `-` to `/` | With `ra < 0 <= rb` the quotient `rb / ra` is at most `0`, so it is below `1.0` as `rb - ra` is. |
| sun_events.rs 213:45 (next_solar_longitude) | `<` to `<=` | `rb - ra` is about 0.017 rad at a true crossing, never exactly `1.0`. |

## Not killed and not equivalent

| Location | Mutation | Reason |
|---|---|---|
| phases.rs 376:41 (shadow_separation) | `+` to `-` | `wrap_tau(x - pi)` differs from `wrap_tau(x + pi)` only by the rounding of a `2 pi` shift; no exact reference has that precision. |
| phases.rs 533:82 (greatest_solar) | `-` to `+` | Hand-tested: survives. The near point moves by about `perp^2 / R`; no central eclipse of the 30-year scan is that close to the total or annular limit. |
| phases.rs 533:82 (greatest_solar) | `-` to `/` | Not hand-tested in this session: the near point moves to the geocentre plane (about 1.7 % in disk ratio); `solar_kind_agrees_with_exact_disk_sizes` checks central eclipses with a ratio within 1 % of 1 and is expected to kill it. |
| phases.rs 533:89 (greatest_solar) | `*` to `+` | Not hand-tested: `sqrt(R^2 - 2 perp)` is about `R`, as if the axis passed through the geocentre; expected to be killed by the same test for an off-centre near-limit eclipse. |
| phases.rs 533:89 (greatest_solar) | `*` to `/` | Not hand-tested: `sqrt(R^2 - 1)` is about `R`; the same as above. |

## Timeouts (test run over 120 s)

| Location | Mutation | Does a limit stop the loop? |
|---|---|---|
| phases.rs 183:27 (next_moon_quarter) | `%` to `+` | No limit: `k + 4` never selects `Full`, so the inner `loop` of `next_lunar_eclipse` (no iteration count) runs until the date leaves the model range. |
| phases.rs 183:27 (next_moon_quarter) | `%` to `/` | No limit: `k / 4` never selects `Full`; the same inner `loop` of `next_lunar_eclipse`. |
| phases.rs 184:9 (next_moon_quarter) | delete match arm 0 | No limit: `New` is never returned, so the inner `loop` of `next_solar_eclipse` has no iteration count. |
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
| sun.rs 85:25 (sun_position) | `+` to `*` | Not traced in this session; the slow run comes from a search loop that calls `sun_position`. |
| sun.rs 98:33 (sun_position) | `-` to `/` | Not traced in this session; the same as above. |
| sun_events.rs 214:21 (next_solar_longitude) | `-` to `+` | No limit: the bisection `while` ends only on the width. |
| sun_events.rs 214:21 (next_solar_longitude) | `-` to `/` | No limit: the same bisection `while`. |
