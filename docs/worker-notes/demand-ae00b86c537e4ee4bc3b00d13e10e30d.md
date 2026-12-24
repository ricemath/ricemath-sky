Start: inspect state of Go U/Propagate work, review findings, run go tests.
Wrote go/uncertain_sun.go (sun group duals). Next: build, test vs finite differences, commit, then moon.
Moon group (position/topocentric/horizontal) done+tested, committed. Next: moon_illumination, lunar_shadow_radii; then event functions.
Illumination+shadow radii done, committed. Next: event functions (apsis/node/eclipse start-day group).
Event start-only group (apsis, node, eclipses, quarter) done+tested. Remaining: next_solar_longitude, rise/set, twilight, next_apsis_kepler, reference replay, docs. Running full go test.
next_solar_longitude done+tested. Remaining for continuation: rise/set (moon,sun), twilight, next_apsis_kepler, reference-table replay of Rust diagnostic cases, docs/go.md. Running gate.
