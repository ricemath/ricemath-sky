# X05: topocentric events with caller refraction models

Task SKY-X05-TOPOCENTRIC-EVENTS-WITH-CALL-RS. Source: `sky/PLAN.md` ("Later, not in 0.1") names
"topocentric events with refraction models of the caller".

## Result

Every function that the name asks for is already in the crate. Nothing was built, and no code, test,
fixture or spec was changed.

Go (`go/`): this file lists nothing built, so this part adds no function.

| Item | Status | Evidence |
|---|---|---|
| Topocentric position of a body (parallax) | already present | `topocentric_equatorial` in `src/parallax.rs:201`; `geocentric_observer` in `src/parallax.rs:140`; spec `spec/parallax.yaml` |
| Topocentric Moon (apparent, no refraction) | already present | `moon_topocentric` in `src/moon.rs:455`; `moon_horizontal` in `src/moon.rs:495`; spec `spec/moon_local.yaml` |
| Refraction, Bennett cotangent form (from apparent altitude) | already present | `refraction_from_apparent` in `src/refraction.rs:100` |
| Refraction, Saemundsson form (from true altitude) | already present | `refraction_from_true` in `src/refraction.rs:163`; the two forms are the two published methods, both present |
| Rise, transit and set for any body, with a caller body and horizon | already present | `rise_transit_set` in `src/riseset.rs:175`; the body callback returns `BodyState { right_ascension, declination, standard_altitude }` |
| Solar and lunar events built on the above | already present | `sun_rise_set` in `src/sun_events.rs:108`, `twilight` in `src/sun_events.rs:172`, `moon_rise_set` in `src/moon_events.rs:90` |

## How a caller supplies a topocentric model and a refraction model

1. The caller gives a body function to `rise_transit_set`. Inside it, the body's position is
   topocentric when the function calls `topocentric_equatorial` (or `moon_topocentric`).
2. The caller sets `standard_altitude` in the returned `BodyState`. That value is the altitude that
   the crate compares with. It is where the caller's refraction model enters. For example, the caller
   can use `refraction_from_true` or `refraction_from_apparent` to compute it, then return it.
3. The event search (`rise_transit_set`) then finds the rise, transit and set under those inputs.

`moon_rise_set` already uses the Moon's standard altitude `0.7275 parallax - 0.5667 degree`
(`PLAN.md`, design point C8). `sun_rise_set` uses -50 arcminutes.

## Left out

- Nothing is left out for the named functions.
- A new public function that takes a refraction model as a closure, or a topocentric event function
  for planets, was not built. It is not named in the task text, and the caller can already build it
  with `rise_transit_set` and the functions above.

## C and WebAssembly exports (task SKY-X05-TOPOCENTRIC-EVENTS-WITH-CALL-C)

Every item in the table above is already exported. This task added no code.

- C ABI (`capi/src/lib.rs`): `rm_sky_topocentric_equatorial` (374), `rm_sky_refraction_from_apparent` (375),
  `rm_sky_refraction_from_true` (1162), `rm_sky_sun_rise_set` (381), `rm_sky_moon_rise_set` (382),
  `rm_sky_twilight` (414), `rm_sky_rise_transit_set` (449), `rm_sky_moon_topocentric` (974),
  `rm_sky_moon_horizontal` (1161). Agreement with Rust is checked in the unit tests at `capi/src/lib.rs:1885`
  onward and in `capi/tests/smoke.c` and `capi/tests/sverif_recheck.c` (run by the gate).
- WebAssembly (`wasm/src/lib.rs`): `topocentric_equatorial`, `refraction_from_apparent`, `refraction_from_true`,
  `sun_rise_set`, `moon_rise_set`, `twilight`, `rise_transit_set` (359), `moon_topocentric`, `moon_horizontal`
  (lines 118 to 143 and the handler table at line 91). Agreement with Rust is checked in the unit tests of
  `wasm/src/lib.rs` (from line 487) and by `wasm/tests/replay.mjs` and `wasm/js/sverif_recheck.mjs` (run by the gate).

## Ada and Perl (task SKY-X05-TOPOCENTRIC-EVENTS-WITH-CALL-ADAPL)

Every function in the table above is already present in the Ada port and the Perl binding. This task added no code.

- Ada (`ada/src/`): `Topocentric_Equatorial` (`ricemath_sky-parallax.ads:44`), `Refraction_From_Apparent` (`ricemath_sky-refraction.ads:28`), `Refraction_From_True` (`ricemath_sky-refraction.ads:33`), `Rise_Transit_Set` (`ricemath_sky-riseset.ads:45`), `Sun_Rise_Set` and `Twilight` (`ricemath_sky-sun_events.ads:15` and `:21`), `Moon_Rise_Set` (`ricemath_sky-moon_events.ads:13`), `Moon_Topocentric` and `Moon_Horizontal` (`ricemath_sky-moon.ads:17` and `:22`).
- Perl (`perl/lib/Math/RiceMath/Sky.pm`): `topocentric_equatorial`, `refraction_from_apparent`, `refraction_from_true` and `rise_transit_set` (binding table from line 55), `moon_topocentric` and `moon_horizontal` (line 83), `moon_rise_set`, `sun_rise_set` and `twilight` (lines 85 to 98).

## Python (task SKY-X05-TOPOCENTRIC-EVENTS-WITH-CALL-PY)

The Python stubs `python/pyrmathsky/__init__.pyi` and `python/pyrmathsky/_native_pyo3.pyi` already
declare every function of the table above. This task added no Python function. It documented units,
ranges and examples for each declared Python function in those two stubs, so that the documentation
audit in `tests/sverif.rs` (`complete_documentation_audit`) passes without report exceptions.

## Gate

`tools/gate.sh` was run on this head; see the final message for the result.

## MATLAB/Octave and Excel (task SKY-X05-TOPOCENTRIC-EVENTS-WITH-CALL-MLXL)

Nine functions are listed as built. Coverage found on this head, with no new code:

| Function | MATLAB/Octave (`matlab/generated/+ricemath/+sky/`) | Office.js (`excel/src/functions.ts`) |
|---|---|---|
| `topocentric_equatorial` | yes | yes |
| `refraction_from_apparent` | yes | yes |
| `refraction_from_true` | yes | yes |
| `sun_rise_set` | yes | yes |
| `moon_rise_set` | yes | yes |
| `twilight` | yes | yes |
| `rise_transit_set` | yes (takes a function handle `body`) | no |
| `moon_topocentric` | yes | yes |
| `moon_horizontal` | yes | yes |

- `rise_transit_set` is not in Office.js by design. It takes a caller callback for the body, and a
  spreadsheet custom function cannot supply one. The fixed-body Excel functions (`sun_rise_set`,
  `moon_rise_set`, `twilight`) cover the same events without a callback. The task text does not require
  a callback in Office.js, so this part adds no Office.js function.
- The XLL add-in (`excel-xll/`) is outside this task's scope. Its `excel-xll/src/udf_list.h` lacks
  `moon_topocentric`, `moon_horizontal` and `rise_transit_set`. That gap is not closed here.
- No MATLAB/Octave or Office.js code was added or changed by this task. MATLAB agreement checks are in
  `matlab/tests/test_shapes.m` and `matlab/tests/test_replay.m`. Office.js checks are in
  `excel/tests/part3.test.ts`.
