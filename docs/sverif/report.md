Release verification recheck 1, 2026-12-06. Grade B (F2, F3); base c196bd799d136695217ce9623664d74c07cfa6a8.
Evidence establishes sampled agreement with the stated models, not measured ephemeris accuracy. The API is f64 only; f32 checks are inapplicable. This recheck replaces the earlier, contradictory gate and ignore summaries. It changes no implementation, spec, fixture, oracle or plan.

| Statement ids | Result | Evidence and limits |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18, D1.19, D1.20 | yes | `tools/check_specs.py`: 20 specs, 50 functions, 50 implemented, all consistent; `fresh_oracle_points` compiles all specified calls. Public declarations and result fields in time/frames/sun/moon/phases modules match the adapters. |
| D1.21, D1.22, D1.23 | yes | Public result-field accesses compile in fresh adapters; constants read in `src/constants.rs`; original replay tests compile result types/enums and VERSION. |
| D1.24, D1.25, D1.26 | yes | `src/lib.rs` re-exports original operations and declares public modules. `rg -n "todo!|unimplemented!|panic!" src/` returned no matches. Spec checker reports every function implemented; no f32 signature. |
| D1.27 | SKIPPED | F2: Astronomy Engine inventory/source unavailable; no port-completeness assertion. |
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
| D5.1, D5.2, D5.3 | SKIPPED | F2: gate contains fresh independent O probes for all 50 C/wasm operations and paired Sky methods, plus callbacks. Full signature/argument-shape inventory remains incomplete; current execution result is recorded below. |
| D5.4, D5.5, D5.6, D5.7 | SKIPPED | F2: existing Go/cgo/ctypes replays remain; no fresh O replay through these surfaces or complete declared-signature audit was added by the fixes. |
| D5.8, D5.9, D5.10 | SKIPPED | F2: C probe covers each floating argument with NaN/both infinities, earliest field, reason and unchanged outputs. Null-detail, complete callback/context/thread/error-kind audit remains incomplete. |
| D5.11, D5.12 | SKIPPED | F2: Node fresh probe checks positioned errors, BAD_CALL and absent-event null/flags/NaN. Full raw-ABI, result lifetime and error reachability inventory remains incomplete. |
| D5.13, D5.14, D5.15, D5.16 | SKIPPED | F2: present binding fixture replays improve transport evidence; complete independent Go/cgo/ctypes fields, errors, loader, constants and helper inventory remains incomplete. |
| D5.17 | SKIPPED | F2: assessed C, wasm Sky/F64, pure Go, cgo and ctypes declarations named in dod.md; no defect assigned to absent/deferred APIs. No complete inventory of additional surfaces or open-row ownership was independently verified. |
| D6.1, D6.3, D6.4, D6.6 | SKIPPED | F2: `python3 -I tools/lint/check_fn_docs.py` passes (15 Rust files); examples/usage/error sections are structural evidence. A complete item-by-item binding units/range/example audit was not established; no f32 conversion is applicable. |
| D6.2 | no | F3: `src/constants.rs::J2000` and other public constants have unit descriptions but no source/locator/read statement; citations in specs do not satisfy the literal every-public-item doc requirement. |
| D6.5 | yes | PLAN explicitly says physical accuracy was not measured; src/lib.rs states short/truncated series; riseset module documents hourly-sampling/grazing limitation. |
| D6.7 | yes | F3 records stale exclusions: PLAN later-work paragraph still excludes eclipses, apsides, seasons, Python and other languages despite present specs/bindings. No completed present surface was excused by that prose. |
| D7.1 | yes | Oracle imports/math inspected; no crate/binding calls in fresh generation. `python3 -I tools/check_fixtures.py`: 3 files match MANIFEST. Original fixtures and generators unchanged. |
| D7.2 | SKIPPED | F2: manifest/header checks and fresh regeneration comparison are repeated below. Source hashes are still not recorded for every extension and fresh-reference source; versions/precision alone do not satisfy the whole statement. |
| D7.3 | SKIPPED | F2: complete pre-existing assertion inventory not established; fresh tests use common::diff/within at the route O bound. Event bounds come from original generator; integer/enum flags exact. Solar angular and distance bounds are separate; lunar fields use gen.MOON_TOL directly; no tolerance widened after a code disagreement. |
| D7.4 | SKIPPED | F2: tests/replay_guard.rs rejects wrong results/error kinds for shared helper; new fresh O covers 50 operations, but no complete X/P field-by-field mutation inventory. |
| D7.5 | yes | Focused suite: 14 passed, zero ignored, 1.06 s total. Ignore inventory and per-test timing are rechecked below; mutation coverage remains D7.4. |
| D7.6 | yes | Generator rejects seed tuple collisions; fresh_inputs_are_disjoint independently rechecks rounded f64 tuples and requires 50 operations plus F1. Every result field is replayed; f32 does not exist. |
| D7.7 | SKIPPED | Prescribed gate recheck in progress; final outcome recorded below. |
| D3.11 | yes | F2: `callback_states_and_errors` independently supplies nonfinite values in each body field, out-of-range declinations and all three explicit error variants; verifies one callback call, supplied TT, exact propagated errors and zero calls for invalid search inputs. `analytic_event_boundaries_and_transit_wrap` rejects a negative-to-positive longitude wrap as transit. |
| D4.1, D4.2 | yes | Reuse `tests/time.rs::{consecutive_days_round_trip,leap_years,scales_are_inverse}` and `tests/calendar.rs::calendar_properties`: fractional round trips, negative years, year zero, leap centuries, TT/UT1 inversion, weekday advances, ordinals and Easter bounds. |
| D4.4 | yes | Reuse `tests/frames.rs::separation_properties` for symmetry, meridian latitude difference and opposite directions. Fresh Cartesian pole/rotation sweeps were removed as overlapping coverage; D3.6 and D4.3 remain SKIPPED. |
| D4.10 | yes | Reuse `tests/refraction.rs`: zero pressure/zenith, doubled-pressure scaling, decreasing altitude dependence and composition within 0.1 arcminute at 1010 hPa/10 C. |
| D4.12 | yes | F2: `fixed_object_visibility_and_day_spacing` checks equatorial half-sidereal-day visibility and consecutive-day spacing against 360/360.98564736629 with a 1e-7-day bound, plus circumpolar above/below-horizon missing crossings. |

F1 — CLOSED (previously C) — D2.8/D3.1/D3.9: `phase_angle_extreme_distance` is already enabled after the illumination fix. `nice -n 10 cargo test --offline --locked -j 2 --test sverif` exits 0: 14 passed, 0 failed, 0 ignored, 1.06 s. The maximum-equal-distance case now agrees with generated `phase_angle_extreme` (oracle 0.47079632679489652 rad) at the existing bound. Closure applies to this defect, not the entire F2 extreme-input matrix.

F2 — OPEN — B — every SKIPPED verification cell above. The verification fix added adjacent-domain/date/parallax probes, sampled-date errors, synthetic hourly-boundary/grazing/wrap tests, callback errors and fresh C/wasm replay. All 14 Rust tests pass. Remaining finite-extreme/output matrices, search semantics/reachability, property clauses, binding inventories, documentation and reference/assertion audits remain unresolved; no passing subset closes those entire statements. No ignored failing test belongs to F2: this is incomplete proof, not a reproduced wrong result.

F3 — OPEN — B — D6.2/D6.7: `public_documentation_inventory` and `release_inventory_matches_documentation` pass, but establish only J2000 unit/TT wording, honest spec read/locator values and the declared directory/spec inventory. They do not establish every-public-item source statements or reconcile the protected PLAN. `src/constants.rs` still gives J2000 one epoch/unit sentence with no source/locator/read statement. PLAN still lists implemented eclipses, apsides, seasons, Python and other languages as later work. No ignored failing test belongs to F3; its passing partial tests are not proof of the missing documentation.

Release inventory (declared; checked by `tests/sverif.rs::release_inventory_matches_documentation`):
- Implemented spec categories: calendar, frame_inverses, frames, illumination, lunar_eclipse, moon, moon_apsides, moon_events, moon_local, parallax, phases, precession, refraction, riseset, seasons, solar_eclipse, sun, sun_events, sun_local, time.
- Binding directories present: capi, wasm, go, perl, matlab, excel, excel-xll, python.
- Stale text: PLAN's later-work paragraph contradicts this inventory; present surfaces remain in scope for verification. No remote task status is inferred from directories or code.
- Citation status: spec citations use `read: none` and missing/not-read locators. No external source text or new locator was read or invented.

Recheck commands and evidence:
- Focused Rust command above: all 14 pass, including the previously ignored F1 witness. No implementation repair was made here.
- Oracle, inventory, timing and gate rechecks: pending command completion; results will replace this line before handoff.

Grade B is the lowest open-finding grade. Follow-ups group F2 into boundary/property, binding and audit work, and retain F3 documentation work. The sole closed finding is F1; no source/tool limitation is promoted to agreement.

SVERIF: B 2026-12-06 c196bd799d136695217ce9623664d74c07cfa6a8
