Run start: sun group has sun_position_u only so far; plan: check sun group completeness, then add scope table entries and _u for remaining functions group by group; mark honestly PARTIAL if not all.
- Sun group (4 fns) already done at head. Added shared rise/set engine in src/riseset.rs (implicit derivative -f_p/f_t, day-edge jump). Next: moon_rise_set_u, sun_rise_set_u, twilight_u, next_solar_longitude_u, then phases.
- rise/set group (moon_rise_set, sun_rise_set, twilight) _u done + tests/uncertain_events.rs pass. Next: next_solar_longitude_u, phases.
- next_solar_longitude_u done+tested. Next: phases (illumination, quarter, shadow radii), others likely PARTIAL.
- phases: illumination, shadow radii, quarter done+tested. Remaining (not written): next_moon_apsis, next_moon_node, next_lunar_eclipse, next_solar_eclipse, local_solar_eclipse; also Monte Carlo/mpmath TSV. Now docs + pendingGo + checks.
- fast checks green (fmt, clippy, tests, doctests, check_specs, check_pages, go pending test). Not written: 5 phases fns, mpmath TSV, Monte Carlo. Final: PARTIAL.
