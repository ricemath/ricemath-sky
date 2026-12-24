KEY_TAIL: SVERIF-FIX-R2-1-BOUNDARIES
TITLE: Finish finite boundary and property verification
SIZE: m
DEPENDS_ON: none
TEXT:
F2: finish D3.1-D3.10, D3.12-D3.15, D4.3, D4.5-D4.9, D4.11 and D4.13-D4.17. Retain passing partial coverage and F1 closure; no ignored test belongs to these gaps. Complete signed finite extremes, per-argument adjacent endpoints with oracle outputs/errors, exact/neighbor search starts, natural-search failure reachability and each outstanding property clause. Record unreachable or unspecified outcomes explicitly; do not synthesize a successful witness or repair core code.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the remaining D3 clauses, when tests/sverif.rs::finite_boundary_matrix runs, then each public argument's finite extremes and adjacent endpoints have independently generated outputs or exact named errors, with unresolved conventions recorded in the report.
2. Given search roots and model-end starts, when tests/sverif.rs::search_start_and_failure_matrix runs, then exact/neighbor semantics and reachable failures match the stated contract and unreachable variants have explicit evidence.
3. Given outstanding D4 clauses, when tests/sverif.rs::remaining_model_properties runs, then every clause has an independent property witness at predeclared bounds or remains explicitly unresolved.
4. Given new tests, when each is timed, then each finishes below five seconds, total new test time is under one minute, and no whole-board read or Petri change occurs.

KEY_TAIL: SVERIF-FIX-R2-2-BINDINGS
TITLE: Finish independent present binding verification
SIZE: m
DEPENDS_ON: none
TEXT:
F2: finish D5.1-D5.17 beyond the fresh C/wasm probes. Add fresh Go/cgo/ctypes field replay and complete signature, error, nullable-detail, callback/context/thread, raw-ABI, version/constants and loader inventories. Preserve source independence and distinguish present surfaces from unverified task status. No ignored test belongs to this finding. Explicitly record remaining tools or ownership evidence that cannot be obtained.
Files it may change: capi/tests/sverif_recheck.c, wasm/js/sverif_recheck.mjs, go/sverif_recheck_test.go, go/cgo/sverif_recheck_test.go, python/tests/test_sverif_recheck.py, tools/gate.sh, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh independent oracle tuples, when the named Go/cgo/ctypes tests run, then every declared completed operation's result fields agree at the spec bounds with exact flags, enums and integer fields.
2. Given C and wasm boundary contracts, when capi/tests/sverif_recheck.c and wasm/js/sverif_recheck.mjs run, then null details, unchanged outputs, callback state/errors, raw ABI and support helpers match their declarations.
3. Given the present binding inventories, when the named tests and report audit run, then every D5 clause has evidence or an explicit remaining limitation, and no absent or unconfirmed open-row surface is graded as a defect.
4. Given new tests, when each is timed, then each finishes below five seconds, total new test time is under one minute, and no whole-board read or Petri change occurs.

KEY_TAIL: SVERIF-FIX-R2-3-AUDIT
TITLE: Complete verification and documentation evidence audits
SIZE: m
DEPENDS_ON: none
TEXT:
F2: finish D6.1/D6.3/D6.4/D6.6 and D7.2-D7.4. Retain D1.27 as SKIPPED until an authorized local upstream source and a pinned inventory are available. Audit every public item and binding's units/ranges/scales/examples, all reference source hashes and numerical assertions, and O/X/P field-level wrong-output/error rejection. No ignored test belongs to this finding. Keep model agreement separate from physical accuracy and preserve all existing tolerances.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given public declarations and examples, when tests/sverif.rs::complete_documentation_audit runs, then every D6 audit clause has an item-level result and compiling example evidence or an explicit unresolved item.
2. Given every oracle reference, when tests/sverif.rs::reference_provenance_inventory runs, then source hashes, versions, date, precision and route independence are recorded and verified.
3. Given each numerical field and route, when tests/sverif.rs::route_assertion_audit runs, then bounds and periodicity match the spec and deliberately wrong values/error kinds fail without fixture edits.
4. Given unavailable upstream source text, when the report is updated, then D1.27 remains SKIPPED with the reason; all new tests finish below five seconds each and one minute together, with no whole-board read or Petri change.

KEY_TAIL: SVERIF-FIX-R2-4-DOCUMENTATION
TITLE: Complete honest public citations and reconcile release scope
SIZE: m
DEPENDS_ON: none
TEXT:
F3: D6.2/D6.7 remain open after partial documentation inventory tests pass. Add explicit honest source/locator/read or no-source statements for every public item, including constants; reconcile the stale PLAN later-work exclusions with implemented extensions and bindings through an owner-authorized documentation row. Turn on tests/sverif.rs::public_documentation_inventory and tests/sverif.rs::release_inventory_matches_documentation; both now fail with F3 reasons and remain ignored until these outcomes are fixed.
Files it may change: src/ documentation comments, spec/ citation metadata, PLAN.md release scope prose, docs/sverif/report.md, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public item including J2000, when tests/sverif.rs::public_documentation_inventory runs, then honest source/locator/read or explicit no-source statements are checked item by item with no invented locator.
2. Given present implemented categories and bindings, when tests/sverif.rs::release_inventory_matches_documentation runs, then PLAN release scope agrees with that inventory and contains no contradictory later-work exclusions.
3. Given the documentation diff, when tools/gate.sh runs, then it exits zero with final line GATE GREEN, no executable model or tolerance changes occur, new tests finish below five seconds each and one minute together, and no whole-board read or Petri change occurs.
