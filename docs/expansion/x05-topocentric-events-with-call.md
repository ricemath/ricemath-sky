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

## Gate

`tools/gate.sh` was run on this head; see the commit message and the final message for the result.
