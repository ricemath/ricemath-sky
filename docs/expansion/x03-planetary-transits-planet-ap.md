# X03: planetary transits and planet apsides

Status on 2026-12-15: a search of `src/` found no planetary transit and no planet apsis function (the
existing apsis functions are lunar). Both are **built** in `src/planet_events.rs`
(module `ricemath_sky::planet_events`, Rust crate only). `PLAN.md` lists planetary transits as "later,
not in 0.1"; no recorded decision or licence forbids them.

## Functions

| Item | State |
|---|---|
| planet perihelion / aphelion, two-body method | built: `next_apsis_kepler` |
| planet perihelion / aphelion, extremum of the distance | built: `next_apsis_search` |
| planetary transit across the Sun (geocentric) | built: `planet_transit_search` |
| planet positions, orbital element tables | left out (see below) |

```rust
pub fn next_apsis_kepler(jd_tt: f64, apsis: Apsis, orbit: &Orbit) -> Result<ApsisEvent, Error>

pub fn next_apsis_search<F>(jd_tt: f64, apsis: Apsis, step_days: f64, distance_au: F)
    -> Result<ApsisEvent, Error>
where F: FnMut(f64) -> Result<f64, Error>

pub fn planet_transit_search<S, P>(query: &TransitQuery, sun: S, planet: P)
    -> Result<Option<Transit>, Error>
where S: FnMut(f64) -> Result<SkyPosition, Error>, P: FnMut(f64) -> Result<SkyPosition, Error>
```

Types: `Apsis { Perihelion, Aphelion }`, `Orbit { epoch_jd_tt, mean_anomaly, mean_motion,
semi_major_axis, eccentricity }`, `ApsisEvent { jd_tt, distance }`, `SkyPosition { right_ascension,
declination, distance }`, `TransitQuery { jd_tt_start, jd_tt_end, sun_radius_km, planet_radius_km }`,
`Transit { exterior_ingress, interior, greatest, exterior_egress, min_separation }`.

Units: TT Julian days, radians, au, km for the radii. Dates within 365250 days of J2000.0. The other
ranges, the errors and one example are in the rustdoc of each function. The items are not re-exported
at the crate root.

The two apsis methods differ: the two-body passage ignores perturbations. The abbreviations `kepler`
and `search` name the method.

## Method and citations

No external source text was read (`read: none`). The methods are Kepler two-body motion, golden-section
search, bisection, and disc contact where the separation of the centres equals the sum or difference of
the semi-diameters `asin(radius / distance)`.

## Reference values

`tests/planet_events.rs` computes its references from closed forms: Kepler's equation
`M = E - e sin E`, `r = a (1 - e cos E)`, and the right spherical triangle `cos sep = cos b cos x`.
They are independent of the crate code. No real ephemeris or published transit table is compared,
so the accuracy against observed transits is not measured; it depends on the positions that the caller
gives.

## Left out

- **Planet positions and element tables.** The crate has no planet theory. `PLAN.md` lists planets
  (VSOP87) as a separate later item, and no element table was read. The caller gives positions or
  elements.
- **Topocentric transit contacts and the position angles of contacts.** Not in the task. A caller can
  give topocentric places to `planet_transit_search`.
- **Light time, aberration.** The caller's positions must include them.
- **A `spec/*.yaml` file with routes O, X and P and a generated fixture** (`AGENTS.md` 5.3). It needs
  changes in `tools/` (the module list of `tools/check_specs.py` and the fixture generator), which a
  function row may not edit. `tools/check_specs.py` does not check this module.
- **Go port, built.** `go/planet_events.go` has `NextApsisKepler`, `NextApsisSearch` and
  `PlanetTransitSearch`; `go/planet_events_test.go` repeats the closed-form tests of the Rust crate.
  They take callbacks or structs, so the generic runner of `go/sverif_recheck_test.go` cannot call
  them: its Rust-only list keeps their names and the counts stay 50.
- **C and WebAssembly, built.** `capi/include/ricemath_sky.h` declares `rm_sky_next_apsis_kepler`,
  `rm_sky_next_apsis_search` and `rm_sky_planet_transit_search`; `wasm/js/sky.js` and
  `wasm/js/sky.d.ts` export the three functions. `capi/tests/planet_events.rs` and the tests in
  `wasm/src/lib.rs` compare their results with the Rust crate bit for bit.
- **MATLAB/Octave, built.** `ricemath.sky.next_apsis_kepler`, `next_apsis_search` and
  `planet_transit_search`; `matlab/tests/test_replay.m` compares them with Rust bit for bit.
- **Excel (Office.js and XLL), built in part.** `SKY.NEXT_APSIS_KEPLER` only. `next_apsis_search` and
  `planet_transit_search` take functions as inputs, which a worksheet cell cannot hold.
- **Ada port, built.** `Ricemath_Sky.Planet_Events` (`ada/src/`) has `Next_Apsis_Kepler`,
  `Next_Apsis_Search` and `Planet_Transit_Search`; `ada/tests/src/planet_event_tests.adb` repeats
  the closed-form tests of the Rust crate with the same tolerances, for `Long_Float` only (a
  `Float` Julian day is too coarse for a search).
- **Perl binding, built.** `Math::RiceMath::Sky::PlanetEvents` calls the C library with the three
  functions; `perl/t/04-planet-events.t` repeats the closed-form tests. It is a module of its own,
  so the 50 replayed functions of `Math::RiceMath::Sky` do not change.
- **Other languages.** Python has no binding for these functions.
