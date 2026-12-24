Start: inspect state of Go U/Propagate work, review findings, run go tests.
Wrote go/uncertain_sun.go (sun group duals). Next: build, test vs finite differences, commit, then moon.
Moon group (position/topocentric/horizontal) done+tested, committed. Next: moon_illumination, lunar_shadow_radii; then event functions.
Illumination+shadow radii done, committed. Next: event functions (apsis/node/eclipse start-day group).
Event start-only group (apsis, node, eclipses, quarter) done+tested. Remaining: next_solar_longitude, rise/set, twilight, next_apsis_kepler, reference replay, docs. Running full go test.
next_solar_longitude done+tested. Remaining for continuation: rise/set (moon,sun), twilight, next_apsis_kepler, reference-table replay of Rust diagnostic cases, docs/go.md. Running gate.
- 2026-12-24T12:31:06Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/worker-notes/demand-ae00b86c537e4ee4bc3b00d13e10e30d.md, go/uncertain_calls_test.go, go/uncertain_events.go, go/uncertain_events_test.go, go/uncertain_moon.go, go/uncertain_parallax.go, go/uncertain_phases.go, go/uncertain_solar_longitude.go, go/uncertain_solar_longitude_test.go, go/uncertain_sun.go, go/uncertain_sun_test.go.
Gate fails in sverif complete_documentation_audit: it also lists plain Go functions (AngularSeparation, Float), so it looks to predate this change; not confirmed on the base. Final: sun, moon, illumination, event, solar-longitude groups committed; rise/set, twilight, kepler, replay, docs remain.
