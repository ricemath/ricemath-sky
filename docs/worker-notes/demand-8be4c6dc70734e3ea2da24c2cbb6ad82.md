Implement the Ada fixture reader, float helpers, and replay comparisons.
Read the repository plan and existing Ada and Go helpers first.
Write failing tests before implementation; keep fixtures unchanged.
Use Ada elementary functions and fixture tolerances, then run the gate.
- 2026-12-15T02:58:05Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: ada/tests/src/support_tests.adb, ada/tests/src/support_tests.ads, ada/tests/src/test_suite.adb, docs/worker-notes/demand-8be4c6dc70734e3ea2da24c2cbb6ad82.md.
The new AUnit tests fail because reader and math units do not exist. The baseline also has a long constant line; the gate has no Ada step. Implementing TSV support and tolerance replay next.
Added the generic Ada math wrappers and tagged fixture numbers. The reader preserves empty fields and line numbers; the replay checks oracle, route X, errors and absent events. Resolving strict compiler diagnostics next.
The four new AUnit cases pass, including replay rejection over all 3484 rows. The existing version test requires the Ada working directory; adjusting the new fixture paths to match it. The full gate is running.
All 12 Ada tests pass from ada/. Added native compiler FMA intrinsics for single rounding, plus both float widths and signed-zero cases. Adding a direct elementary-function replay against the shared Go illumination inputs and row tolerances.
All 14 AUnit tests pass in 2.46 seconds with strict warning and style flags. The harness now exits nonzero for failed tests. The fixture math test meets row tolerances; the main project gate continues through its existing checks.
All 15 AUnit tests pass in 2.48 seconds. Added finite out-of-bound rejection, periodic-equivalent acceptance, and wrong error-field rejection over the real fixture rows. Changes remain below 800 lines; waiting for the full gate to finish.
The first gate stopped at npm pack because the default npm cache is read-only. Rerunning the same gate with npm_config_cache under target/ and npm_config_offline=true; no repository gate edits are needed.
- 2026-12-15T03:05:43Z launcher: no commit for 60 s; 609 s elapsed. Files changed so far: ada/src/ricemath_sky-math.adb, ada/src/ricemath_sky-math.ads, ada/src/ricemath_sky-types.ads, ada/tests/src/fixtures.adb, ada/tests/src/fixtures.ads, ada/tests/src/support_tests.adb, ada/tests/src/support_tests.ads, ada/tests/src/test_main.adb, ada/tests/src/test_suite.adb, docs/worker-notes/demand-8be4c6dc70734e3ea2da24c2cbb6ad82.md.
The offline gate rerun is still active with a writable npm cache. The Ada implementation and its 15 passing tests are complete; no further code changes are planned.
The offline gate rerun is still active with a writable npm cache. The Ada implementation and its 15 passing tests are complete; no further code changes are planned.
The writable npm cache fixed the Node checks. Go staticcheck then hit its read-only default cache. Rerunning the full gate with XDG, staticcheck and golangci-lint caches also under target/.
The full gate is active with writable offline caches. Ada code and tests remain complete; waiting for the gate result.
The full gate is active with writable offline caches. Ada code and tests remain complete; waiting for the gate result.
The full gate is active with writable offline caches. Ada code and tests remain complete; waiting for the gate result.
The full gate is active with writable offline caches. Ada code and tests remain complete; waiting for the gate result.
The full gate is active with writable offline caches. Ada code and tests remain complete; waiting for the gate result.
Go lint, race tests, benchmarks and cross builds passed. The gate then failed because the launcher Git shim returned a non-archive for git archive. The system Git produces a valid read-only archive; rerunning with that archive command and the writable caches.
The gate rerun remains active with writable caches and a valid system Git archive. No implementation changes are pending.
The gate rerun remains active with writable caches and a valid system Git archive. No implementation changes are pending.
The gate rerun remains active with writable caches and a valid system Git archive. No implementation changes are pending.
The gate rerun remains active with writable caches and a valid system Git archive. No implementation changes are pending.
The gate rerun remains active with writable caches and a valid system Git archive. No implementation changes are pending.
The gate rerun remains active with writable caches and a valid system Git archive. No implementation changes are pending.
The gate rerun remains active with writable caches and a valid system Git archive. No implementation changes are pending.
The gate passed through Excel and XLL lint, then Wine could not create its runtime directory under read-only /run/user/1000. Testing the final Wine harness with XDG_RUNTIME_DIR under target/ before the final full gate rerun.
Final: Ada reader, math helpers and tolerance replay are complete; all 15 AUnit tests pass in under 3 seconds. The gate passed through XLL build/lint but cannot run its final Wine harness: Wine insists on writing under read-only /run/user/1000 even with runtime and temporary directory overrides. GATE GREEN was not reached. No fixtures or gate source were changed.
