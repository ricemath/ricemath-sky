KEY_TAIL: SVERIF-FIX-R4-1-BOUNDARIES
TITLE: Complete signed-extreme and property witnesses
SIZE: m
DEPENDS_ON: none
TEXT:
F2: D3.1-D3.10, D3.12-D3.15, D4.3, D4.5-D4.9, D4.11 and D4.13-D4.17 stay SKIPPED at recheck 3. finite_boundary_matrix, search_start_and_failure_matrix and remaining_model_properties pass but no complete per-argument oracle matrix exists, and the D4 clauses lack an independent generator. No ignored test belongs to this finding. NoConvergence has no reachable public witness; record it as unresolved.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public argument not yet covered, when tests/sverif.rs::finite_boundary_matrix runs, then its signed finite extremes and adjacent endpoints agree with generated oracle outputs or give the documented error.
2. Given the open D4 clauses, when tests/sverif.rs::remaining_model_properties runs, then each clause has an independent witness at a predeclared bound or is recorded as unresolved in the report.
3. Given the regenerated fresh points, when tests/sverif.rs::fresh_inputs_are_disjoint runs, then all tuples stay disjoint from the fixtures.
4. Given the new tests, when each is timed, then each finishes in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R4-2-BINDINGS
TITLE: Complete binding signature and loader inventories
SIZE: m
DEPENDS_ON: none
TEXT:
F2: D5.1-D5.17 stay SKIPPED at recheck 3 because SKY-SVERIF-FIX-R3-3-BINDINGS was not merged. Missing: a declared argument-order and units inventory for every surface, the D5.7 per-function crosswalk, an isolated ctypes loader failure, and NoConvergence error mapping evidence. No ignored test belongs to this finding.
Files it may change: capi/tests/sverif_recheck.c, wasm/js/sverif_recheck.mjs, go/sverif_recheck_test.go, go/cgo/sverif_recheck_test.go, python/tests/test_sverif_recheck.py, tools/gate.sh, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every declared operation of each present binding, when the named recheck tests run, then argument names, order, result shapes and units match the declarations one by one.
2. Given the D1 function list, when the report crosswalk is read, then each function has exposed, missing or deferred status for each present binding.
3. Given a library path that does not exist, when python/tests/test_sverif_recheck.py runs, then loading raises LibraryNotFoundError.
4. Given the new tests, when each is timed, then each finishes in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R4-3-AUDIT
TITLE: Complete binding documentation and reference audits
SIZE: m
DEPENDS_ON: none
TEXT:
F2: D6.1, D6.3, D6.4, D6.6 and D7.2-D7.4 stay SKIPPED at recheck 3; D1.27 stays SKIPPED until an authorized local upstream source and a pinned inventory exist. Extend complete_documentation_audit, reference_provenance_inventory and route_assertion_audit to binding units, ranges and examples, generator source hashes, the full pre-existing assertion inventory, and X/P field mutation rejection. No ignored test belongs to this finding. Keep all tolerances.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding's public declarations, when tests/sverif.rs::complete_documentation_audit runs, then units, ranges and examples are checked item by item or listed as unresolved.
2. Given each reference generator, when tests/sverif.rs::reference_provenance_inventory runs, then its source hash, version, date and precision are recorded and verified.
3. Given each X and P route field, when tests/sverif.rs::route_assertion_audit runs, then a deliberately wrong value or error kind fails without a fixture edit.
4. Given the new tests, when each is timed, then each finishes in under 5 seconds.

## Repair evidence and remaining limits

This ledger supplements the three historical work packets above; it does not change
their plans or assign a grade. Evidence below is from this checkout. A passing
inventory is not a proof of numerical correctness or of every item in a D statement.

- F1 repaired: the original maximum-distance witness remains enabled. A further
  D3.9 defect was reproduced and repaired here: near-equal distances at conjunction
  lost the denominator, and separately rounded scaled distances lost their difference.
  `tests/sverif.rs::phase_angle_near_equal_distances` and
  `go/sverif_recheck_test.go::TestSverifPhaseAngleNearEqualDistances` failed before
  the repair. Both now pass; `conjunction_oracle_points` checks 77 disjoint
  80-digit direct-triangle references at the unchanged 1e-14 rad bound.
- F3 repaired on the base: `public_documentation_inventory` and
  `release_inventory_matches_documentation` pass without ignore. No ignore remains
  in `tests/sverif.rs`. These tests establish explicit citation status and release
  inventory, not that an external source was read.
- F2 is partly repaired. The entries below distinguish proof added or confirmed
  from work that remains. No blanket closure of F2 is claimed.

| Historical statement | Evidence or reason closure remains unavailable |
|---|---|
| `D1.27` | Cannot establish upstream port completeness in this repository: PLAN explicitly defines a new implementation of stated series, not a port, and no pinned authorized upstream source/data inventory is present. Offline operation precludes obtaining one. Sampled same-model oracle agreement is not an external ephemeris comparison. |
| `D3.1`, `D3.9` | Repaired the reproduced conjunction cancellation and adjacent-distance scaling defects. `phase_angle_near_equal_distances` and `conjunction_oracle_points` pass for tiny, ordinary and maximum distances. `finite_boundary_matrix` and `fresh_oracle_points` cover other sampled finite endpoints. The complete per-argument extreme matrix remains unfinished; these samples do not prove it. |
| `D3.2`, `D3.4`, `D3.5` | `adjacent_domain_endpoints`, `adjacent_dates_and_scales`, `search_sample_range_errors`, `finite_boundary_matrix` and `search_start_and_failure_matrix` pass. The fresh oracle includes delta-T join neighbors. Remaining work: enumerate every dated operation and every converted/sample-date endpoint with both delta-T signs; current tests are a subset. |
| `D3.3`, `D3.6` | `finite_boundary_matrix`, `boundary_scales_and_frames` (through that test), and `remaining_model_properties` cover calendar limits, poles and inverse transforms. Remaining work: independent vector witnesses for every listed singularity and its adjacent representable inputs. |
| `D3.7`, `D3.8` | `adjacent_parallax_endpoints`, `adjacent_domain_endpoints`, `fresh_oracle_points` and `independent_geometry_properties` pass. Remaining work: the full combined height/distance and refraction pressure/temperature/clipping extreme matrix, rather than single-coordinate probes. |
| `D3.10` | `analytic_event_boundaries_and_transit_wrap` and `fixed_object_visibility_and_day_spacing` pass. Hourly sampling intentionally misses two crossings within one hour (PLAN C8); closure must retain that limitation. Remaining work: adjacent representable start/day-end roots for every stated convention. |
| `D3.12`, `D3.13` | `search_start_and_failure_matrix` and `search_sample_range_errors` pass. Exact-root/one-ulp neighbor coverage for all searches remains unfinished. No natural-search NoConvergence witness has been found; this is not a proof of unreachability. The callback witness proves error propagation only. Forcing an internal exhaustion branch would require a dedicated isolated harness; changing search limits to manufacture failure would change the model. |
| `D3.14`, `D3.15` | `invalid_arguments_preserve_precedence`, `callback_states_and_errors` and C `sverif_recheck.c` pass. Remaining work: finite multi-invalid-input precedence/reason checks for every argument and signed integer/selector extremes on every binding. |
| `D4.3` | `remaining_model_properties` and the existing inverse-frame/precession tests cover sampled round trips. Remaining work: independent polar unit-vector checks of all fields, including precession there/back and same-epoch identity. An angle near a pole must not be compared with an unconditioned longitude bound. |
| `D4.5`, `D4.6` | Added `independent_geometry_properties`: fresh meridian grids, secular sidereal-rate checks, obliquity trend, nonsingular parallactic angles and the specified galactic pole. Bounds and their geometric/roundoff reasons are beside the assertions. |
| `D4.7`, `D4.8` | Existing Sun/Moon property tests and `fresh_oracle_points` pass. Remaining work: extend physical-property grids to model endpoints and independently justify the regime of the approximate physical intervals. Agreement with the same truncated series alone does not validate real ephemeris accuracy over the model span. |
| `D4.9` | Added `independent_geometry_properties`: ellipsoid residual, far-body convergence and equatorial horizon depression use analytic geometry. Earth-radius/distance and rounding terms explain the bounds. These properties require no external ephemeris. |
| `D4.11` | `independent_geometry_properties`, `remaining_model_properties` and the illumination tests cover boundedness, monotonicity, endpoints, quadrature, the distant-Sun limit and limb symmetry. The new direct-triangle oracle also rejects a deliberately displaced phase result. |
| `D4.13`, `D4.14`, `D4.15`, `D4.16`, `D4.17` | Existing event, phase, local-place, seasons, apsides and eclipse property tests remain the evidence, together with fresh route O field replay. Remaining work: fresh independent witnesses for complete sequences, local geometry, classification and interval clauses. The new geometry checks do not substitute for these witnesses. |
| `D5.1` | C `sverif_recheck.c` passes its compiler-checked signatures, header argument order, unit convention and boundary probes. The earlier claim that this inventory had not merged is stale. Its 53-declaration inventory is not a complete audit of every later API addition. |
| `D5.2`, `D5.3` | `node wasm/js/sverif_recheck.mjs target/wasm32-unknown-unknown/release/ricemath_sky_wasm.wasm` checks numeric/object declarations, order, shape, units, crosswalk and error mapping. Remaining work: raw ABI lifetime/error reachability beyond the inventory. |
| `D5.4`, `D5.5`, `D5.6` | Go `TestSverifDeclaredSignaturesPureGo`, cgo `TestSverifDeclaredSignaturesCgo` and ctypes `test_every_declared_operation_matches_names_order_and_shapes` pass. They check names/order/types/shapes and shared units. Extra surfaces introduced after the original inventory still require a refreshed audit. |
| `D5.7` | Repaired stale missing-crosswalk statement: the report already contains `D5.7 crosswalk`; ctypes and wasm recheck tests check it against declarations. The crosswalk labels absence as missing, without inventing task ownership or deferred status. Later language surfaces remain outside that historical table. |
| `D5.8`, `D5.9`, `D5.10` | C recheck passes null detail/output, unchanged output, callback context/error, enum and error-kind probes. Remaining work: complete thread/context/error precedence inventory for all C declarations. |
| `D5.11`, `D5.12` | wasm recheck checks NoConvergence mapping. Remaining work: every raw ABI output lifetime and error reachability case. Mapping a synthetic status does not prove that a natural search reaches it. |
| `D5.13`, `D5.14`, `D5.15`, `D5.16` | Repaired stale missing-loader/mapping statements: ctypes `test_missing_library_path_raises_library_not_found` and `test_no_convergence_status_maps_to_its_class`, and cgo `TestSverifNoConvergenceMappingCgo` pass. Error and absent-event tests pass. Remaining work: complete binding callback/thread inventories; no natural-search NoConvergence reachability claim is made. |
| `D5.17` | The historical crosswalk records exposed/missing status for its listed surfaces. Cannot determine remote task ownership here: service/REST access is forbidden. Do not infer deferred work from a missing declaration. Additional present language directories require their own declaration inventories. |
| `D6.1`, `D6.3`, `D6.4`, `D6.6` | `complete_documentation_audit` passes and its itemized unresolved unit/range/example lists remain in the report. This structural audit cannot certify semantic correctness. Completing those documentation items through each binding's generator and testing each example remains unfinished. |
| `D7.2` | `reference_provenance_inventory` passes source hashes, manifest resolution and recorded fresh-reference metadata. New conjunction references also embed and check their generator SHA256 and 80-digit precision. Remaining work: item-by-item extension fixture metadata audit; recorded hashes alone do not prove independent external astronomy accuracy. |
| `D7.3` | Existing fixture bounds are unchanged; the new oracle uses C9's 1e-14 rad bound. The assertion-count inventory passes. Remaining work: semantic comparison of every existing assertion with its spec, including conditioned and residual-dependent bounds. Counts or smallest exponent alone cannot prove this. |
| `D7.4` | `route_assertion_audit` rejects wrong O/X fixture fields and selected P fields/error kinds; the new conjunction test rejects a displaced phase value. Remaining work: route P mutation coverage for inline predicates outside the frame round trips. A generic numeric inequality is not a substitute for executing those actual predicates. |

Focused commands and outcomes are recorded in the report's repair evidence section.
The remaining work above is not repaired by documentation alone. The three R4
packets remain useful continuation boundaries; none is declared complete here.

Post-check generator repair: the three FURB109 findings in
`tools/sverif/conjunction_points.py` are repaired by using tuples for fixed loop
inputs. `refurb tools/sverif/conjunction_points.py` and
`ruff check tools/sverif/conjunction_points.py` pass. Regenerating with
`python3 -I tools/sverif/conjunction_points.py` updates only the source hash;
all 77 reference rows and their bounds are unchanged.
