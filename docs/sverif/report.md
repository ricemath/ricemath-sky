Release verification recheck 5, 2027-01-01. Grade B: F2 remains open.
Assigned base: `d1f43dcf848ccc645d61316bbbb6131398594dc3`.
The starting checkout head was `0dde4f2fab30f22b4a534979d3b2b19693f66dd9`.

This table and the recheck 5 findings supersede the historical results below.
Evidence measures agreement with the stated models, not physical ephemeris accuracy.
The original core uses f64; generated f32/ratio and measured forms now exist.
The library dependencies are libm and the owner-authorized num_core.
No implementation, fixture, oracle, plan or gate code is changed in this recheck.

| Statement ids | Result | Evidence and limits |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18, D1.19, D1.20 | yes | `tools/check_specs.py`: 23 specs, 54 functions, 77 implemented, all consistent; `fresh_oracle_points` compiles all specified calls. Public declarations and result fields in time/frames/sun/moon/phases modules match the adapters. |
| D1.21, D1.22, D1.23 | yes | Public result-field accesses compile in fresh adapters; constants read in `src/constants.rs`; original replay tests compile result types/enums and VERSION. |
| D1.24, D1.25, D1.26 | yes | Original f64 declarations and re-exports compile in fresh adapters; check_specs and number-form generator checks verify the present surface. Generated number forms are additional APIs, so the historical claim of no f32 signature is superseded. |
| D1.27 | SKIPPED | F2 limit: PLAN defines a new implementation of stated series, not an upstream port. No pinned authorized upstream source/data inventory is available offline. No complete-port claim or forbidden-source comparison is made. |
| D1.28, D1.29 | yes | Release inventory and spec checks retain the stated model limitations. Core forbids unsafe and has libm plus the owner-authorized num_core dependency. The focused verification suite is checked with std and no_std; this is not a full platform/gate result. |
| D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7 | yes | Fresh route O field-by-field replay and existing time/frames/sun/moon/parallax/refraction replay tests; existing fixture tolerances retained, including solar 1e-11 rad / 2e-13 au and the original lunar per-field table (longitude/RA 2e-10, latitude/declination 1e-10, parallax 1e-14 rad; distance 1e-6 km). |
| D2.8 | yes | F1 CLOSED: `phase_angle_extreme_distance` passes without ignore at the generated 40-digit oracle bound; `fresh_oracle_points` covers ordinary geometry. |
| D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D2.17, D2.18 | yes | Fresh hourly event roots use gen_fixtures.event_rows bounds; quarter/season roots 1e-8 day, apsis/node residual-dependent bounds, eclipse field-specific bounds. Existing calendar, inverse/precession, local, season, apsis and eclipse tests provide additional O/X/P coverage. |
| D3.1, D3.9 | SKIPPED | F1 CLOSED: phase_angle_extreme_distance, phase_angle_near_equal_distances and conjunction_oracle_points pass at unchanged bounds. F2: finite_boundary_matrix is not a complete per-argument oracle matrix; the combined signed-extreme/distance-ratio coverage remains incomplete. |
| D3.2, D3.4, D3.5, D3.7, D3.8, D3.10, D3.12, D3.13, D3.15 | SKIPPED | F2: adjacent_domain_endpoints, adjacent_dates_and_scales, adjacent_parallax_endpoints, search_sample_range_errors, finite_boundary_matrix, search_start_and_failure_matrix and analytic_event_boundaries_and_transit_wrap pass. Complete per-argument adjacent endpoints, combined regimes, integer selectors and exact-root/neighbor searches remain unproved. |
| D3.3, D3.6 | SKIPPED | F2: finite_boundary_matrix and remaining_model_properties pass for sampled calendars, poles and transforms. Independent vector checks of every singularity/field and adjacent input remain incomplete. |
| D3.14 | SKIPPED | F2: invalid_arguments_preserve_precedence and callback_states_and_errors pass, including all three explicit callback error variants. Finite multi-invalid precedence/reasons for every argument remain incomplete; injected NoConvergence does not prove natural-search reachability. |
| D3.16 | yes | The original D1 core signatures are f64. Generated f32 forms now exist; their generator consistency is checked separately. No claim that generated forms are absent remains. |
| D4.3, D4.7, D4.8, D4.13, D4.14, D4.15, D4.16, D4.17 | SKIPPED | F2: remaining_model_properties, independent_geometry_properties, fresh_oracle_points and the module property tests supply sampled evidence. The separate D4.5, D4.6, D4.9 and D4.11 row records their analytic witnesses; these clauses still lack every independent polar, physical-regime, search/composition and classification witness. |
| D5.1, D5.2, D5.3 | SKIPPED | F2: C and wasm recheck programs now check declarations, argument order, shapes, common units and errors; the old missing-inventory claim is superseded. A passing structural inventory does not complete numerical/unit semantics or raw ABI lifetime/error reachability for every declaration. |
| D5.4, D5.5, D5.6, D5.7 | SKIPPED | F2: Go/cgo declared-signature and fresh-oracle tests, and ctypes declaration/order/shape tests pass. The D5.7 crosswalk exists and is checked by wasm/ctypes. Full per-function semantic unit validation and task-ownership/deferred status are not established. |
| D5.8, D5.9, D5.10 | SKIPPED | F2: the C recheck passes null detail/output, unchanged output, callback/context/error, enum and error-kind probes. Complete thread/context/precedence coverage for every declaration remains incomplete. |
| D5.11, D5.12 | SKIPPED | F2: wasm recheck passes declared shapes and synthetic NoConvergence mapping. Full raw ABI output lifetime/error reachability remains incomplete; synthetic mapping is not a natural-search witness. |
| D5.13, D5.14, D5.15, D5.16 | SKIPPED | F2: ctypes missing-library and NoConvergence class tests, cgo NoConvergence mapping, and binding fresh replays pass. The old missing-loader/mapping claims are superseded. Complete cross-surface semantics and natural-search reachability remain unproved. |
| D5.17 | SKIPPED | F2 limit: crosswalk inventories the listed present surfaces; missing declarations alone are not defects. No remote ownership/deferred status is inferred, since service/REST access is forbidden. Additional present language surfaces lack a complete independent audit. |
| D6.1, D6.3, D6.4, D6.6 | SKIPPED | F2: complete_documentation_audit passes its structural checks; the itemized unresolved lists below remain. Word matches do not prove units/ranges/examples are correct. Generated number forms make the historical f32-absence claim obsolete. |
| D6.2 | yes | F3 CLOSED (recheck 3): every public item of `src/` has a `Citation:` line (source or explicit no-source statement); `public_documentation_inventory` passes without ignore. Sources were not read, so no locator is claimed. |
| D6.5 | yes | PLAN explicitly says physical accuracy was not measured; src/lib.rs states short/truncated series; riseset module documents hourly-sampling/grazing limitation. |
| D6.7 | yes | F3 CLOSED (recheck 3): PLAN release scope was reconciled; `release_inventory_matches_documentation` passes without ignore. |
| D7.1 | yes | Oracle imports/math inspected; no crate/binding calls in fresh generation. `python3 -I tools/check_fixtures.py`: 5 files match MANIFEST in this recheck. Fixtures and generators are unchanged by this task. |
| D7.2 | SKIPPED | F2: reference_provenance_inventory verifies recorded generator hashes and manifest resolution; conjunction_oracle_points verifies its source SHA256 and 80-digit metadata. Independent regeneration is checked in memory. Per-extension metadata/route-independence audit remains incomplete. |
| D7.3 | SKIPPED | F2: pre-existing assertion-count/bound inventory passes, unchanged fresh bounds and C9 conjunction bound pass. A count/loosest-exponent audit does not semantically compare every assertion with its field-specific spec. |
| D7.4 | SKIPPED | F2: route_assertion_audit rejects wrong O/X fixture fields and selected P fields/error kinds; conjunction_oracle_points rejects displaced phase outputs. Other inline P predicates lack complete mutation coverage. |
| D7.5 | yes | All 26 existing verification tests run without ignores in the fresh focused run (3.33 seconds total). F3 citation/release witnesses now pass. Recheck-specific regression results and final timings are recorded below. |
| D7.6 | yes | fresh_inputs_are_disjoint and conjunction_oracle_points verify disjointness and unchanged independent bounds; generator regeneration is compared in memory. Original core reference rows are f64, and do not certify all generated numeric forms. |
| D7.7 | SKIPPED | Full gate pending factory: the session explicitly forbids a whole-gate run. Historical GATE GREEN belongs to an earlier base and is not evidence for this head. Focused checks are recorded below; no current full-gate pass is claimed. |
| D3.11 | yes | F2: `callback_states_and_errors` independently supplies nonfinite values in each body field, out-of-range declinations and all three explicit error variants; verifies one callback call, supplied TT, exact propagated errors and zero calls for invalid search inputs. `analytic_event_boundaries_and_transit_wrap` rejects a negative-to-positive longitude wrap as transit. |
| D4.1, D4.2 | yes | Reuse `tests/time.rs::{consecutive_days_round_trip,leap_years,scales_are_inverse}` and `tests/calendar.rs::calendar_properties`: fractional round trips, negative years, year zero, leap centuries, TT/UT1 inversion, weekday advances, ordinals and Easter bounds. |
| D4.4 | yes | Reuse `tests/frames.rs::separation_properties` for symmetry, meridian latitude difference and opposite directions. Fresh Cartesian pole/rotation sweeps were removed as overlapping coverage; D3.6 and D4.3 remain SKIPPED. |
| D4.10 | yes | Reuse `tests/refraction.rs`: zero pressure/zenith, doubled-pressure scaling, decreasing altitude dependence and composition within 0.1 arcminute at 1010 hPa/10 C. |
| D4.12 | yes | F2: `fixed_object_visibility_and_day_spacing` checks equatorial half-sidereal-day visibility and consecutive-day spacing against 360/360.98564736629 with a 1e-7-day bound, plus circumpolar above/below-horizon missing crossings. |
| D4.5, D4.6, D4.9, D4.11 | yes | independent_geometry_properties checks meridian altitude, sidereal rate, obliquity trend, meridian parallactic angle, galactic pole, ellipsoid residual, far-body limit, horizon depression, distant-Sun phase, quadrature and limb symmetry. remaining_model_properties and illumination module tests cover fraction bounds, monotonicity and endpoints. Bounds and analytic reasons are beside the assertions. |

## Current findings (recheck 5)

| Finding | State | Grade | Evidence / remaining limit |
|---|---|---|---|
| F1 | CLOSED | A | phase_angle_extreme_distance, phase_angle_near_equal_distances and conjunction_oracle_points pass without ignores at the unchanged bounds; independent 80-digit triangle references cover 77 cases. |
| F2 | OPEN | B | Every remaining SKIPPED cell has a disposition in followups.md. Partial matrices and structural audits do not prove their exhaustive or semantic clauses. D1.27 and D5.17 include explicit source/access limits; D7.7 awaits the factory. |
| F3 | CLOSED | A | public_documentation_inventory and release_inventory_matches_documentation pass without ignores. Explicit no-source statements are honest citation status, not external source validation. |

B is the lowest grade of the open findings (F2 alone). No unavailable source is
invented and no source/access limit is treated as a successful comparison.

## Historical evidence (superseded by recheck 5 where inconsistent)

F1 — CLOSED (previously C) — D2.8/D3.1/D3.9: `phase_angle_extreme_distance` is already enabled after the illumination fix. `nice -n 10 cargo test --offline --locked -j 2 --test sverif` exits 0: 14 passed, 0 failed, 0 ignored, 1.06 s. The maximum-equal-distance case now agrees with generated `phase_angle_extreme` (oracle 0.47079632679489652 rad) at the existing bound. Closure applies to this defect, not the entire F2 extreme-input matrix.

F2 — OPEN — B — every SKIPPED verification cell above. The verification fix added adjacent-domain/date/parallax probes, sampled-date errors, synthetic hourly-boundary/grazing/wrap tests, callback errors and fresh C/wasm replay. All original 14 Rust tests passed before strengthening the two F3 assertions. Remaining finite-extreme/output matrices, search semantics/reachability, property clauses, binding inventories, documentation and reference/assertion audits remain unresolved; no passing subset closes those entire statements. No ignored failing test belongs to F2: this is incomplete proof, not a reproduced wrong result. Recheck 2: still OPEN, grade B. The R2 rows added passing boundary, property, binding and audit tests, but each SKIPPED statement keeps a named gap (see the table); no statement was promoted to yes.

F3 — OPEN — B — D6.2/D6.7: the original partial documentation tests passed but did not prove the missing source statements or reconciled PLAN scope. This recheck strengthens `public_documentation_inventory` to check J2000 source/locator/read status and `release_inventory_matches_documentation` to reject stale later-work exclusions for implemented categories. `nice -n 10 cargo test --offline --locked -j 2 --test sverif documentation` exits 101: both fail in 0.00 s, with `F3: J2000 lacks explicit source/locator/read status` and `F3: PLAN excludes implemented eclipses`. Both tests remain ignored with explicit F3 reasons until a documentation fix. No implementation or protected documentation was changed. Recheck 2: still OPEN, grade B. SKY-SVERIF-FIX-R2-4-DOCUMENTATION is not merged at the base; `cargo test --offline --test sverif -- --ignored` still fails both tests in 0.00 s (`F3: J2000 lacks explicit source/locator/read status`, `F3: PLAN excludes implemented eclipses`), so both stay ignored.

Release inventory (declared; retained in the F3 regression, whose stale-PLAN assertion currently fails):
- Implemented spec categories: batch, calendar, constellations, frame_inverses, frames, illumination, local_solar_eclipse, lunar_eclipse, moon, moon_apsides, moon_events, moon_local, parallax, phases, precession, refraction, riseset, seasons, solar_eclipse, sun, sun_events, sun_local, time, whole_task.
- Binding directories present: capi, wasm, go, perl, matlab, excel, excel-xll, python.
- Stale text: PLAN's later-work paragraph contradicts this inventory; present surfaces remain in scope for verification. No remote task status is inferred from directories or code.
- Citation status: spec citations use `read: none` and missing/not-read locators. No external source text or new locator was read or invented.

Recheck commands and evidence:
- Initial focused Rust command above: all 14 original tests pass, including the previously ignored F1 witness. The two F3 tests then fail after strengthening, as recorded above; final active-suite results follow below. No implementation repair was made here.
- `python3 -I -c 'import mpmath'` fails with ModuleNotFoundError. The prescribed isolated interpreter imports mpmath 1.4.1 and numpy 2.5.5. Its importlib probes find none of astronomy, astronomy_engine, astropy, skyfield or ephem. No external source was downloaded or read; D1.27 stays SKIPPED.
- `python3 -I tools/check_fixtures.py`: 3 files match MANIFEST. `python3 -I tools/check_specs.py`: 20 specs, 50 functions, 50 implemented, all consistent. `python3 -I tools/lint/check_fn_docs.py`: 15 Rust files, required sections present. These structural checks do not close F3's literal public-item citation requirement.
- Initial recursive skip-marker scan over tests and all eight binding directories found no Rust ignore, Python skip-decorator, Go t.Skip or Node test/describe/it.skip matches. The only subsequent ignores are the two confirmed F3 witnesses above. Original focused runtime: 1.06 s total; strengthened F3 tests: 0.00 s together, below five seconds each.
- Fresh C gate probe: 50 operations, 369 fields plus per-input sentinel/error checks, 4053.4 ms. Fresh wasm gate probe: 50 operations, 594 field comparisons, 389.3 ms. Both pass. Existing wasm fixture replay: 3530 rows with equal bits and 9 wrapper checks; wrapper contract probe: 49 declarations, 27 legacy members, error/polar checks pass.
- All statement ids from dod.md are retained. Four R2 follow-up blocks have the required keys, 2-6 Given/When/Then criteria and the prescribed final TEXT pass condition. Diff against the base changes only this report, follow-ups, the two F3 regression assertions/ignores in tests/sverif.rs and the required worker note; all protected paths remain unchanged.
- Final focused std suite: 12 passed, 0 failed, 2 explicitly ignored F3 witnesses (5.79 s total during concurrent gate/oracle work). The no_std suite has the same outcome in 4.17 s. The newly strengthened documentation witnesses take 0.00 s together when run explicitly; no new numerical test is added.
- Isolated-interpreter regeneration intercepted `Path.write_text` and compared in memory: all 370 reference fields, decimal digits and tolerances are identical. The recorded header says mpmath 1.3.0; the recomputation header says 1.4.1 (both dated 2026-12-07 UTC). This version metadata difference explains the initial whole-file mismatch. No generated file was written. Recorded reference SHA256: `cc5fba14e2a5f3872cfcc8f12aa03fbb97e5e612014c16ba36a4dffc632339b4`.
- `cargo fmt --all -- --check` and focused `cargo clippy --offline --locked -j 2 --test sverif -- -D warnings` pass after the F3 test changes.
- Prescribed local-TMPDIR/cache full gate exits 1 after passing Rust std/no_std/doctests, C, wasm, Go/cgo race/cross-builds, Python (77 tests), Perl, Excel and XLL cross-build/lint. The final Wine harness fails: `wineserver: mkdir ...: Read-only file system`. No runtime check was disabled and no GATE GREEN was emitted. This is an execution-environment limitation, not a newly demonstrated model defect.
- MATLAB execution remains unverified: the gate emits `have: command not found` for its optional MATLAB checks. Header generation is checked, but no MATLAB runtime agreement is claimed.
- Final gate repeat after the F3 assertion/ignore changes also exits 1 at the same read-only Wine runtime directory; no GATE GREEN. All preceding executable checks pass. SVERIF std/no_std: 12 passed, 2 F3 ignores in 0.99/1.15 s. Fresh C: 3347.2 ms; fresh wasm: 314.7 ms. Python: 77 passed. The same MATLAB helper diagnostics recur.
- `cargo test --offline --locked -j 2 --test sverif -- --ignored` exits 101 as expected: exactly the two F3 documentation witnesses fail in 0.00 s, with the same missing-citation/stale-exclusion messages. These are the only verification ignores.

Grade B is the lowest open-finding grade. Follow-ups group F2 into boundary/property, binding and audit work, and retain F3 documentation work. The sole closed finding is F1; no source/tool limitation is promoted to agreement.

Recheck 1 result: B 2026-12-06 c196bd799d136695217ce9623664d74c07cfa6a8.

F2 progress (boundary/property row): three tests were added to `tests/sverif.rs`: `finite_boundary_matrix`, `search_start_and_failure_matrix` and `remaining_model_properties`. They pass in about 1 s together with the other sverif tests, with no ignore. Outputs at the extremes come from closed forms (Unix epoch, J2000 weekday step, pole altitude, antipodal separation), not from a new 40-digit oracle run; the generated fresh points are unchanged. Unresolved and recorded: `NoConvergence` from the natural searches has no reachable witness from public inputs, so no failing witness was made. D4.5 to D4.9, D4.11 and D4.13 to D4.17 clauses without an independent generator stay SKIPPED. The signed-extreme output matrix for every argument is not complete, so the D3 cells above stay SKIPPED.

F2 audit row: `complete_documentation_audit`, `reference_provenance_inventory` and `route_assertion_audit` were added to `tests/sverif.rs`. They check the Usage/Examples sections of every public function in `src/`, the fixture MANIFEST hashes and header metadata, and that deliberately wrong values fail the existing tolerances (none changed). D1.27 stays SKIPPED: no authorized local upstream source and no pinned inventory are available. Model agreement is not physical accuracy.

Recheck 2 (2026-12-07, base efe41ec0235983743ccc0cd4534c7050c7941111, after SKY-SVERIF-FIX-R2-1-BOUNDARIES, -R2-2-BINDINGS and -R2-3-AUDIT; SKY-SVERIF-FIX-R2-4-DOCUMENTATION is not merged at the base):
- `cargo test --offline --test sverif` exits 0: 18 passed, 0 failed, 2 ignored, 1.35 s. The two ignored tests are the F3 witnesses `public_documentation_inventory` and `release_inventory_matches_documentation`; every other test runs.
- `cargo test --offline --test sverif -- --ignored` exits 101: both F3 tests fail in 0.00 s with `F3: J2000 lacks explicit source/locator/read status` (tests/sverif.rs:141) and `F3: PLAN excludes implemented eclipses` (tests/sverif.rs:206). F3 stays open; the ignores stay.
- `python3 -I -c 'import mpmath'` now succeeds (mpmath 1.3.0; numpy and scipy present). No upstream module (astronomy, astronomy_engine, astropy, skyfield, ephem) is importable, so D1.27 stays SKIPPED.
- `tools/sverif/fresh_points.py` was run with `Path.write_text` intercepted: the regenerated text equals tests/sverif/generated/fresh_points.tsv byte for byte (371 data lines, header mpmath 1.3.0). SHA256 is unchanged: `cc5fba14e2a5f3872cfcc8f12aa03fbb97e5e612014c16ba36a4dffc632339b4`. No generated file was written.
- Prescribed gate exits 0 with last line `GATE GREEN`. Fresh C probe: 50 operations, 369 fields, 2444.8 ms. Fresh wasm probe: 50 operations, 594 comparisons, 323.6 ms. Python: 80 passed in 3.10 s, including the three ctypes recheck tests. Pure Go and cgo recheck tests run in the Go race steps and pass.
- Findings: F1 stays CLOSED. F2 OPEN, B (incomplete proof; no reproduced wrong result). F3 OPEN, B (two ignored failing tests). No code defect was found or repaired in this row.
- Follow-ups: docs/sverif/followups.md lists four R3 rows (documentation, boundaries, bindings, audit).

## D5.7 crosswalk

Status of each D1 function per present binding, read from that binding's declarations. No function is marked deferred: open-row ownership is unverified (no task-id access), and `missing` is not by itself a finding (D5.7, D5.17).

| function | C | wasm F64 | wasm Sky | Go | cgo | ctypes | pyo3 | Perl | MATLAB | Excel | Excel XLL |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `angular_separation` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `bright_limb_angle` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `calendar_date` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `day_of_week` | exposed | exposed | missing | exposed | missing | exposed | missing | exposed | exposed | exposed | missing |
| `day_of_year` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `delta_t` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `ecliptic_to_equatorial` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `equation_of_time` | exposed | exposed | missing | exposed | missing | exposed | missing | exposed | exposed | exposed | missing |
| `equatorial_to_ecliptic` | exposed | exposed | missing | exposed | missing | exposed | missing | missing | exposed | exposed | exposed |
| `equatorial_to_galactic` | exposed | exposed | missing | exposed | missing | exposed | missing | missing | exposed | exposed | exposed |
| `equatorial_to_horizontal` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `equinox_solstice` | exposed | exposed | missing | exposed | missing | exposed | missing | exposed | exposed | exposed | missing |
| `galactic_to_equatorial` | exposed | exposed | missing | exposed | missing | exposed | missing | missing | exposed | exposed | exposed |
| `geocentric_observer` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `greenwich_apparent_sidereal_time` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `greenwich_mean_sidereal_time` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `gregorian_easter` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `horizontal_to_equatorial` | exposed | exposed | missing | exposed | missing | exposed | missing | missing | exposed | exposed | exposed |
| `illuminated_fraction` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `jd_from_unix` | exposed | exposed | missing | exposed | missing | exposed | missing | exposed | exposed | exposed | missing |
| `julian_day` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `local_solar_eclipse` | exposed | missing | exposed | exposed | missing | exposed | exposed | missing | missing | missing | missing |
| `lunar_shadow_radii` | exposed | exposed | missing | exposed | missing | exposed | missing | exposed | exposed | exposed | missing |
| `mean_obliquity` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `moon_horizontal` | exposed | exposed | missing | exposed | missing | exposed | missing | exposed | exposed | exposed | missing |
| `moon_illumination` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `moon_position` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `moon_rise_set` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `moon_topocentric` | exposed | exposed | missing | exposed | missing | exposed | missing | exposed | exposed | exposed | missing |
| `next_apsis_kepler` | exposed | missing | exposed | exposed | missing | exposed | exposed | missing | missing | missing | missing |
| `next_apsis_search` | exposed | missing | exposed | exposed | missing | exposed | exposed | missing | missing | missing | missing |
| `next_lunar_eclipse` | exposed | exposed | missing | exposed | missing | exposed | missing | exposed | exposed | exposed | missing |
| `next_moon_apsis` | exposed | exposed | missing | exposed | missing | exposed | missing | exposed | exposed | exposed | missing |
| `next_moon_node` | exposed | exposed | missing | exposed | missing | exposed | missing | exposed | exposed | exposed | missing |
| `next_moon_quarter` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `next_solar_eclipse` | exposed | exposed | missing | exposed | missing | exposed | missing | exposed | exposed | exposed | missing |
| `next_solar_longitude` | exposed | exposed | missing | exposed | missing | exposed | missing | exposed | exposed | exposed | missing |
| `nutation` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `parallactic_angle` | exposed | exposed | missing | exposed | missing | exposed | missing | missing | exposed | exposed | exposed |
| `phase_angle` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `planet_transit_search` | exposed | missing | exposed | exposed | missing | exposed | exposed | missing | missing | missing | missing |
| `precess_equatorial` | exposed | exposed | missing | exposed | missing | exposed | missing | missing | exposed | exposed | exposed |
| `refraction_from_apparent` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `refraction_from_true` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `rise_transit_set` | exposed | missing | exposed | exposed | exposed | exposed | exposed | missing | exposed | missing | missing |
| `sun_horizontal` | exposed | exposed | missing | exposed | missing | exposed | missing | exposed | exposed | exposed | missing |
| `sun_hour_angle` | exposed | exposed | missing | exposed | missing | exposed | missing | exposed | exposed | exposed | missing |
| `sun_position` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `sun_rise_set` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `sun_times` | exposed | missing | exposed | missing | missing | exposed | exposed | missing | missing | missing | missing |
| `topocentric_equatorial` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `tt_from_ut1` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `twilight` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `unix_from_jd` | exposed | exposed | missing | exposed | missing | exposed | missing | exposed | exposed | exposed | missing |
| `ut1_from_tt` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |

F3 documentation row (2026-12-15, SKY-SVERIF-FIX-R3-1-DOCUMENTATION; supersedes the F3 text above, pending the next recheck): every public item, field, variant and module of `src/` now has a `Citation:` line (source or explicit no-source statement, `locator: missing; read: none.`). PLAN.md release scope lists the added categories and bindings, and its later-work paragraph no longer excludes them. Both F3 tests run without ignore; `public_documentation_inventory` now checks every public item of `src/`. No executable line of `src/` and no tolerance changed. No external source was read and no locator was added.

SVERIF: B 2026-12-07 efe41ec0235983743ccc0cd4534c7050c7941111

F2 extremes row: `tools/sverif/fresh_points.py` now writes 40-digit oracle rows (`extreme_points`) at the signed span edges J2000 ± 365250 days and their adjacent representable neighbors for mean_obliquity, nutation, both sidereal times, sun_position, moon_position, moon_illumination, tt_from_ut1, ut1_from_tt, and at latitude ±pi/2 and neighbors for geocentric_observer, the galactic conversions and angular_separation. `fresh_oracle_points` checks them (moon fields at 100 times the base bound: the parallax differs about 1e-14 at the span edge). `fresh_inputs_are_disjoint` still passes. D3 and D4 rows stay SKIPPED: the open D4.5-D4.9, D4.11 and D4.13-D4.17 clauses have no independent generator yet and are unresolved. NoConvergence from natural searches stays unreachable from public inputs; no witness was found and core code is not changed.

## Binding and audit extension (R3)

### Fresh-reference generator provenance

| kind | version | date | precision |
|---|---|---|---|
| reference | mpmath 1.3.0 | 2026-12-15 | 40 digits |
| generator | tools/oracle/formulas.py 17810c9b4c49915618893b2169d23a84d4086a4d1a96367f7a0bd8c466ba2b99 | tools/oracle/gen_calendar.py ed61907231604f2bb39bdc807357a167e99f2103b9abe6ab2e56e0c595b6eca7 | tools/oracle/gen_fixtures.py b9b38dbfdfcc09599418e50eef4c3de3dd592451c63598d1971920befbb19d73 |
| generator | tools/oracle/gen_frame_inverses.py aab06d1a8fe0865013c27721a9d84118d3db3e43cb7d0a2946aca60310ab7999 | tools/oracle/gen_lunar_eclipse.py 45486f1f64a90c533c47dbd3f6f93a9898ebdb7e6139c219e0d625bc35af31d7 | tools/oracle/gen_moon_apsides.py 3aef93653b7cf61f01c42b782b2507f70d187f2267fe1ba5227563b28e7f1c28 |
| generator | tools/oracle/gen_moon_local.py 012707f7fb1188dfbc7fbdd13d9bd65d23b870fd63cfd8c4b5a256f20860c36f | tools/oracle/gen_precession.py a27955b8982b3cf17bc1a9ccb1f8c5ff0f85426eba8fa33a44ec7bddeb7857af | tools/oracle/gen_seasons.py bce9bcfa20b31bffdf19993a921a895f11de01eb21e21a864143a0f8178b694e |
| generator | tools/oracle/gen_solar_eclipse.py 5c8be329f61afd83f371472e23b7df0123fd060aac213148cac805ecbefdcdb8 | tools/oracle/gen_sun_local.py 0056c595756a09c9e7bd646ec2c2844b642e6e50afa25ff7ac4b1b76893d5930 | tools/oracle/gen_whole_task.py 921b6a08be1ec71665bda1c563d74164c9eab00fd00f6c61b9dd181ef12f112b | tools/sverif/fresh_points.py 37066e544e76f860fcde787b5871e633dd9c3d74ea25c2f8c92f754f6fe92b5a |
| generator | tools/oracle/gen_local_solar_eclipse.py 845b1d747bc89b63a956a484c45d6b2057b2aa8ca7ca40d95dbf006518701e1d |
| generator | tools/oracle/gen_constellations.py 839bd40a63af8471d8c915eedcc86c5b86f116043bbdd4c98d640a6527e16e89 |

### Pre-existing assertion inventory

Each cell is: file, assertion count, loosest 1e-N.

| kind | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| assertions | tests/calendar.rs 9 0 | tests/check_fn_docs.rs 13 0 | tests/common/mod.rs 11 300 | tests/doc_examples.rs 36 0 | tests/fixtures.rs 17 5 | tests/frame_inverses.rs 11 12 | tests/frames.rs 16 9 | tests/illumination.rs 9 3 |
| assertions | tests/lint_standard.rs 1 0 | tests/lunar_eclipse.rs 13 0 | tests/moon.rs 6 15 | tests/moon_apsides.rs 11 0 | tests/moon_events.rs 5 0 | tests/moon_local.rs 11 11 | tests/mutants_1_phases.rs 30 6 | tests/mutants_2_riseset_sun_events.rs 6 0 |
| assertions | tests/mutants_3_phases.rs 16 7 | tests/mutants_4_sun_events_sun.rs 5 9 | tests/mutants_5_phases_illumination.rs 5 3 | tests/mutants_7_phases_sun_events.rs 7 3 | tests/mutants_8_phases_sun_events.rs 10 12 | tests/oracle_density.rs 1 0 | tests/parallax.rs 9 12 | tests/phases.rs 11 3 |
| assertions | tests/precession.rs 9 6 | tests/readme_for_users.rs 22 0 | tests/refactory_formulas_check_specs.rs 12 0 | tests/refactory_lints_fixtures.rs 3 0 | tests/refactory_validation_report.rs 2 0 | tests/refraction.rs 13 17 | tests/replay_guard.rs 3 11 | tests/riseset.rs 8 6 |
| assertions | tests/seasons.rs 14 9 | tests/solar_eclipse.rs 10 7 | tests/sun.rs 6 4 | tests/sun_events.rs 12 0 | tests/sun_local.rs 13 12 | tests/time.rs 17 6 | tests/version_gate.rs 3 0 |

The inventory covers the test files that existed before this audit (tests/sverif.rs excluded). The audit fails if a listed file loses assertions or gets a looser 1e-N bound; 0 means the file writes no 1e-N bound. No tolerance was changed.

### Binding documentation audit: unresolved items

The C inventory includes the generated `_f32`, `_ratio` and `_i64` declarations and the current plain declarations. These remain documentation gaps; the number-form overview and example tests do not supply declaration-local comments.

tests/sverif.rs::complete_documentation_audit looks for unit words, range or error words and an example in the doc text attached to each declaration. This is a word match: a hit shows presence, not correctness. Every declaration without a hit is listed below. D6.1, D6.3, D6.4 and D6.6 stay SKIPPED.

- unresolved capi examples: rm_sky_angular_separation, rm_sky_angular_separation_f32, rm_sky_angular_separation_i64, rm_sky_angular_separation_ratio, rm_sky_bright_limb_angle, rm_sky_bright_limb_angle_f32, rm_sky_bright_limb_angle_i64, rm_sky_bright_limb_angle_ratio, rm_sky_calendar_date, rm_sky_calendar_date_f32, rm_sky_calendar_date_i64, rm_sky_calendar_date_ratio, rm_sky_constellation_at, rm_sky_constellation_at_b1875, rm_sky_day_of_week, rm_sky_day_of_week_f32, rm_sky_day_of_week_i64, rm_sky_day_of_week_ratio, rm_sky_day_of_year, rm_sky_delta_t, rm_sky_delta_t_f32, rm_sky_delta_t_i64, rm_sky_delta_t_ratio, rm_sky_ecliptic_to_equatorial, rm_sky_ecliptic_to_equatorial_f32, rm_sky_ecliptic_to_equatorial_i64, rm_sky_ecliptic_to_equatorial_ratio, rm_sky_equation_of_time, rm_sky_equation_of_time_f32, rm_sky_equation_of_time_i64, rm_sky_equation_of_time_ratio, rm_sky_equatorial_to_ecliptic, rm_sky_equatorial_to_ecliptic_f32, rm_sky_equatorial_to_ecliptic_i64, rm_sky_equatorial_to_ecliptic_ratio, rm_sky_equatorial_to_galactic, rm_sky_equatorial_to_galactic_f32, rm_sky_equatorial_to_galactic_i64, rm_sky_equatorial_to_galactic_ratio, rm_sky_equatorial_to_horizontal, rm_sky_equatorial_to_horizontal_f32, rm_sky_equatorial_to_horizontal_i64, rm_sky_equatorial_to_horizontal_ratio, rm_sky_equinox_solstice, rm_sky_equinox_solstice_f32, rm_sky_error_kind, rm_sky_error_kind_name, rm_sky_galactic_to_equatorial, rm_sky_galactic_to_equatorial_f32, rm_sky_galactic_to_equatorial_i64, rm_sky_galactic_to_equatorial_ratio, rm_sky_geocentric_observer, rm_sky_geocentric_observer_f32, rm_sky_geocentric_observer_i64, rm_sky_geocentric_observer_ratio, rm_sky_greenwich_apparent_sidereal_time, rm_sky_greenwich_apparent_sidereal_time_f32, rm_sky_greenwich_apparent_sidereal_time_i64, rm_sky_greenwich_apparent_sidereal_time_ratio, rm_sky_greenwich_mean_sidereal_time, rm_sky_greenwich_mean_sidereal_time_f32, rm_sky_greenwich_mean_sidereal_time_i64, rm_sky_greenwich_mean_sidereal_time_ratio, rm_sky_gregorian_easter, rm_sky_horizontal_to_equatorial, rm_sky_horizontal_to_equatorial_f32, rm_sky_horizontal_to_equatorial_i64, rm_sky_horizontal_to_equatorial_ratio, rm_sky_illuminated_fraction, rm_sky_illuminated_fraction_f32, rm_sky_illuminated_fraction_i64, rm_sky_illuminated_fraction_ratio, rm_sky_jd_from_unix, rm_sky_jd_from_unix_f32, rm_sky_jd_from_unix_i64, rm_sky_jd_from_unix_ratio, rm_sky_julian_day, rm_sky_julian_day_f32, rm_sky_julian_day_i64, rm_sky_julian_day_ratio, rm_sky_local_solar_eclipse, rm_sky_local_solar_eclipse_f32, rm_sky_local_solar_eclipse_i64, rm_sky_local_solar_eclipse_ratio, rm_sky_lunar_shadow_radii, rm_sky_lunar_shadow_radii_f32, rm_sky_lunar_shadow_radii_i64, rm_sky_lunar_shadow_radii_ratio, rm_sky_mean_obliquity, rm_sky_mean_obliquity_f32, rm_sky_mean_obliquity_i64, rm_sky_mean_obliquity_ratio, rm_sky_moon_horizontal, rm_sky_moon_horizontal_f32, rm_sky_moon_horizontal_i64, rm_sky_moon_horizontal_ratio, rm_sky_moon_illumination, rm_sky_moon_illumination_f32, rm_sky_moon_illumination_i64, rm_sky_moon_illumination_ratio, rm_sky_moon_position, rm_sky_moon_position_f32, rm_sky_moon_position_i64, rm_sky_moon_position_ratio, rm_sky_moon_rise_set, rm_sky_moon_rise_set_f32, rm_sky_moon_rise_set_i64, rm_sky_moon_rise_set_ratio, rm_sky_moon_topocentric, rm_sky_moon_topocentric_f32, rm_sky_moon_topocentric_i64, rm_sky_moon_topocentric_ratio, rm_sky_next_apsis_kepler, rm_sky_next_apsis_kepler_f32, rm_sky_next_apsis_kepler_i64, rm_sky_next_apsis_kepler_ratio, rm_sky_next_apsis_search, rm_sky_next_lunar_eclipse, rm_sky_next_lunar_eclipse_f32, rm_sky_next_lunar_eclipse_i64, rm_sky_next_lunar_eclipse_ratio, rm_sky_next_moon_apsis, rm_sky_next_moon_apsis_f32, rm_sky_next_moon_apsis_i64, rm_sky_next_moon_apsis_ratio, rm_sky_next_moon_node, rm_sky_next_moon_node_f32, rm_sky_next_moon_node_i64, rm_sky_next_moon_node_ratio, rm_sky_next_moon_quarter, rm_sky_next_moon_quarter_f32, rm_sky_next_moon_quarter_i64, rm_sky_next_moon_quarter_ratio, rm_sky_next_solar_eclipse, rm_sky_next_solar_eclipse_f32, rm_sky_next_solar_eclipse_i64, rm_sky_next_solar_eclipse_ratio, rm_sky_next_solar_longitude, rm_sky_next_solar_longitude_f32, rm_sky_next_solar_longitude_i64, rm_sky_next_solar_longitude_ratio, rm_sky_nutation, rm_sky_nutation_f32, rm_sky_nutation_i64, rm_sky_nutation_ratio, rm_sky_parallactic_angle, rm_sky_parallactic_angle_f32, rm_sky_parallactic_angle_i64, rm_sky_parallactic_angle_ratio, rm_sky_phase_angle, rm_sky_phase_angle_f32, rm_sky_phase_angle_i64, rm_sky_phase_angle_ratio, rm_sky_planet_transit_search, rm_sky_precess_equatorial, rm_sky_precess_equatorial_f32, rm_sky_precess_equatorial_i64, rm_sky_precess_equatorial_ratio, rm_sky_refraction_from_apparent, rm_sky_refraction_from_apparent_f32, rm_sky_refraction_from_apparent_i64, rm_sky_refraction_from_apparent_ratio, rm_sky_refraction_from_true, rm_sky_refraction_from_true_f32, rm_sky_refraction_from_true_i64, rm_sky_refraction_from_true_ratio, rm_sky_rise_transit_set, rm_sky_sun_horizontal, rm_sky_sun_horizontal_f32, rm_sky_sun_horizontal_i64, rm_sky_sun_horizontal_ratio, rm_sky_sun_hour_angle, rm_sky_sun_hour_angle_f32, rm_sky_sun_hour_angle_i64, rm_sky_sun_hour_angle_ratio, rm_sky_sun_position, rm_sky_sun_position_f32, rm_sky_sun_position_i64, rm_sky_sun_position_ratio, rm_sky_sun_rise_set, rm_sky_sun_rise_set_f32, rm_sky_sun_rise_set_i64, rm_sky_sun_rise_set_ratio, rm_sky_sun_times, rm_sky_sun_times_f32, rm_sky_sun_times_i64, rm_sky_sun_times_ratio, rm_sky_topocentric_equatorial, rm_sky_topocentric_equatorial_f32, rm_sky_topocentric_equatorial_i64, rm_sky_topocentric_equatorial_ratio, rm_sky_tt_from_ut1, rm_sky_tt_from_ut1_f32, rm_sky_tt_from_ut1_i64, rm_sky_tt_from_ut1_ratio, rm_sky_twilight, rm_sky_twilight_f32, rm_sky_twilight_i64, rm_sky_twilight_ratio, rm_sky_unix_from_jd, rm_sky_unix_from_jd_f32, rm_sky_unix_from_jd_i64, rm_sky_unix_from_jd_ratio, rm_sky_ut1_from_tt, rm_sky_ut1_from_tt_f32, rm_sky_ut1_from_tt_i64, rm_sky_ut1_from_tt_ratio, rm_sky_version
- unresolved capi ranges: rm_sky_angular_separation, rm_sky_angular_separation_f32, rm_sky_angular_separation_i64, rm_sky_angular_separation_ratio, rm_sky_bright_limb_angle, rm_sky_bright_limb_angle_f32, rm_sky_bright_limb_angle_i64, rm_sky_bright_limb_angle_ratio, rm_sky_calendar_date, rm_sky_calendar_date_f32, rm_sky_calendar_date_i64, rm_sky_calendar_date_ratio, rm_sky_constellation_at, rm_sky_constellation_at_b1875, rm_sky_day_of_week, rm_sky_day_of_week_f32, rm_sky_day_of_week_i64, rm_sky_day_of_week_ratio, rm_sky_day_of_year, rm_sky_delta_t, rm_sky_delta_t_f32, rm_sky_delta_t_i64, rm_sky_delta_t_ratio, rm_sky_ecliptic_to_equatorial, rm_sky_ecliptic_to_equatorial_f32, rm_sky_ecliptic_to_equatorial_i64, rm_sky_ecliptic_to_equatorial_ratio, rm_sky_equation_of_time, rm_sky_equation_of_time_f32, rm_sky_equation_of_time_i64, rm_sky_equation_of_time_ratio, rm_sky_equatorial_to_ecliptic, rm_sky_equatorial_to_ecliptic_f32, rm_sky_equatorial_to_ecliptic_i64, rm_sky_equatorial_to_ecliptic_ratio, rm_sky_equatorial_to_galactic, rm_sky_equatorial_to_galactic_f32, rm_sky_equatorial_to_galactic_i64, rm_sky_equatorial_to_galactic_ratio, rm_sky_equatorial_to_horizontal, rm_sky_equatorial_to_horizontal_f32, rm_sky_equatorial_to_horizontal_i64, rm_sky_equatorial_to_horizontal_ratio, rm_sky_equinox_solstice, rm_sky_equinox_solstice_f32, rm_sky_error_kind, rm_sky_error_kind_name, rm_sky_galactic_to_equatorial, rm_sky_galactic_to_equatorial_f32, rm_sky_galactic_to_equatorial_i64, rm_sky_galactic_to_equatorial_ratio, rm_sky_geocentric_observer, rm_sky_geocentric_observer_f32, rm_sky_geocentric_observer_i64, rm_sky_geocentric_observer_ratio, rm_sky_greenwich_apparent_sidereal_time, rm_sky_greenwich_apparent_sidereal_time_f32, rm_sky_greenwich_apparent_sidereal_time_i64, rm_sky_greenwich_apparent_sidereal_time_ratio, rm_sky_greenwich_mean_sidereal_time, rm_sky_greenwich_mean_sidereal_time_f32, rm_sky_greenwich_mean_sidereal_time_i64, rm_sky_greenwich_mean_sidereal_time_ratio, rm_sky_gregorian_easter, rm_sky_horizontal_to_equatorial, rm_sky_horizontal_to_equatorial_f32, rm_sky_horizontal_to_equatorial_i64, rm_sky_horizontal_to_equatorial_ratio, rm_sky_illuminated_fraction, rm_sky_illuminated_fraction_f32, rm_sky_illuminated_fraction_i64, rm_sky_illuminated_fraction_ratio, rm_sky_jd_from_unix, rm_sky_jd_from_unix_f32, rm_sky_jd_from_unix_i64, rm_sky_jd_from_unix_ratio, rm_sky_julian_day, rm_sky_julian_day_f32, rm_sky_julian_day_i64, rm_sky_julian_day_ratio, rm_sky_local_solar_eclipse, rm_sky_local_solar_eclipse_f32, rm_sky_local_solar_eclipse_i64, rm_sky_local_solar_eclipse_ratio, rm_sky_lunar_shadow_radii, rm_sky_lunar_shadow_radii_f32, rm_sky_lunar_shadow_radii_i64, rm_sky_lunar_shadow_radii_ratio, rm_sky_mean_obliquity, rm_sky_mean_obliquity_f32, rm_sky_mean_obliquity_i64, rm_sky_mean_obliquity_ratio, rm_sky_moon_horizontal, rm_sky_moon_horizontal_f32, rm_sky_moon_horizontal_i64, rm_sky_moon_horizontal_ratio, rm_sky_moon_illumination, rm_sky_moon_illumination_f32, rm_sky_moon_illumination_i64, rm_sky_moon_illumination_ratio, rm_sky_moon_position, rm_sky_moon_position_f32, rm_sky_moon_position_i64, rm_sky_moon_position_ratio, rm_sky_moon_rise_set, rm_sky_moon_rise_set_f32, rm_sky_moon_rise_set_i64, rm_sky_moon_rise_set_ratio, rm_sky_moon_topocentric, rm_sky_moon_topocentric_f32, rm_sky_moon_topocentric_i64, rm_sky_moon_topocentric_ratio, rm_sky_next_apsis_kepler, rm_sky_next_apsis_kepler_f32, rm_sky_next_apsis_kepler_i64, rm_sky_next_apsis_kepler_ratio, rm_sky_next_apsis_search, rm_sky_next_lunar_eclipse, rm_sky_next_lunar_eclipse_f32, rm_sky_next_lunar_eclipse_i64, rm_sky_next_lunar_eclipse_ratio, rm_sky_next_moon_apsis, rm_sky_next_moon_apsis_f32, rm_sky_next_moon_apsis_i64, rm_sky_next_moon_apsis_ratio, rm_sky_next_moon_node, rm_sky_next_moon_node_f32, rm_sky_next_moon_node_i64, rm_sky_next_moon_node_ratio, rm_sky_next_moon_quarter, rm_sky_next_moon_quarter_f32, rm_sky_next_moon_quarter_i64, rm_sky_next_moon_quarter_ratio, rm_sky_next_solar_eclipse, rm_sky_next_solar_eclipse_f32, rm_sky_next_solar_eclipse_i64, rm_sky_next_solar_eclipse_ratio, rm_sky_next_solar_longitude, rm_sky_next_solar_longitude_f32, rm_sky_next_solar_longitude_i64, rm_sky_next_solar_longitude_ratio, rm_sky_nutation, rm_sky_nutation_f32, rm_sky_nutation_i64, rm_sky_nutation_ratio, rm_sky_parallactic_angle, rm_sky_parallactic_angle_f32, rm_sky_parallactic_angle_i64, rm_sky_parallactic_angle_ratio, rm_sky_phase_angle, rm_sky_phase_angle_f32, rm_sky_phase_angle_i64, rm_sky_phase_angle_ratio, rm_sky_planet_transit_search, rm_sky_precess_equatorial, rm_sky_precess_equatorial_f32, rm_sky_precess_equatorial_i64, rm_sky_precess_equatorial_ratio, rm_sky_refraction_from_apparent, rm_sky_refraction_from_apparent_f32, rm_sky_refraction_from_apparent_i64, rm_sky_refraction_from_apparent_ratio, rm_sky_refraction_from_true, rm_sky_refraction_from_true_f32, rm_sky_refraction_from_true_i64, rm_sky_refraction_from_true_ratio, rm_sky_rise_transit_set, rm_sky_sun_horizontal, rm_sky_sun_horizontal_f32, rm_sky_sun_horizontal_i64, rm_sky_sun_horizontal_ratio, rm_sky_sun_hour_angle, rm_sky_sun_hour_angle_f32, rm_sky_sun_hour_angle_i64, rm_sky_sun_hour_angle_ratio, rm_sky_sun_position, rm_sky_sun_position_f32, rm_sky_sun_position_i64, rm_sky_sun_position_ratio, rm_sky_sun_rise_set, rm_sky_sun_rise_set_f32, rm_sky_sun_rise_set_i64, rm_sky_sun_rise_set_ratio, rm_sky_sun_times, rm_sky_sun_times_f32, rm_sky_sun_times_i64, rm_sky_sun_times_ratio, rm_sky_topocentric_equatorial, rm_sky_topocentric_equatorial_f32, rm_sky_topocentric_equatorial_i64, rm_sky_topocentric_equatorial_ratio, rm_sky_tt_from_ut1, rm_sky_tt_from_ut1_f32, rm_sky_tt_from_ut1_i64, rm_sky_tt_from_ut1_ratio, rm_sky_twilight, rm_sky_twilight_f32, rm_sky_twilight_i64, rm_sky_twilight_ratio, rm_sky_unix_from_jd, rm_sky_unix_from_jd_f32, rm_sky_unix_from_jd_i64, rm_sky_unix_from_jd_ratio, rm_sky_ut1_from_tt, rm_sky_ut1_from_tt_f32, rm_sky_ut1_from_tt_i64, rm_sky_ut1_from_tt_ratio, rm_sky_version
- unresolved capi units: rm_sky_angular_separation, rm_sky_angular_separation_f32, rm_sky_angular_separation_i64, rm_sky_angular_separation_ratio, rm_sky_bright_limb_angle, rm_sky_bright_limb_angle_f32, rm_sky_bright_limb_angle_i64, rm_sky_bright_limb_angle_ratio, rm_sky_calendar_date_f32, rm_sky_calendar_date_i64, rm_sky_calendar_date_ratio, rm_sky_constellation_at_b1875, rm_sky_day_of_week, rm_sky_day_of_week_f32, rm_sky_day_of_week_i64, rm_sky_day_of_week_ratio, rm_sky_day_of_year, rm_sky_delta_t, rm_sky_delta_t_f32, rm_sky_delta_t_i64, rm_sky_delta_t_ratio, rm_sky_ecliptic_to_equatorial, rm_sky_ecliptic_to_equatorial_f32, rm_sky_ecliptic_to_equatorial_i64, rm_sky_ecliptic_to_equatorial_ratio, rm_sky_equation_of_time_f32, rm_sky_equation_of_time_i64, rm_sky_equation_of_time_ratio, rm_sky_equatorial_to_ecliptic_f32, rm_sky_equatorial_to_ecliptic_i64, rm_sky_equatorial_to_ecliptic_ratio, rm_sky_equatorial_to_galactic, rm_sky_equatorial_to_galactic_f32, rm_sky_equatorial_to_galactic_i64, rm_sky_equatorial_to_galactic_ratio, rm_sky_equatorial_to_horizontal, rm_sky_equatorial_to_horizontal_f32, rm_sky_equatorial_to_horizontal_i64, rm_sky_equatorial_to_horizontal_ratio, rm_sky_equinox_solstice_f32, rm_sky_error_kind, rm_sky_error_kind_name, rm_sky_galactic_to_equatorial, rm_sky_galactic_to_equatorial_f32, rm_sky_galactic_to_equatorial_i64, rm_sky_galactic_to_equatorial_ratio, rm_sky_geocentric_observer_f32, rm_sky_geocentric_observer_i64, rm_sky_geocentric_observer_ratio, rm_sky_greenwich_apparent_sidereal_time, rm_sky_greenwich_apparent_sidereal_time_f32, rm_sky_greenwich_apparent_sidereal_time_i64, rm_sky_greenwich_apparent_sidereal_time_ratio, rm_sky_greenwich_mean_sidereal_time, rm_sky_greenwich_mean_sidereal_time_f32, rm_sky_greenwich_mean_sidereal_time_i64, rm_sky_greenwich_mean_sidereal_time_ratio, rm_sky_gregorian_easter, rm_sky_horizontal_to_equatorial, rm_sky_horizontal_to_equatorial_f32, rm_sky_horizontal_to_equatorial_i64, rm_sky_horizontal_to_equatorial_ratio, rm_sky_illuminated_fraction, rm_sky_illuminated_fraction_f32, rm_sky_illuminated_fraction_i64, rm_sky_illuminated_fraction_ratio, rm_sky_jd_from_unix, rm_sky_jd_from_unix_f32, rm_sky_jd_from_unix_i64, rm_sky_jd_from_unix_ratio, rm_sky_julian_day, rm_sky_julian_day_f32, rm_sky_julian_day_i64, rm_sky_julian_day_ratio, rm_sky_local_solar_eclipse_f32, rm_sky_local_solar_eclipse_i64, rm_sky_local_solar_eclipse_ratio, rm_sky_lunar_shadow_radii, rm_sky_lunar_shadow_radii_f32, rm_sky_lunar_shadow_radii_i64, rm_sky_lunar_shadow_radii_ratio, rm_sky_mean_obliquity_f32, rm_sky_mean_obliquity_i64, rm_sky_mean_obliquity_ratio, rm_sky_moon_horizontal_f32, rm_sky_moon_horizontal_i64, rm_sky_moon_horizontal_ratio, rm_sky_moon_illumination_f32, rm_sky_moon_illumination_i64, rm_sky_moon_illumination_ratio, rm_sky_moon_position_f32, rm_sky_moon_position_i64, rm_sky_moon_position_ratio, rm_sky_moon_rise_set, rm_sky_moon_rise_set_f32, rm_sky_moon_rise_set_i64, rm_sky_moon_rise_set_ratio, rm_sky_moon_topocentric_f32, rm_sky_moon_topocentric_i64, rm_sky_moon_topocentric_ratio, rm_sky_next_apsis_kepler_f32, rm_sky_next_apsis_kepler_i64, rm_sky_next_apsis_kepler_ratio, rm_sky_next_apsis_search, rm_sky_next_lunar_eclipse, rm_sky_next_lunar_eclipse_f32, rm_sky_next_lunar_eclipse_i64, rm_sky_next_lunar_eclipse_ratio, rm_sky_next_moon_apsis_f32, rm_sky_next_moon_apsis_i64, rm_sky_next_moon_apsis_ratio, rm_sky_next_moon_node, rm_sky_next_moon_node_f32, rm_sky_next_moon_node_i64, rm_sky_next_moon_node_ratio, rm_sky_next_moon_quarter, rm_sky_next_moon_quarter_f32, rm_sky_next_moon_quarter_i64, rm_sky_next_moon_quarter_ratio, rm_sky_next_solar_eclipse, rm_sky_next_solar_eclipse_f32, rm_sky_next_solar_eclipse_i64, rm_sky_next_solar_eclipse_ratio, rm_sky_next_solar_longitude_f32, rm_sky_next_solar_longitude_i64, rm_sky_next_solar_longitude_ratio, rm_sky_nutation, rm_sky_nutation_f32, rm_sky_nutation_i64, rm_sky_nutation_ratio, rm_sky_parallactic_angle_f32, rm_sky_parallactic_angle_i64, rm_sky_parallactic_angle_ratio, rm_sky_phase_angle_f32, rm_sky_phase_angle_i64, rm_sky_phase_angle_ratio, rm_sky_planet_transit_search, rm_sky_precess_equatorial, rm_sky_precess_equatorial_f32, rm_sky_precess_equatorial_i64, rm_sky_precess_equatorial_ratio, rm_sky_refraction_from_apparent_f32, rm_sky_refraction_from_apparent_i64, rm_sky_refraction_from_apparent_ratio, rm_sky_refraction_from_true_f32, rm_sky_refraction_from_true_i64, rm_sky_refraction_from_true_ratio, rm_sky_sun_horizontal, rm_sky_sun_horizontal_f32, rm_sky_sun_horizontal_i64, rm_sky_sun_horizontal_ratio, rm_sky_sun_hour_angle, rm_sky_sun_hour_angle_f32, rm_sky_sun_hour_angle_i64, rm_sky_sun_hour_angle_ratio, rm_sky_sun_position_f32, rm_sky_sun_position_i64, rm_sky_sun_position_ratio, rm_sky_sun_rise_set_f32, rm_sky_sun_rise_set_i64, rm_sky_sun_rise_set_ratio, rm_sky_sun_times_f32, rm_sky_sun_times_i64, rm_sky_sun_times_ratio, rm_sky_topocentric_equatorial, rm_sky_topocentric_equatorial_f32, rm_sky_topocentric_equatorial_i64, rm_sky_topocentric_equatorial_ratio, rm_sky_tt_from_ut1, rm_sky_tt_from_ut1_f32, rm_sky_tt_from_ut1_i64, rm_sky_tt_from_ut1_ratio, rm_sky_twilight, rm_sky_twilight_f32, rm_sky_twilight_i64, rm_sky_twilight_ratio, rm_sky_unix_from_jd_f32, rm_sky_unix_from_jd_i64, rm_sky_unix_from_jd_ratio, rm_sky_ut1_from_tt, rm_sky_ut1_from_tt_f32, rm_sky_ut1_from_tt_i64, rm_sky_ut1_from_tt_ratio, rm_sky_version
- unresolved wasm examples: angularSeparation, angular_separation, brightLimbAngle, bright_limb_angle, calendarDate, calendar_date, call, constellationAt, constellationAtB1875, day_of_week, day_of_year, deltaT, delta_t, eclipticToEquatorial, ecliptic_to_equatorial, equation_of_time, equatorialToHorizontal, equatorial_to_ecliptic, equatorial_to_galactic, equatorial_to_horizontal, equinox_solstice, galactic_to_equatorial, geocentricObserver, geocentric_observer, greenwichApparentSiderealTime, greenwichMeanSiderealTime, greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time, gregorian_easter, horizontal_to_equatorial, illuminatedFraction, illuminated_fraction, jd_from_unix, julianDay, julian_day, lunar_shadow_radii, meanObliquity, mean_obliquity, moonIllumination, moonPosition, moonRiseSet, moon_horizontal, moon_illumination, moon_position, moon_rise_set, moon_topocentric, nextApsisKepler, nextApsisSearch, nextMoonQuarter, next_lunar_eclipse, next_moon_apsis, next_moon_node, next_moon_quarter, next_solar_eclipse, next_solar_longitude, nutation, parallactic_angle, phaseAngle, phase_angle, planetTransitSearch, precess_equatorial, refractionFromApparent, refractionFromTrue, refraction_from_apparent, refraction_from_true, riseTransitSet, sunPosition, sunRiseSet, sun_horizontal, sun_hour_angle, sun_position, sun_rise_set, topocentricEquatorial, topocentric_equatorial, ttFromUt1, tt_from_ut1, twilight, unix_from_jd, ut1FromTt, ut1_from_tt
- unresolved wasm ranges: angularSeparation, angular_separation, brightLimbAngle, bright_limb_angle, calendarDate, calendar_date, call, constellationAt, constellationAtB1875, day_of_week, day_of_year, deltaT, delta_t, eclipticToEquatorial, ecliptic_to_equatorial, equation_of_time, equatorialToHorizontal, equatorial_to_ecliptic, equatorial_to_galactic, equatorial_to_horizontal, equinox_solstice, galactic_to_equatorial, geocentricObserver, geocentric_observer, greenwichApparentSiderealTime, greenwichMeanSiderealTime, greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time, gregorian_easter, horizontal_to_equatorial, illuminatedFraction, illuminated_fraction, jd_from_unix, julianDay, julian_day, lunar_shadow_radii, meanObliquity, mean_obliquity, moonIllumination, moonPosition, moonRiseSet, moon_horizontal, moon_illumination, moon_position, moon_rise_set, moon_topocentric, nextApsisKepler, nextApsisSearch, nextMoonQuarter, next_lunar_eclipse, next_moon_apsis, next_moon_node, next_moon_quarter, next_solar_eclipse, next_solar_longitude, nutation, parallactic_angle, phaseAngle, phase_angle, planetTransitSearch, precess_equatorial, refractionFromApparent, refractionFromTrue, refraction_from_apparent, refraction_from_true, riseTransitSet, sunPosition, sunRiseSet, sun_horizontal, sun_hour_angle, sun_position, sun_rise_set, topocentricEquatorial, topocentric_equatorial, ttFromUt1, tt_from_ut1, twilight, unix_from_jd, ut1FromTt, ut1_from_tt
- unresolved wasm units: angularSeparation, angular_separation, brightLimbAngle, bright_limb_angle, calendarDate, calendar_date, call, constellationAtB1875, day_of_week, day_of_year, deltaT, delta_t, eclipticToEquatorial, ecliptic_to_equatorial, equation_of_time, equatorialToHorizontal, equatorial_to_ecliptic, equatorial_to_galactic, equatorial_to_horizontal, equinox_solstice, galactic_to_equatorial, geocentricObserver, geocentric_observer, greenwichApparentSiderealTime, greenwichMeanSiderealTime, greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time, gregorian_easter, horizontal_to_equatorial, illuminatedFraction, illuminated_fraction, jd_from_unix, julianDay, julian_day, lunar_shadow_radii, meanObliquity, mean_obliquity, moonIllumination, moonPosition, moonRiseSet, moon_horizontal, moon_illumination, moon_position, moon_rise_set, moon_topocentric, nextApsisKepler, nextApsisSearch, nextMoonQuarter, next_lunar_eclipse, next_moon_apsis, next_moon_node, next_moon_quarter, next_solar_eclipse, next_solar_longitude, nutation, parallactic_angle, phaseAngle, phase_angle, planetTransitSearch, precess_equatorial, refractionFromApparent, refractionFromTrue, refraction_from_apparent, refraction_from_true, riseTransitSet, sunPosition, sunRiseSet, sun_horizontal, sun_hour_angle, sun_position, sun_rise_set, topocentricEquatorial, topocentric_equatorial, ttFromUt1, tt_from_ut1, twilight, unix_from_jd, ut1FromTt, ut1_from_tt
- unresolved python examples: angular_separation, bright_limb_angle, calendar_date, constellation_at, constellation_at_b1875, day_of_week, delta_t, ecliptic_to_equatorial, equation_of_time, equatorial_to_ecliptic, equatorial_to_galactic, equatorial_to_horizontal, equinox_solstice, galactic_to_equatorial, geocentric_observer, greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time, horizontal_to_equatorial, illuminated_fraction, jd_from_unix, julian_day, local_solar_eclipse, lunar_shadow_radii, mean_obliquity, moon_illumination, moon_position, moon_rise_set, next_apsis_kepler, next_apsis_search, next_lunar_eclipse, next_moon_apsis, next_moon_node, next_moon_quarter, next_solar_eclipse, next_solar_longitude, nutation, parallactic_angle, phase_angle, planet_transit_search, precess_equatorial, refraction_from_apparent, refraction_from_true, rise_transit_set, sun_horizontal, sun_hour_angle, sun_position, sun_rise_set, topocentric_equatorial, tt_from_ut1, twilight, unix_from_jd, ut1_from_tt
- unresolved python ranges: angular_separation, bright_limb_angle, calendar_date, constellation_at, constellation_at_b1875, day_of_week, delta_t, ecliptic_to_equatorial, equation_of_time, equatorial_to_ecliptic, equatorial_to_galactic, equatorial_to_horizontal, equinox_solstice, galactic_to_equatorial, geocentric_observer, greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time, horizontal_to_equatorial, illuminated_fraction, jd_from_unix, julian_day, local_solar_eclipse, lunar_shadow_radii, mean_obliquity, moon_illumination, moon_position, moon_rise_set, next_apsis_kepler, next_apsis_search, next_lunar_eclipse, next_moon_apsis, next_moon_node, next_moon_quarter, next_solar_eclipse, next_solar_longitude, nutation, parallactic_angle, phase_angle, planet_transit_search, precess_equatorial, refraction_from_apparent, refraction_from_true, rise_transit_set, sun_horizontal, sun_hour_angle, sun_position, sun_rise_set, topocentric_equatorial, tt_from_ut1, twilight, unix_from_jd, ut1_from_tt
- unresolved python units: angular_separation, bright_limb_angle, calendar_date, constellation_at, constellation_at_b1875, day_of_week, delta_t, ecliptic_to_equatorial, equation_of_time, equatorial_to_ecliptic, equatorial_to_galactic, equatorial_to_horizontal, equinox_solstice, galactic_to_equatorial, geocentric_observer, greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time, horizontal_to_equatorial, illuminated_fraction, jd_from_unix, julian_day, local_solar_eclipse, lunar_shadow_radii, mean_obliquity, moon_illumination, moon_position, moon_rise_set, next_apsis_kepler, next_apsis_search, next_lunar_eclipse, next_moon_apsis, next_moon_node, next_moon_quarter, next_solar_eclipse, next_solar_longitude, nutation, parallactic_angle, phase_angle, planet_transit_search, precess_equatorial, refraction_from_apparent, refraction_from_true, rise_transit_set, sun_horizontal, sun_hour_angle, sun_position, sun_rise_set, topocentric_equatorial, tt_from_ut1, twilight, unix_from_jd, ut1_from_tt
- unresolved go examples: AngularSeparation, BrightLimbAngle, DayOfWeek, DayOfYear, DeltaT, EclipticToEquatorial, EquationOfTime, EquatorialToEcliptic, EquatorialToGalactic, EquatorialToHorizontal, EquinoxSolstice, Float, Floats, GalacticToEquatorial, GeocentricObserver, GreenwichApparentSiderealTime, GreenwichMeanSiderealTime, GregorianEaster, HorizontalToEquatorial, IlluminatedFraction, JdFromUnix, JulianDay, LunarShadowRadii, MeanObliquity, MoonHorizontal, MoonRiseSet, MoonTopocentric, NewCalendarDate, NewLocalSolarEclipse, NewMoonIllumination, NewMoonPosition, NewNutation, NewSunPosition, NewTwilight, NextApsisKepler, NextApsisSearch, NextLunarEclipse, NextMoonApsis, NextMoonNode, NextMoonQuarter, NextSolarEclipse, NextSolarLongitude, ParallacticAngle, PhaseAngle, PlanetTransitSearch, PrecessEquatorial, Read, RefractionFromApparent, RefractionFromTrue, RiseTransitSet, SunHorizontal, SunHourAngle, SunRiseSet, TopocentricEquatorial, TtFromUt1, UnixFromJd, Ut1FromTt
- unresolved go ranges: Float, Floats, JulianDay, NewTwilight, Read
- unresolved go units: Float, Floats, NewTwilight, Read
- unresolved perl examples: ffi, fields_of, find_library, kind_name_of, library_names, library_path, message, new, record_class, throw
- unresolved perl ranges: ffi, fields_of, find_library, kind_name_of, library_names, message, new, record_class, throw
- unresolved perl units: ffi, fields_of, find_library, kind_name_of, library_names, library_path, message, new, record_class, throw
- unresolved matlab examples: angular_separation, bright_limb_angle, build_pkg, calendar_date, day_of_week, day_of_year, delta_t, ecliptic_to_equatorial, equation_of_time, equatorial_to_ecliptic, equatorial_to_galactic, equatorial_to_horizontal, equinox_solstice, galactic_to_equatorial, geocentric_observer, greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time, gregorian_easter, guard_run, horizontal_to_equatorial, illuminated_fraction, jd_from_unix, julian_day, local_solar_eclipse, lunar_shadow_radii, mean_obliquity, moon_horizontal, moon_illumination, moon_position, moon_rise_set, moon_topocentric, next_apsis_kepler, next_apsis_search, next_lunar_eclipse, next_moon_apsis, next_moon_node, next_moon_quarter, next_solar_eclipse, next_solar_longitude, nutation, parallactic_angle, phase_angle, planet_transit_search, precess_equatorial, refraction_from_apparent, refraction_from_true, ricemath_sky_call, ricemath_sky_guard, rise_transit_set, shell_quote, sun_horizontal, sun_hour_angle, sun_position, sun_rise_set, sun_times, topocentric_equatorial, tt_from_ut1, twilight, unix_from_jd, ut1_from_tt, version, write_index
- unresolved matlab ranges: build_pkg, ricemath_sky_call, shell_quote, write_index
- unresolved matlab units: build_pkg, guard_run, ricemath_sky_call, ricemath_sky_guard, shell_quote, version, write_index
- unresolved excel examples: angular_separation, bright_limb_angle, calendar_date, day_of_week, day_of_year, delta_t, ecliptic_to_equatorial, equation_of_time, equatorial_to_ecliptic, equatorial_to_galactic, equatorial_to_horizontal, equinox_solstice, galactic_to_equatorial, geocentric_observer, greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time, gregorian_easter, horizontal_to_equatorial, illuminated_fraction, jd_from_unix, julian_day, lunar_shadow_radii, mean_obliquity, moon_horizontal, moon_illumination, moon_position, moon_rise_set, moon_topocentric, next_apsis_kepler, next_lunar_eclipse, next_moon_apsis, next_moon_node, next_moon_quarter, next_solar_eclipse, next_solar_longitude, nutation, parallactic_angle, phase_angle, precess_equatorial, refraction_from_apparent, refraction_from_true, sun_horizontal, sun_hour_angle, sun_position, sun_rise_set, sun_times, topocentric_equatorial, tt_from_ut1, twilight, unix_from_jd, ut1_from_tt, local_solar_eclipse
- unresolved excel-xll examples: angular_separation, bright_limb_angle, calendar_date, day_of_week, day_of_year, delta_t, ecliptic_to_equatorial, equation_of_time, equatorial_to_ecliptic, equatorial_to_galactic, equatorial_to_horizontal, equinox_solstice, galactic_to_equatorial, geocentric_observer, greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time, gregorian_easter, horizontal_to_equatorial, illuminated_fraction, jd_from_unix, julian_day, local_solar_eclipse, lunar_shadow_radii, mean_obliquity, moon_horizontal, moon_illumination, moon_position, moon_rise_set, moon_topocentric, next_apsis_kepler, next_lunar_eclipse, next_moon_apsis, next_moon_node, next_moon_quarter, next_solar_eclipse, next_solar_longitude, nutation, parallactic_angle, phase_angle, precess_equatorial, refraction_from_apparent, refraction_from_true, sun_horizontal, sun_hour_angle, sun_position, sun_rise_set, sun_times, topocentric_equatorial, tt_from_ut1, twilight, unix_from_jd, ut1_from_tt
- unresolved excel-xll ranges: angular_separation, bright_limb_angle, calendar_date, day_of_week, day_of_year, delta_t, ecliptic_to_equatorial, equation_of_time, equatorial_to_ecliptic, equatorial_to_galactic, equatorial_to_horizontal, equinox_solstice, galactic_to_equatorial, geocentric_observer, greenwich_apparent_sidereal_time, greenwich_mean_sidereal_time, gregorian_easter, horizontal_to_equatorial, illuminated_fraction, jd_from_unix, julian_day, local_solar_eclipse, lunar_shadow_radii, mean_obliquity, moon_horizontal, moon_illumination, moon_position, moon_rise_set, moon_topocentric, next_apsis_kepler, next_lunar_eclipse, next_moon_apsis, next_moon_node, next_moon_quarter, next_solar_eclipse, next_solar_longitude, nutation, parallactic_angle, phase_angle, precess_equatorial, refraction_from_apparent, refraction_from_true, sun_horizontal, sun_hour_angle, sun_position, sun_rise_set, sun_times, topocentric_equatorial, tt_from_ut1, twilight, unix_from_jd, ut1_from_tt

### Route mutation coverage

Route O and X: for each function and result field of tests/fixtures/values.tsv, a wrong value of that field alone and a wrong error kind fail the shared replay (in memory, no fixture edit).

Route P: only the galactic, horizontal and ecliptic round-trip fields and the callback error kind are mutated. Unresolved: the other route P assertions are inline in their test files and have no callable check to mutate. D7.2, D7.3 and D7.4 stay SKIPPED. D1.27 stays SKIPPED (no authorized local upstream source, no pinned inventory).

Recheck 3 (2026-12-15, base 96e40c149347a5cad14a3d7e674ee125c1e3cdae, after SKY-SVERIF-FIX-R3-1-DOCUMENTATION, -R3-2-BOUNDARIES and -R3-4-AUDIT; SKY-SVERIF-FIX-R3-3-BINDINGS is still in progress and not merged):
- `cargo test --offline --test sverif` exits 0: 22 passed, 0 failed, 0 ignored, 2.36 s. No `#[ignore]` remains in tests/sverif.rs.
- F3 — CLOSED: `public_documentation_inventory` and `release_inventory_matches_documentation` pass without ignore (see D6.2, D6.7). Evidence: the run above.
- F1 stays CLOSED.
- F2 — OPEN — B: no ignored test belongs to it. D3, D4, D5 and D7 SKIPPED cells keep the gaps named in the table; the binding inventories of R3-3 are not merged, so D5.1-D5.17 are unchanged. The R3-2 and R3-4 tests pass but the table cells were not promoted: no complete per-argument oracle matrix, no independent generator for D4.5-D4.9, D4.11, D4.13-D4.17, and no authorized upstream source for D1.27.
- `python3 -I -c 'import mpmath'` works (mpmath 1.3.0); no upstream astronomy module is importable. D1.27 stays SKIPPED.
- No code defect was found. No line of src/, capi/, wasm/, go/, python/, spec/, fixtures or oracle changed.
- Follow-ups: docs/sverif/followups.md lists three R4 rows.

SVERIF: B 2026-12-15 96e40c149347a5cad14a3d7e674ee125c1e3cdae

## Repair evidence (2026-12-31)

This section supplements the historical rechecks above; it assigns no grade.
`docs/sverif/followups.md` now gives an explicit disposition for every historically
SKIPPED identifier, including the remaining work. Historical claims that the
binding inventory, loader test or NoConvergence mapping tests had not merged are
superseded by the passing checks below. Historical no-f32 statements describe the
original core surface; generated number forms are now present and remain subject
to their generator checks.

A new numerical defect was reproduced: with equal distances and elongation 1e-10,
the old phase angle returned pi/2 instead of (pi-1e-10)/2, an error about 5e-11 rad.
Both Rust and pure Go regression tests failed before repair. The independent
80-digit oracle then exposed another error for adjacent distances at scale 1e-300:
the intermediate repair returned 1.5709073490964032 instead of 1.570962107714047
for elongation 1e-12. This came from subtracting separately rounded scaled inputs.

Rust and pure Go now form the distance difference before scaling, and use
`gap + 2 R sin(psi/2)^2` for comparable distances near conjunction. The formula is
derived from the existing triangle model in `docs/methods/illumination.md`.
The direct triangle formula at 80 digits supplies 77 fresh reference points in
`tests/sverif/generated/conjunction.tsv`; no reference value was typed by hand.
Its generator records date, mpmath version, precision and SHA256 of its own source.
`conjunction_oracle_points` verifies the source hash, disjointness from the original
phase-angle fixtures, the existing C9 1e-14 rad bound, and rejection of displaced
outputs. This measures numerical agreement with the model, not physical accuracy.

`independent_geometry_properties` adds analytic witnesses for meridian altitude,
sidereal rate, obliquity trend, meridian parallactic angle, galactic pole,
ellipsoid residual, far-body convergence, horizon depression, distant-Sun phase,
quadrature and limb symmetry. Each tolerance has its reason beside its assertion:
frame roundoff, Earth-radius/distance, the distance-ratio phase perturbation, or
the secular sidereal polynomial. No original fixture or tolerance changed.

Focused verification on the repaired checkout:

- `cargo test --offline --locked -j 2 --test sverif --test illumination --test phases --test uncertain --no-default-features`:
  57 passed, zero failures/ignores, including 25 verification tests (2.76 seconds
  for that suite). The later disposition test and horizon-depression assertion
  are checked in the final focused run.
- `cargo clippy --offline --locked -j 2 --lib --test sverif -- -D warnings`: passed
  after adding the required numeric separators; no lint exception added.
- C `sverif_recheck.c`, compiled with `-std=c99 -Wall -Wextra -Werror -pedantic`
  against the rebuilt release static library: `all checks passed`.
- `PYTHONPATH=python RICEMATH_SKY_LIB=target/release/libricemath_sky_capi.so python3 -m pytest -q -p no:cacheprovider python/tests/test_sverif_recheck.py`:
  7 passed in 0.61 seconds (the actual invocation uses an absolute library path).
- `CGO_ENABLED=1 go test -tags ricemath_capi -run TestSverif -count=1 ./...`:
  pure Go and cgo passed, including declared signatures, absent/error outcomes and
  NoConvergence mapping. The rebuilt library is rechecked in the final run.

No `#[ignore]` remains in `tests/sverif.rs`; none was added. The full gate is
reserved for the factory by the session instructions and was not run here. Its
result is not inferred from the focused checks. F2's exhaustive coverage and
semantic audit gaps remain explicitly open in the follow-up ledger; passing the
new tests alone does not close those gaps.

Final focused checks:

- Verification suite: 26 passed, zero failures/ignores, 4.13 seconds. This includes
  `open_findings_have_dispositions`, which failed before the ledger was added.
- The new 77-point oracle replay also passes through pure Go
  (`TestSverifConjunctionOraclePureGo`), ctypes/C
  (`test_conjunction_oracle_through_ctypes`), wasm Sky and wasm F64.
  The wasm declaration/geometry recheck completes in 48.9 ms.
- The dependent Rust checks pass: 75 library unit tests, 8 illumination tests,
  7 phase tests, 7 `mutants_1_phases` tests, 5 `mutants_3_phases` tests,
  5 `mutants_5_phases_illumination` tests, 4 `mutants_7_phases_sun_events` tests,
  3 `mutants_8_phases_sun_events` tests, 4 uncertain-phase tests,
  2 uncertain-reference tests and 2 number-form tests.
- Three older scaling mutation witnesses asserted pi/2 exactly when the Moon
  distance was made with a rounded cosine. That rounded product does not make the
  mathematical triangle denominator zero. They now pin the stable unscaled
  half-angle arithmetic, retaining exact-bit comparisons, the original grids and
  the exact 1e-100/1e100 scaling-threshold checks. Independent oracle agreement is
  checked separately. No tolerance was widened.
- Full pure Go/cgo tests and `go vet` pass. `golangci-lint` reports zero issues;
  its cache writes outside the checkout were unavailable, without affecting its
  result. Source/spec/fixture/bibliography/number-form checks, Rust formatting,
  Clippy, Python tool lint/format and basics checks pass.

Work remains in the F2 continuation boundaries of the follow-up ledger. In
particular, this change does not claim exhaustive per-argument extremes,
item-by-item semantic documentation validation or every route P mutation. The
full gate is pending the factory; no gate pass is claimed in this session.

The final no_std rerun passes all 26 verification, 8 illumination and 5 scaling
mutation tests; Clippy passes again. The final ctypes rerun has 8 passing tests
in 0.71 seconds. Python lint/format, basics, fixture integrity, bibliography and
number forms pass. Go lint rerun with its cache inside the checkout reports
`0 issues.` without the earlier cache-write warnings.

## Recheck 5 evidence (2027-01-01)

The assigned base is `d1f43dcf848ccc645d61316bbbb6131398594dc3`;
the checkout began at `0dde4f2fab30f22b4a534979d3b2b19693f66dd9`.
Only this report, followups.md, verification tests, the changelog part and the
mandatory worker notes are changed. Earlier dated runs above are historical.

- `python3 -I -c 'import mpmath; print(mpmath.__version__)'`: 1.3.0,
  so the prescribed fallback interpreter was unnecessary.
- Both `tools/sverif/fresh_points.py` and `tools/sverif/conjunction_points.py`
  ran with `Path.write_text` intercepted in memory. Comparing every non-comment
  line with the stored TSV gave exact equality, including all decimal reference
  values and tolerances: 477 total lines and 81 total lines respectively.
  Generation-date headers were deliberately excluded from equality; no generated
  file was rewritten. This recomputation uses mpmath, never the library under test.
- `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: all 26
  pre-existing tests passed, 0 failures/ignores, 3.33 seconds. This confirms F1/F3
  independently of the repair prose and exercises each boundary, property,
  binding-documentation, provenance and route-mutation witness named in the
  remaining SKIPPED cells. A passing partial witness does not close a full clause.
- The new `recheck_grade_matches_open_findings` test first failed as intended:
  the report had no current final SVERIF line. It computes the grade from the
  current open-finding rows and checks the date/base and named F1/F3 closure
  witnesses. Final post-edit results are recorded below.
- Rebuilt release C and wasm libraries with locked offline Cargo, two jobs.
  `cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/sverif_recheck.c target/release/libricemath_sky_capi.a -ldl -lpthread -lm -o target/capi/sverif-recheck`
  followed by `target/capi/sverif-recheck`: `all checks passed`.
- `node wasm/js/sverif_recheck.mjs target/wasm32-unknown-unknown/release/ricemath_sky_wasm.wasm`:
  49 numeric and 27 object operations passed in 36.5 ms.
- `PYTHONPATH=python RICEMATH_SKY_LIB="$PWD/target/release/libricemath_sky_capi.so" python3 -m pytest -q -p no:cacheprovider python/tests/test_sverif_recheck.py`:
  8 passed in 0.62 seconds, including isolated missing-library failure,
  synthetic NoConvergence mapping and all 77 conjunction oracle rows.
- `mw-test tests/sverif.rs` failed before executing tests: the wrapper selected
  unrelated Python files and passed them as Cargo arguments. The direct focused
  Cargo command above is the executable verification result; the wrapper result
  is not reported as a test pass.

The full gate is reserved for the factory and was not run. D7.7 remains SKIPPED
pending its result; no current `GATE GREEN` is asserted. This is a validation
limitation, not a newly reproduced numerical defect. Existing source/access limits
and the unfinished F2 coverage retain grade B rather than an inferred A.

Additional fresh outcomes:

- From `go/`, `nice -n 10 env CGO_ENABLED=1 go test -p 2 -tags ricemath_capi -run TestSverif -count=1 -v ./...`:
  five pure Go tests and four cgo tests passed (0.377 / 0.021 seconds per package).
  This includes signatures, fresh fields, errors/absent events, conjunction and
  synthetic NoConvergence mapping. It does not establish natural-search reachability.
- Locked offline Cargo tests with two jobs for `sverif`, `illumination`, `phases`,
  `frames`, `time`, `calendar`, `refraction`, `parallax`, `sun`, `moon`,
  `sun_events`, `moon_events`, `sun_local`, `moon_local`, `seasons`,
  `moon_apsides`, `lunar_eclipse` and `solar_eclipse`: 135 tests passed,
  zero failures/ignores; the verification suite itself had 27 passes in 3.70 seconds.
- `python3 -I tools/check_specs.py`: 23 specs, 54 functions, 77 implemented,
  all consistent. `python3 -I tools/check_fixtures.py`: 5 files match MANIFEST.
  `python3 -I tools/lint/check_fn_docs.py`: 20 Rust files pass required sections.
  `python3 -I tools/bibliography.py --check`: 83 public functions, 16 complete,
  67 honest gaps, 0 faults. `python3 -I tools/gen_number_forms.py --check`:
  14 modules pass, no missing lists.
- The statement inventory was compared with dod.md: 111 definitions, 111 results,
  no missing, extra or duplicate identifiers. Every remaining SKIPPED identifier
  has a follow-up disposition, including the factory-only gate check.
- Isolated import probes find no astronomy, astronomy_engine, astropy, skyfield or
  ephem package. This supports the offline upstream-comparison limit, not a claim
  that no independent astronomy implementation exists elsewhere.
- Initial `python3 -I tools/check_basics.py` failed on the README link to
  `docs/pages/bibliography.md` while the generated bibliography prerequisite was
  absent. A subsequent run passed (`basics: ok`). The gate explicitly materializes
  bibliography output before basics; the focused prerequisite sequence is repeated
  below. README.md and checker code are unchanged from the assigned base.

- Final no_std verification: 27 passed, 0 failures/ignores, 3.92 seconds.
  `nice -n 10 cargo clippy --offline --locked -j 2 --test sverif -- -D warnings`
  passes. `rustfmt --edition 2024 --check tests/sverif.rs` passes.

- Gate prerequisites rerun directly: `python3 -I tools/bibliography.py --write`,
  `python3 -I tools/check_basics.py --self-test`,
  `python3 -I tools/check_basics.py` and `python3 -I tools/parts.py --check`
  pass (`files written`, `the self-test is good`, `basics: ok`, `parts: ok`).
  Generated output is not hand-edited. This resolves the initial basics failure
  without changing source code and does not substitute for the full gate.

SVERIF: B 2027-01-01 d1f43dcf848ccc645d61316bbbb6131398594dc3
