# Expansion after release 0.1

Draft scope only, 2026-12-06. This document does not change PLAN.md, a task plan,
release scope, implementation, dependency policy or the Petri net.
Inputs: AGENTS.md, PLAN.md (scope, adjustments, C1–C11 and validation routes),
PROVENANCE.md, docs/sverif/dod.md (D1.27–28, D5, D6.5–7), spec/ and
src/lib.rs public exports. Candidate names below are proposed Rust names,
not an inventory of upstream functions. No numerical reference values are included.

SKIPPED: external upstream modules, adjacent-module docstrings, licence texts and
reference data. This session prohibits network access, so no download was attempted.
PROVENANCE.md records Astronomy Engine version as `any`, not a reproducible pin;
no complete upstream coverage or upstream licence audit is claimed. No external
source text, code, ephemeris or test data was read. No source was added to provenance.

## Baseline and source terms

PLAN's later list is partly stale: spec/seasons.yaml, moon_apsides.yaml,
lunar_eclipse.yaml and solar_eclipse.yaml already say implemented. Calendar,
inverse frames, precession, local Sun and local Moon also have implemented specs.
These are not proposed again. Implemented status is spec evidence, not a new
verification result. Local eclipse circumstances remain distinct from global events.
Wasm, Go, ctypes and other language surfaces already exist; the Python package and
other languages in PLAN's later list are not new mathematical candidates.
Calculators and the platform matrix are product/validation work, outside this list.

Source keys used in every candidate's source/licence column:

- **R**: repository mathematical contracts at the named spec formula/signature;
  ricemath-sky 0.1.0, `MIT OR Apache-2.0` (Cargo.toml; LICENSE-MIT read).
  New implementation from those definitions; no external code or data needed.
- **M**: Meeus, Astronomical Algorithms, `as published` in PROVENANCE;
  copyrighted book, cite only, no text copied; source text unread, locator missing.
  Edition, actual topic coverage and formula verification need a permitted reading.
- **A**: Astronomy Engine, `any` in PROVENANCE; MIT recorded there, exact revision
  and its licence/notice text unchecked. No function name inferred from memory.
  A later provenance-authorized source audit must pin a revision and check notices.
- **D**: any added coefficient table, boundary catalog, ephemeris or reference data
  needs its own source, version and terms checked by the owner before use;
  a code licence alone does not settle independent data terms. No data is approved here.

## Candidate table

Angles are radians, times Julian days with explicit scale, distances km unless
stated. `Result<T, Error>` uses existing C3 errors. Sketch types not already in the
crate are proposals, not dependencies. ASTRO-1 means this crate's catalog shelf row.
No other catalog rows are available in the permitted repository inputs: adjacent
owners below are proposed topic allocations with catalog id unresolved, not invented ids.

Size is a count of medium rows, each at most 40 minutes of implementation writing
plus separate tests. `B` adds 6–7 medium rows per candidate: C ABI/header/errors (1),
wasm ABI/JS/types (1), pure Go (1), Go cgo (1), ctypes (1), and pyo3 (1–2, only if
owner chooses that surface; absent in the baseline inventory). Without pyo3 B is 5.
These rows include field/error/fixture parity and docs; additional present surfaces
(Perl, MATLAB and Excel) add one medium row each if included in the done bar.
Core counts include spec, independent oracle and generated fixtures, split into
separate authorized rows because ordinary function rows cannot edit tools/fixtures.
A larger estimate is a sequence of such rows, never one oversized task.

| Id / kind | Name and Rust signature sketch | User reason and its source | Source / licence | Oracle route | Size (medium rows) | Needs / owner |
|---|---|---|---|---|---|---|
| C1 Convenience | `local_apparent_sidereal_time(jd_ut1: f64, delta_t: f64, longitude: f64) -> Result<f64, Error>` | A telescope caller has UT1 and east longitude rather than GAST; spec/sun_local.yaml formula repeats this composition. | R: time, frames, sun_local | O: 40-digit GAST plus longitude; X: numpy rotation; P: longitude periodicity | 2 + B | No new tool/dependency; ASTRO-1; draft below. |
| C2 Convenience | `sun_topocentric(jd_ut1: f64, delta_t: f64, latitude: f64, longitude: f64, height_m: f64) -> Result<Equatorial, Error>` | An observer needs the Sun corrected for parallax just as for the Moon; source: spec/moon_local.yaml and parallax.yaml. | R: sun, parallax, moon_local | O: independent observer subtraction; X: numpy vectors; P: height/longitude checks | 2 + B | No new tool/dependency; ASTRO-1; draft below. |
| C3 Convenience | `illuminated_fraction_from_elongation(elongation: f64, sun_distance_km: f64, moon_distance_km: f64) -> Result<f64, Error>` | A caller with measured elongation and distances avoids a manual two-call chain; source: spec/illumination.yaml signatures. | R: illumination | O: phase geometry at 40 digits; X: numpy vector half-angle; P: fraction bounds | 2 + B | No new tool/dependency; ASTRO-1; draft below. |
| C4 Convenience | `sun_rise_set_at_altitude(jd_ut1_start: f64, delta_t: f64, latitude: f64, longitude: f64, altitude: f64) -> Result<DayEvents, Error>` | A caller can request a photographic solar altitude beyond three twilight presets; source: spec/sun_events.yaml and riseset.yaml. | R: sun_events, riseset | O: hourly brackets plus Illinois; X: numpy solar roots; P: preset equivalence | 2 + B | No new tool/dependency; keeps C8; ASTRO-1; draft below. |
| C5 Convenience | `sun_positions_into(jd_tt: &[f64], output: &mut [SunPosition]) -> Result<(), Error>` | Plotting an annual solar curve can reuse caller storage; frequent-use inference from sun_position's date input, spec/sun.yaml. | R: sun | O: generated date grid; X: existing solar mirror; P: scalar/batch equality | 2 + B (bindings 7–9 if array ABI is new) | Decide equal lengths, first error and partial writes; no allocation; ASTRO-1. |
| C6 Convenience | `next_moon_quarter_of(jd_tt: f64, quarter: Quarter) -> Result<MoonQuarter, Error>` | A full-Moon observer can select a quarter without iterating unrelated quarters; source: spec/phases.yaml next_moon_quarter. | R: phases | O: selected longitude root; X: numpy mirror; P: quarter order and strict next | 2 + B | Bound search to four existing quarter searches; handle date end; ASTRO-1. |
| S1 Sibling | `planet_position(body: Planet, jd_tt: f64) -> Result<PlanetPosition, Error>` | Planet observers need the bodies absent from PLAN's later list of VSOP87 work. | A/M + D: coefficient terms unverified | O: selected series in mpmath; X: independently checked A values after pin; P: orbit geometry | 8–16 + B | PLAN reason: intentionally small Sun/Moon scope and no downloaded source; still holds. Research truncation, accuracy and coefficient terms; ASTRO-1. |
| S2 Sibling | `sun_position_precise(jd_tt: f64) -> Result<SunPosition, Error>` | Timing users may need more than the short solar series; source: PLAN's higher-accuracy solar exclusion. | A/M + D: series coefficients | O: chosen high-accuracy series; X: pinned independent comparison; P: continuity | 4–8 + B | PLAN reason: small model, external source unavailable; still holds. Select model and measured error budget; preserve existing model; ASTRO-1. |
| S3 Sibling | `moon_position_precise(jd_tt: f64) -> Result<MoonPosition, Error>` | Occultation users need a lunar model beyond the truncated series; source: PLAN's full lunar theory exclusion. | A/M + D: lunar coefficients | O: chosen theory; X: separately sourced ephemeris; P: coordinate geometry | 12–24 + B | PLAN reason: short-series scope and source/data absence; still holds. Research theory, terms and feasible no-allocation tables; ASTRO-1. |
| S4 Sibling | `rise_set_with_refraction<F, R>(jd_ut1_start: f64, delta_t: f64, latitude: f64, longitude: f64, body: F, refraction: R) -> Result<DayEvents, Error>`; F: TT to BodyState result, R: true altitude to correction result | An observer needs local atmospheric corrections; source: PLAN's caller refraction exclusion. | R: riseset, refraction; M for a new physical model | O: independent corrected altitude roots; X: synthetic analytic atmosphere; P: zero-correction reduction | 3–5 + B (callbacks add 2–4) | PLAN reason: fixed altitude/hourly scope; still holds for varying corrections. Define callback domains/errors and C callback bridge; preserve C8; ASTRO-1. |
| S5 Sibling | `next_local_solar_eclipse(jd_tt: f64, latitude: f64, longitude: f64, height_m: f64) -> Result<LocalSolarEclipse, Error>` | A global shadow-axis event does not tell an observer contact times; source: spec/solar_eclipse.yaml versus catalog ASTRO-1 local eclipses. | R: eclipse, parallax; A/M + D if new references | O: topocentric disk contacts; X: pinned independent local results; P: contact order | 6–10 + B | PLAN eclipse exclusion partly obsolete: global specs exist, local geometry remains absent. Define TT/UT1, rotation, contacts, grazing and physical accuracy; ASTRO-1. |
| S6 Sibling | `next_planet_transit(body: InnerPlanet, jd_tt: f64) -> Result<PlanetTransit, Error>` | Observers need Mercury/Venus solar-disk contact predictions; source: PLAN's transits exclusion and ASTRO-1 catalog scope. | A/M + D: planetary model/reference terms | O: disk separation roots; X: pinned independent events; P: contact order | 5–9 after S1 + B | PLAN reason: no planets, small scope; still holds. Needs S1 and angular radii/light-time policy; ASTRO-1. |
| S7 Sibling | `constellation_at(right_ascension: f64, declination: f64, jd_tt: f64) -> Result<Constellation, Error>` | A sky chart needs a label for a direction; source: PLAN's constellation-lookup exclusion. | A/M + D: boundary catalog separately cleared | O: exact boundary decisions; X: independently licensed catalog lookup; P: epoch consistency | 4–7 + B | PLAN reason: small scope and no source/data; still holds. Clear data terms, epoch and boundary tie rules; ASTRO-1. |
| A1 Adjacent | `state_to_orbital_elements(position_km: [f64; 3], velocity_km_s: [f64; 3], mu_km3_s2: f64) -> Result<OrbitalElements, Error>` | Spacecraft callers need orbital interpretation after obtaining positions; topic inference from astronomy/astrodynamics catalog title in PLAN. | M topic coverage unverified; new mechanics source needs prior provenance approval | O: high-precision invariants; X: numpy vector method; P: state round trip | 4–6 + B in owning crate | Proposed astrodynamics catalog crate, id unresolved, not ASTRO-1. Needs owner allocation, units, singular orbit policy and source research; no new dependency authorized. |
| A2 Adjacent | `barycentric_velocity_correction(jd_tt: f64, right_ascension: f64, declination: f64, latitude: f64, longitude: f64, height_m: f64) -> Result<f64, Error>` | Spectroscopy needs observer velocity along a sightline after coordinate conversion; frequent-use inference from spec/precession.yaml and parallax.yaml. | A topic coverage unverified + D; new time/relativity sources require provenance approval | O: velocity dot product and stated corrections; X: independent ephemeris; P: opposite sightlines | 8–14 + B in owning crate | Proposed precision-astrometry/spectroscopy catalog crate, id unresolved, not ASTRO-1. Needs model/time/relativity research and data terms; no file download authorized. |

## Drafts and execution boundary

The four drafts use the existing spec field set and `status: proposed`; they are
outside spec/ so they cannot be mistaken for shipped functions. Paths under `test`
and `fixture` in them are future targets, not new fixture files or current coverage.
Each draft has two observable Given/When/Then checks naming a future Rust test.
All tests must run under one minute each. No board read or service action is needed.

For each selected function, split work into an oracle/fixture row authorized to
change tools and generated data, a function/spec/test row with its own module file,
and the binding rows above. The two core rows include these activities; root-export
and shared-file changes require an explicitly scoped integration row if needed.
Do not add dependencies, edit shared modules outside a row's authorization, change
C8 searches, weaken tolerances or alter an existing task plan. Continue independently
only after a new work packet supplies the allowed file set and fixed acceptance tests.
Existing lint tools suffice for C1–C6; none of this document installs tools.
Source-heavy estimates are provisional: research is a separate medium row before
implementation is planned. New sources must first pass AGENTS' provenance rule.
No physical accuracy improvement follows from merely composing existing functions.

The session also mandates a worker-notes record under docs/worker-notes/.
That record is the sole exception to the docs/sverif/-only diff criterion;
no implementation, fixture or tool changes are part of this row.

## Ranked candidates and decisions before starting

1. **C1 local_apparent_sidereal_time** — [draft](proposed/local_apparent_sidereal_time.yaml); approve a new module/integration scope and the inherited pole-independent angle bound.
2. **C2 sun_topocentric** — [draft](proposed/sun_topocentric.yaml); approve solar parallax composition and propagated angular bounds, retaining the short solar model.
3. **C3 illuminated_fraction_from_elongation** — [draft](proposed/illuminated_fraction_from_elongation.yaml); approve degenerate-geometry policy and dimensionless bound before oracle generation.
4. **C4 sun_rise_set_at_altitude** — [draft](proposed/sun_rise_set_at_altitude.yaml); approve geometric center altitude semantics and C8's hourly limitations.
5. **C6 next_moon_quarter_of** — decide strict-next semantics and range handling for repeated searches.
6. **C5 sun_positions_into** — decide array ABI, first-error handling and partial-write contract.
7. **S4 rise_set_with_refraction** — decide callback and model domains, binding support and constant-correction reduction.
8. **S2 sun_position_precise** — select/clear a model, pin sources and set an independently measured accuracy target.
9. **S5 next_local_solar_eclipse** — decide whether current truncated models suffice, time-scale policy and contact definitions.
10. **S7 constellation_at** — clear catalog data terms and settle epoch and boundary inclusion rules.
11. **S1 planet_position** — choose planets, series/truncation, source pin and reference data terms.
12. **S6 next_planet_transit** — complete S1 and settle radii, light time and contact precision.
13. **S3 moon_position_precise** — clear theory/tables and decide the accuracy/size tradeoff.
14. **A1 state_to_orbital_elements** — assign the owning catalog row and approve sources and singular-state conventions.
15. **A2 barycentric_velocity_correction** — assign the owning catalog row and approve ephemeris/time/relativity scope and data terms.
