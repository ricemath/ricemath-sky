Release verification recheck 2, 2026-12-07. Grade B (F2, F3); base efe41ec0235983743ccc0cd4534c7050c7941111. Recheck 1 (base c196bd799d136695217ce9623664d74c07cfa6a8) also gave B; its text is kept below and the recheck 2 section near the end supersedes it where they differ.
Evidence establishes sampled agreement with the stated models, not measured ephemeris accuracy. The API is f64 only; f32 checks are inapplicable. This recheck replaces the earlier, contradictory gate and ignore summaries. It changes no implementation, spec, fixture, oracle or plan.

| Statement ids | Result | Evidence and limits |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18, D1.19, D1.20 | yes | `tools/check_specs.py`: 20 specs, 50 functions, 50 implemented, all consistent; `fresh_oracle_points` compiles all specified calls. Public declarations and result fields in time/frames/sun/moon/phases modules match the adapters. |
| D1.21, D1.22, D1.23 | yes | Public result-field accesses compile in fresh adapters; constants read in `src/constants.rs`; original replay tests compile result types/enums and VERSION. |
| D1.24, D1.25, D1.26 | yes | `src/lib.rs` re-exports original operations and declares public modules. `rg -n "todo!|unimplemented!|panic!" src/` returned no matches. Spec checker reports every function implemented; no f32 signature. |
| D1.27 | SKIPPED | F2: Astronomy Engine inventory/source unavailable; no port-completeness assertion. Recheck 2 tried again: `python3 -I` imports mpmath 1.3.0, numpy and scipy, but none of astronomy, astronomy_engine, astropy, skyfield or ephem; no authorized local upstream source or pinned inventory exists. |
| D1.28, D1.29 | yes | PLAN exclusions retained; extension specs and implementations checked. Core forbids unsafe; source has no allocator use and Cargo library dependency is libm only; gate checks std and no_std. |
| D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7 | yes | Fresh route O field-by-field replay and existing time/frames/sun/moon/parallax/refraction replay tests; existing fixture tolerances retained, including solar 1e-11 rad / 2e-13 au and the original lunar per-field table (longitude/RA 2e-10, latitude/declination 1e-10, parallax 1e-14 rad; distance 1e-6 km). |
| D2.8 | yes | F1 CLOSED: `phase_angle_extreme_distance` passes without ignore at the generated 40-digit oracle bound; `fresh_oracle_points` covers ordinary geometry. |
| D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D2.17, D2.18 | yes | Fresh hourly event roots use gen_fixtures.event_rows bounds; quarter/season roots 1e-8 day, apsis/node residual-dependent bounds, eclipse field-specific bounds. Existing calendar, inverse/precession, local, season, apsis and eclipse tests provide additional O/X/P coverage. |
| D3.1, D3.9 | SKIPPED | F1 CLOSED for maximum equal distances; F2 remains open for the complete per-argument signed-extreme and distance-ratio matrix. Existing adjacent-distance tests pass. |
| D3.2, D3.4, D3.5, D3.7, D3.8, D3.10, D3.12, D3.13, D3.15 | SKIPPED | F2: existing boundary/error fixtures and fresh nearby samples are evidence, but no complete per-argument next-representable endpoint matrix or exhaustive regime/iteration/class-transition witness was established. |
| D3.3, D3.6 | SKIPPED | F2: time/frame fixture tests cover negative years, leap cases, poles and separations; fresh tests do not independently cover every listed singularity and adjacent representable input. |
| D3.14 | SKIPPED | F2: all three error variants have explicit public callback witnesses; the 50-operation nonfinite matrix checks earliest invalid names with later inputs also invalid. Complete finite-endpoint/signed-extreme reason/precedence coverage and natural-search failure reachability remain unresolved. D3.11 separately records the completed transit-wrap witness. |
| D3.16 | yes | No declared core f32 surface; all generated inputs and comparison arithmetic use f64. |
| D4.3, D4.5, D4.6, D4.7, D4.8, D4.9, D4.11, D4.13, D4.14, D4.15, D4.16, D4.17 | SKIPPED | F2: existing module property tests run in the gate; fresh oracle samples cover all operations but do not independently establish every stated round-trip, sequence, monotonicity and geometric property over fresh inputs. |
| D5.1, D5.2, D5.3 | SKIPPED | F2 (recheck 2: C/wasm surfaces unchanged by R2 rows; capi/tests/sverif_recheck.c adds constants, error-kind helpers, null details and callbacks, but no complete argument-order inventory of every declaration): gate contains fresh independent O probes for all 50 C/wasm operations and paired Sky methods, plus callbacks. Full signature/argument-shape inventory remains incomplete; current execution result is recorded below. |
| D5.4, D5.5, D5.6, D5.7 | SKIPPED | F2: recheck 2 adds fresh route-O replay through pure Go (`TestSverifFreshOracleFieldsPureGo`), cgo (`TestSverifFreshOracleFieldsCgo`) and ctypes (`test_fresh_oracle_fields_through_ctypes`); they pass in the gate. The ctypes signature check covers 5 named functions and the replay requires at least 25 covered operations, so a complete declared argument-order/units inventory and the D5.7 per-function disposition crosswalk are still not established. |
| D5.8, D5.9, D5.10 | SKIPPED | F2: C probe covers each floating argument with NaN/both infinities, earliest field, reason and unchanged outputs. Null-detail, complete callback/context/thread/error-kind audit remains incomplete. |
| D5.11, D5.12 | SKIPPED | F2: Node fresh probe checks positioned errors, BAD_CALL and absent-event null/flags/NaN. Full raw-ABI, result lifetime and error reachability inventory remains incomplete. |
| D5.13, D5.14, D5.15, D5.16 | SKIPPED | F2 (recheck 2: Go/cgo error and absent-event probes and ctypes error-class, NaN/inf detail and callback-propagation probes pass; NoConvergenceError has no reachable public witness and the ctypes loader failure is checked by class only, not by an isolated failed load): present binding fixture replays improve transport evidence; complete independent Go/cgo/ctypes fields, errors, loader, constants and helper inventory remains incomplete. |
| D5.17 | SKIPPED | F2: assessed C, wasm Sky/F64, pure Go, cgo and ctypes declarations named in dod.md; no defect assigned to absent/deferred APIs. No complete inventory of additional surfaces or open-row ownership was independently verified. |
| D6.1, D6.3, D6.4, D6.6 | SKIPPED | F2: `python3 -I tools/lint/check_fn_docs.py` passes (15 Rust files); examples/usage/error sections are structural evidence. A complete item-by-item binding units/range/example audit was not established; no f32 conversion is applicable. |
| D6.2 | no | F3: `src/constants.rs::J2000` and other public constants have unit descriptions but no source/locator/read statement; citations in specs do not satisfy the literal every-public-item doc requirement. |
| D6.5 | yes | PLAN explicitly says physical accuracy was not measured; src/lib.rs states short/truncated series; riseset module documents hourly-sampling/grazing limitation. |
| D6.7 | yes | F3 records stale exclusions: PLAN later-work paragraph still excludes eclipses, apsides, seasons, Python and other languages despite present specs/bindings. No completed present surface was excused by that prose. |
| D7.1 | yes | Oracle imports/math inspected; no crate/binding calls in fresh generation. `python3 -I tools/check_fixtures.py`: 3 files match MANIFEST. Original fixtures and generators unchanged. |
| D7.2 | SKIPPED | F2: manifest/header checks and fresh regeneration comparison are repeated below. Source hashes are still not recorded for every extension and fresh-reference source; versions/precision alone do not satisfy the whole statement. |
| D7.3 | SKIPPED | F2: complete pre-existing assertion inventory not established; fresh tests use common::diff/within at the route O bound. Event bounds come from original generator; integer/enum flags exact. Solar angular and distance bounds are separate; lunar fields use gen.MOON_TOL directly; no tolerance widened after a code disagreement. |
| D7.4 | SKIPPED | F2: tests/replay_guard.rs rejects wrong results/error kinds for shared helper; new fresh O covers 50 operations, but no complete X/P field-by-field mutation inventory. |
| D7.5 | yes | The two strengthened F3 tests fail for the documented missing outcomes and carry explicit F3 ignore reasons; all other focused tests pass. Timings and ignore inventory appear below. Mutation coverage remains D7.4. |
| D7.6 | yes | Generator rejects seed tuple collisions; fresh_inputs_are_disjoint independently rechecks rounded f64 tuples and requires 50 operations plus F1. Every result field is replayed; f32 does not exist. |
| D7.7 | yes | Recheck 2: the prescribed gate with run-local temporary and cache folders exits 0 and its last line is `GATE GREEN`, including the Wine XLL harness that failed in recheck 1. MATLAB optional checks still print `have: command not found`, so no MATLAB runtime agreement is claimed. |
| D3.11 | yes | F2: `callback_states_and_errors` independently supplies nonfinite values in each body field, out-of-range declinations and all three explicit error variants; verifies one callback call, supplied TT, exact propagated errors and zero calls for invalid search inputs. `analytic_event_boundaries_and_transit_wrap` rejects a negative-to-positive longitude wrap as transit. |
| D4.1, D4.2 | yes | Reuse `tests/time.rs::{consecutive_days_round_trip,leap_years,scales_are_inverse}` and `tests/calendar.rs::calendar_properties`: fractional round trips, negative years, year zero, leap centuries, TT/UT1 inversion, weekday advances, ordinals and Easter bounds. |
| D4.4 | yes | Reuse `tests/frames.rs::separation_properties` for symmetry, meridian latitude difference and opposite directions. Fresh Cartesian pole/rotation sweeps were removed as overlapping coverage; D3.6 and D4.3 remain SKIPPED. |
| D4.10 | yes | Reuse `tests/refraction.rs`: zero pressure/zenith, doubled-pressure scaling, decreasing altitude dependence and composition within 0.1 arcminute at 1010 hPa/10 C. |
| D4.12 | yes | F2: `fixed_object_visibility_and_day_spacing` checks equatorial half-sidereal-day visibility and consecutive-day spacing against 360/360.98564736629 with a 1e-7-day bound, plus circumpolar above/below-horizon missing crossings. |

F1 — CLOSED (previously C) — D2.8/D3.1/D3.9: `phase_angle_extreme_distance` is already enabled after the illumination fix. `nice -n 10 cargo test --offline --locked -j 2 --test sverif` exits 0: 14 passed, 0 failed, 0 ignored, 1.06 s. The maximum-equal-distance case now agrees with generated `phase_angle_extreme` (oracle 0.47079632679489652 rad) at the existing bound. Closure applies to this defect, not the entire F2 extreme-input matrix.

F2 — OPEN — B — every SKIPPED verification cell above. The verification fix added adjacent-domain/date/parallax probes, sampled-date errors, synthetic hourly-boundary/grazing/wrap tests, callback errors and fresh C/wasm replay. All original 14 Rust tests passed before strengthening the two F3 assertions. Remaining finite-extreme/output matrices, search semantics/reachability, property clauses, binding inventories, documentation and reference/assertion audits remain unresolved; no passing subset closes those entire statements. No ignored failing test belongs to F2: this is incomplete proof, not a reproduced wrong result. Recheck 2: still OPEN, grade B. The R2 rows added passing boundary, property, binding and audit tests, but each SKIPPED statement keeps a named gap (see the table); no statement was promoted to yes.

F3 — OPEN — B — D6.2/D6.7: the original partial documentation tests passed but did not prove the missing source statements or reconciled PLAN scope. This recheck strengthens `public_documentation_inventory` to check J2000 source/locator/read status and `release_inventory_matches_documentation` to reject stale later-work exclusions for implemented categories. `nice -n 10 cargo test --offline --locked -j 2 --test sverif documentation` exits 101: both fail in 0.00 s, with `F3: J2000 lacks explicit source/locator/read status` and `F3: PLAN excludes implemented eclipses`. Both tests remain ignored with explicit F3 reasons until a documentation fix. No implementation or protected documentation was changed. Recheck 2: still OPEN, grade B. SKY-SVERIF-FIX-R2-4-DOCUMENTATION is not merged at the base; `cargo test --offline --test sverif -- --ignored` still fails both tests in 0.00 s (`F3: J2000 lacks explicit source/locator/read status`, `F3: PLAN excludes implemented eclipses`), so both stay ignored.

Release inventory (declared; retained in the F3 regression, whose stale-PLAN assertion currently fails):
- Implemented spec categories: calendar, frame_inverses, frames, illumination, lunar_eclipse, moon, moon_apsides, moon_events, moon_local, parallax, phases, precession, refraction, riseset, seasons, solar_eclipse, sun, sun_events, sun_local, time.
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
| `day_of_week` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `day_of_year` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `delta_t` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `ecliptic_to_equatorial` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `equation_of_time` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `equatorial_to_ecliptic` | exposed | exposed | missing | exposed | missing | missing | missing | missing | exposed | exposed | exposed |
| `equatorial_to_galactic` | exposed | exposed | missing | exposed | missing | missing | missing | missing | exposed | exposed | exposed |
| `equatorial_to_horizontal` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `equinox_solstice` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `galactic_to_equatorial` | exposed | exposed | missing | exposed | missing | missing | missing | missing | exposed | exposed | exposed |
| `geocentric_observer` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `greenwich_apparent_sidereal_time` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `greenwich_mean_sidereal_time` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `gregorian_easter` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `horizontal_to_equatorial` | exposed | exposed | missing | exposed | missing | missing | missing | missing | exposed | exposed | exposed |
| `illuminated_fraction` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `jd_from_unix` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `julian_day` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `lunar_shadow_radii` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `mean_obliquity` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `moon_horizontal` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `moon_illumination` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `moon_position` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `moon_rise_set` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `moon_topocentric` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `next_lunar_eclipse` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `next_moon_apsis` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `next_moon_node` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `next_moon_quarter` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `next_solar_eclipse` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `next_solar_longitude` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `nutation` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `parallactic_angle` | exposed | exposed | missing | exposed | missing | missing | missing | missing | exposed | exposed | exposed |
| `phase_angle` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `precess_equatorial` | exposed | exposed | missing | exposed | missing | missing | missing | missing | exposed | exposed | exposed |
| `refraction_from_apparent` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `refraction_from_true` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `rise_transit_set` | exposed | missing | exposed | exposed | exposed | exposed | exposed | missing | exposed | missing | missing |
| `sun_horizontal` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `sun_hour_angle` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `sun_position` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `sun_rise_set` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `topocentric_equatorial` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | missing | exposed | exposed | exposed |
| `tt_from_ut1` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `twilight` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |
| `unix_from_jd` | exposed | exposed | missing | exposed | missing | missing | missing | exposed | exposed | exposed | missing |
| `ut1_from_tt` | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed | exposed |

F3 documentation row (2026-12-15, SKY-SVERIF-FIX-R3-1-DOCUMENTATION; supersedes the F3 text above, pending the next recheck): every public item, field, variant and module of `src/` now has a `Citation:` line (source or explicit no-source statement, `locator: missing; read: none.`). PLAN.md release scope lists the added categories and bindings, and its later-work paragraph no longer excludes them. Both F3 tests run without ignore; `public_documentation_inventory` now checks every public item of `src/`. No executable line of `src/` and no tolerance changed. No external source was read and no locator was added.

SVERIF: B 2026-12-07 efe41ec0235983743ccc0cd4534c7050c7941111

F2 extremes row: `tools/sverif/fresh_points.py` now writes 40-digit oracle rows (`extreme_points`) at the signed span edges J2000 ± 365250 days and their adjacent representable neighbors for mean_obliquity, nutation, both sidereal times, sun_position, moon_position, moon_illumination, tt_from_ut1, ut1_from_tt, and at latitude ±pi/2 and neighbors for geocentric_observer, the galactic conversions and angular_separation. `fresh_oracle_points` checks them (moon fields at 100 times the base bound: the parallax differs about 1e-14 at the span edge). `fresh_inputs_are_disjoint` still passes. D3 and D4 rows stay SKIPPED: the open D4.5-D4.9, D4.11 and D4.13-D4.17 clauses have no independent generator yet and are unresolved. NoConvergence from natural searches stays unreachable from public inputs; no witness was found and core code is not changed.
