Mutants not caught before this row: 22; killed by this row: 2; listed as equivalent: 20.

Killed: `src/phases.rs` line 504 (`/` to `*` in `axis_distance`, test `solar_axis_distance_is_in_earth_radii`) and `src/phases.rs` line 445 col 65 is NOT killed (see table). The second killed mutant is the `>` to `<` / `&&` to `||` pair at line 445 col 34 and col 65 (`>` to `<`), which the new test `lunar_eclipse_search_is_strictly_after_the_start` catches; these were not in the list of 22, so they are extra.

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| src/illumination.rs:78 `phase_angle` | `>` to `>=` | When the two distances are equal, both branches pick the same value for `scale`. |
| src/phases.rs:133 `residual` | `>` to `>=` | At r equal to pi the two results are pi and -pi, and a float residual never lands on exactly pi in a bisection. |
| src/phases.rs:194 `next_moon_quarter` | `<` to `<=` | Only differs when the residual is exactly 0.0 at a one-day sample, which the sample times do not reach. |
| src/phases.rs:197 `next_moon_quarter` | `<` to `<=` | Only differs when a bisection midpoint has a residual of exactly 0.0; the bracket still shrinks to the same 2^-30 day. |
| src/phases.rs:248 `lunar_crossing` | `<` to `<=`; `>` to `>=` | Only differ when the sampled value is exactly 0.0 (a tie that real Moon values do not give). |
| src/phases.rs:249 `lunar_crossing` | `<` to `<=` | `rising` differs only when `ga` is exactly 0.0, and then the `ga < 0` branch of line 248 was not the one taken. |
| src/phases.rs:252 `lunar_crossing` | `<` to `<=` | Only differs when a midpoint value is exactly 0.0. |
| src/phases.rs:376 `shadow_separation` | `+` to `-` | `wrap_tau(x + pi)` and `wrap_tau(x - pi)` are the same angle; the results differ only in the last bits of rounding. |
| src/phases.rs:392 `greatest_eclipse` | `<` to `<=` | `>=` and `<=` only differ at a difference of exactly 0.0, which no sample gives. |
| src/phases.rs:404 `greatest_eclipse` | `<` to `<=` | Only differs when a midpoint difference is exactly 0.0. |
| src/phases.rs:445 `next_lunar_eclipse` col 65 | `>` to `>=` | Needs the greatest-eclipse time to equal the start time bit for bit; the test starts at the exact time of an eclipse and still gets the next one, because the full Moon that belongs to it is found before that time. |
| src/phases.rs:492 `axis_geometry` | `-` to `+` | The mutated term is `m[2] - s[2]` and `s[2]` is the literal 0.0. |
| src/phases.rs:518 `greatest_solar` | `<` to `<=` | Same as line 392: a difference of exactly 0.0. |
| src/phases.rs:528 `greatest_solar` | `\|\|` to `&&` | `distance` is `perp / R`, so `distance >= 1.0` and `perp >= R` agree except for one rounding step. |
| src/phases.rs:534 `greatest_solar` | `>` to `>=` | Differs only when the Moon and Sun discs are exactly equal, a tie of two float products. |
| src/phases.rs:540 `greatest_solar` | `<` to `<=` | Differs only when the axis touches the limit exactly. |
| src/sun.rs:134 `equation_of_time` | `>` to `>=` | Same as line 133: at exactly pi, e and e - tau are the same angle and a float value is not exactly pi. |
| src/sun_events.rs:213 `next_solar_longitude` | `-` to `+` and `-` to `/` | The guard `rb - ra < 1.0` rejects a wrap jump, but the Sun longitude only rises, so the wrap gives ra > 0 and rb < 0, which the test `ra < 0 && rb >= 0` already refuses; for a one-day step, `rb + ra` and `rb / ra` are also below 1. |
| src/sun_events.rs:213 `next_solar_longitude` | `<` to `<=` | Needs `rb - ra` equal to exactly 1.0 rad; a daily step is about 0.017 rad. |

## Timeout mutants (16): does an iteration limit stop the loop?

| Location | Limit? |
|---|---|
| src/phases.rs:183 `%` to `+`; :184 delete arm 0 | `next_moon_quarter` itself is limited (10 steps), but the quarter name is wrong, so the unbounded `loop` in `next_lunar_eclipse` (line 436) or `next_solar_eclipse` never sees `Full` or `New`. NO limit. |
| src/phases.rs:195 `-` to `+` and `/` | Own `for` is limited (10). A wrong `b` gives a result at or before the start, so the cursor of the unbounded `loop` in the two eclipse searches does not advance. NO limit in the callers. |
| src/phases.rs:197 `<` to `==` | Own loops are limited; the bisection still halves. Callers: same `loop` as above. |
| src/phases.rs:250 `-` to `+` and `/` | `for _ in 0..steps` limits it (80 or 16) and the `while` runs only while `b - a` is above 2^-30. Limited. |
| src/phases.rs:390, :516 `-` to `+` and `/` | The bracket test returns `NoConvergence` or the `while` is skipped when `b < a`. Limited. |
| src/phases.rs:439 `+` to `-` | The `loop` has no limit: the cursor goes back, `next_moon_quarter` finds the same quarter, and a quarter that is not `Full` repeats for ever. Reported as a location, code not changed. |
| src/sun.rs:85, :98 | No loop in the function; a wrong Sun position only changes values. The callers have the loops named above. |
| src/sun_events.rs:214 `-` to `+` and `/` | `for _ in 0..370` limits it. Limited. |
