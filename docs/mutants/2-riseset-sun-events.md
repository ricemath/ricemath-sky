Previously uncaught: 19; killed by this row: 15; equivalent: 4.

The locations below use the original production line numbers, unchanged by this
row. Tests exercise exact floating-point bits, errors, callback counts and event
presence; no production code or reference data is changed.

| Location | Mutation | Evidence |
| --- | --- | --- |
| `math.rs:14`, `wrap_tau` | `<` to `<=` | `wrapping_preserves_negative_zero_bits` detects the lost negative-zero sign. |
| `riseset.rs:43`, `wrap_pi` | `>` to `>=` | `antipode_is_positive_pi` requires positive pi at either antipode. |
| `riseset.rs:65`, `place` | `&&` to `||` | `each_invalid_body_field_is_rejected` requires `NoValue` for each invalid field. |
| `riseset.rs:66`, `place` | `&&` to `||` | `each_invalid_body_field_is_rejected` requires `NoValue` for nonfinite altitude and out-of-range declination. |
| `riseset.rs:84`, `bisect` | `>` to `>=` | `exact_bracket_tolerance_needs_no_evaluation` requires zero evaluations at the exact width limit. |
| `riseset.rs:86`, `bisect` | `<` to `<=` | `exact_root_stays_on_nonnegative_side` checks both directions with a midpoint exactly at zero. |
| `riseset.rs:182`, `rise_transit_set` | `<` to `<=` | `zero_altitude_at_left_endpoint_is_not_a_rise` rejects an initial zero followed by positive altitude residuals. |
| `riseset.rs:187`, `rise_transit_set` | `<` to `<=` | `constant_threshold_has_no_set_or_transit` rejects a spurious set on a zero plateau. |
| `riseset.rs:192`, `rise_transit_set` | first `<` to `<=` | `constant_threshold_has_no_set_or_transit` rejects a transit on an hour-angle zero plateau. |
| `riseset.rs:192`, `rise_transit_set` | `-` to `+` | `large_hour_angle_jump_is_not_upper_transit` rejects a jump from -2 to +2 radians. |
| `riseset.rs:192`, `rise_transit_set` | `-` to `/` | `large_hour_angle_jump_is_not_upper_transit` rejects the same discontinuity despite its negative ratio. |
| `riseset.rs:192`, `rise_transit_set` | final `<` to `<=` | `exactly_half_turn_jump_is_not_upper_transit` excludes a jump exactly equal to pi. |
| `sun_events.rs:179`, `solar_residual` | `>` to `>=` | `solar_antipode_has_positive_residual` requires positive pi at the antipodal target. |
| `sun_events.rs:214`, `next_solar_longitude` | `>` to `>=` | `solar_exact_midpoint_root_uses_strict_sign_and_width` distinguishes the final midpoint's bits at the exact width limit. |
| `sun_events.rs:216`, `next_solar_longitude` | `<` to `<=` | `solar_exact_midpoint_root_uses_strict_sign_and_width` distinguishes which bracket endpoint retains an exact root. |

## Equivalent mutations

| Location | Mutation | Code fact making it equivalent |
| --- | --- | --- |
| `sun.rs:134`, `equation_of_time` | `>` to `>=` | Within the checked ten-century domain the centre and longitude corrections are below 0.04 radian and positive-cosine obliquity keeps right ascension within pi/2 of apparent longitude, so the wrapped equation cannot equal pi. |
| `sun_events.rs:213`, `next_solar_longitude` | `-` to `+` | The short solar series advances by less than 0.03 radian per day throughout the checked domain, so `ra < 0 <= rb` brackets a zero crossing with both residual magnitudes below 0.03 and either their sum or difference is strictly below 1. |
| `sun_events.rs:213`, `next_solar_longitude` | `-` to `/` | At every reachable negative-to-nonnegative daily bracket the difference is below 0.03 while `rb / ra` is nonpositive, so both expressions pass the comparison with 1. |
| `sun_events.rs:213`, `next_solar_longitude` | final `<` to `<=` | At every reachable negative-to-nonnegative daily bracket the residual difference is below 0.03, so it never equals 1. |

The daily-motion bound follows from the derivatives of the stated low-degree
longitude polynomials and three bounded sine terms for `|T| <= 10`; the backwards
jump at the residual's antipode has positive-to-negative signs and fails the
preceding sign guard. These equivalences concern reachable solar states, not
arbitrary residual pairs.

## Timeout mutations

| Location | Mutation | Iteration limit |
| --- | --- | --- |
| `riseset.rs:84`, `bisect` | `b - a` to `b + a` | None: positive Julian-day endpoints keep the condition true after the midpoint stops changing. |
| `riseset.rs:84`, `bisect` | `b - a` to `b / a` | None: positive Julian-day endpoints keep the quotient near 1 after the midpoint stops changing. |
| `sun_events.rs:214`, `next_solar_longitude` | `b - a` to `b + a` | None in the inner loop: the 370-step outer limit cannot stop a bisection whose positive endpoint sum remains large. |
| `sun_events.rs:214`, `next_solar_longitude` | `b - a` to `b / a` | None in the inner loop: the outer limit cannot stop a bisection whose positive endpoint quotient remains near 1. |

No real-code defect was found; the four nonterminating mutations are recorded
without changing production loops. The new direct bisection tests can also catch
a timeout mutation before an event search reaches its unbounded loop:
`exact_root_stays_on_nonnegative_side` asserts the one-evaluation budget inside
the callback, so an extra iteration fails immediately.

## Validation

The focused run (`cargo test --offline --locked -j 2 -p ricemath-sky --lib
--test mutants_2_riseset_sun_events`) passes all 12 unit tests and five integration
tests; both suites report less than 0.01 seconds. Mutation checks use
cargo-mutants 27.1.0 with two jobs to respect the repository's CPU limit.
`tools/gate.sh` exits successfully with `GATE GREEN`; its lint caches were placed
under `target/cache` using `XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` because the
default cache directory is read-only.

The full four-file sweep tested 293 mutants: 280 caught, four missed, six
unviable and three timeouts. Every missed mutation appears in the equivalent
table above. A repeat with `--iterate` rechecked the seven missed or timed-out
mutations after the callback-budget assertion was strengthened, reusing the
previous caught and unviable outcomes: one caught, the same four equivalents
missed, and two solar bisection timeouts. The previously timed-out `bisect`
subtraction-to-addition mutation now fails the callback-budget assertion.
