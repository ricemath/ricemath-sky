KEY_TAIL: SVERIF-FIX-1-ILLUMINATION
TITLE: Preserve phase geometry for extreme finite distances
SIZE: m
DEPENDS_ON: none
TEXT:
F1: make phase_angle scale its distances before products/subtraction while preserving the specified atan2 model, argument order, and existing ordinary-range bounds. Turn on tests/sverif.rs::phase_angle_extreme_distance. May change src/illumination.rs, tests/illumination.rs, tests/sverif.rs, spec/illumination.yaml; no fixture/oracle/helper edits or new dependencies.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given maximum finite equal distances, when phase_angle runs, then the generated oracle bound passes in tests/sverif.rs::phase_angle_extreme_distance without ignore.
2. Given ordinary, tiny and unequal positive distances and invalid arguments, when tests/illumination.rs::replay_phase_angle and its edge tests run, then all original route bounds and error precedence hold.
KEY_TAIL: SVERIF-FIX-2-VERIFICATION
TITLE: Complete independent edge and binding verification
SIZE: m
DEPENDS_ON: none
TEXT:
F2: complete the report's SKIPPED boundary, property and present-binding coverage, including reachable NoConvergence witnesses and upstream comparisons when authorized sources become available. No ignored test belongs to F2. May change tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py, docs/sverif/report.md and binding test files only. Limits: tests only. Split any work exceeding forty minutes into specifically scoped dependent continuation rows; retain every unresolved statement id.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given F2 statement ids, when tests/sverif.rs and present-binding tests run, then every completed check has independent input/output/error evidence and remaining source limitations stay SKIPPED.
2. Given the new tests in tests/sverif.rs and the binding test files, when timed, then each runs below five seconds and no whole-board read or Petri change occurs.
KEY_TAIL: SVERIF-FIX-3-DOCUMENTATION
TITLE: Reconcile public documentation and release inventory
SIZE: m
DEPENDS_ON: none
TEXT:
F3: document honest source/locator/read status for public items and reconcile stale release exclusions through an owner-authorized documentation row. No ignored test belongs to F3. May change public documentation comments, spec citation metadata, PLAN.md scope prose and docs/sverif/report.md; no mathematical behavior, fixture or dependency change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given public items including J2000, when tests/sverif.rs::public_documentation_inventory audits documentation, then units/ranges and honest source/read status are explicit with no invented locator.
2. Given present extensions and binding declarations, when tests/sverif.rs::release_inventory_matches_documentation and tests/check_fn_docs.rs run, then implemented categories agree with the declared inventory and documentation checks pass.
