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
