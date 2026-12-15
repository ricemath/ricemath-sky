Read the plan and existing Ada ports before changing code.
Port the Moon and Sun functions within the row's size and file limits.
Write failing Ada tests first, then run focused checks and the project gate.
Record any scope left for a continuation if the row limit prevents completion.
The merged port contains all target packages; its body replay applies f64 tolerances to Float. Run the existing AUnit suite, then separate f32 bounds and verify error propagation.
Added converted-TT boundary regression checks before changing implementation. Existing body tests also need representable-input f32 replay and property bounds; f64 stays strict.
Baseline: all f64 body rows pass; Float fails 5100 rows and strict event ordering. Earlier Float time replay fails at delta_t line 404; fixed-body replay has no representable success row. Keep oracle files unchanged.
Separated f32 body replay (exact inputs, 2% scaled relative bound) from strict f64. Added representable f32 lunar event properties, corrected predecessor replay assertions, and rebuilt the AUnit suite.
The first edited build found Exact was private to the earlier test body. Added a local exact-input helper and moved build output to /tmp. The full project gate is running.
Restored tracked build artifacts to their starting revision. New builds use /tmp only. The gate has passed its initial lints and is running the Rust tests; Ada rebuild is in progress.
Added exact replay counts so input filtering cannot silently remove coverage: f32 checks 144 main, 101 solar-local and 4344 lunar-local rows. Lunar events have no exact-input success fixtures, so representable-input properties cover f32 event values.
The edited AUnit run passes time replay and lunar event properties. Two failures remain: fixed-body fixtures contain no fully exact f32 rows, and one f32 body row exceeds its new bound. Inspect those rows before changing the bound or implementation.
The f32 mismatch is a one-second TT shift that rounds to zero at the model boundary. Restrict those f32 boundary replays to representable shifts; the new one-day shift tests cover the error. Corrected exact-input counts after normalizing lunar-local column names.
Added the Rust solar meridian cases at both poles and model endpoints, including a large finite longitude. Final exact f32 replay counts are 144 main, 100 solar-local and 38 lunar-local rows; all 5228 f64 body rows remain strict.
Restored artifact bytes with a Git archive after the command output limiter truncated git-show copies. No generated artifacts should be part of the change. Waiting for the final AUnit rebuild and project gate.
All 72 AUnit tests pass in 3.87 seconds. Strict f64 replay covers 5228 target rows; f32 covers eligible inputs plus event properties and representable TT errors. The project gate has passed Rust, C smoke and documentation checks and continues.
The gate stopped at npm pack because the home npm cache is read-only. Rerun with npm_config_cache and GOCACHE under /tmp; do not change project settings for an environment issue.
The final AUnit run is green and the gate rerun uses temporary caches. Continue waiting for the remaining language checks; leave source and fixtures unchanged.
The temporary-cache gate rerun passed initial lints and entered the Rust checks. The change remains limited to three Ada test bodies and this work record; no library or fixture correction was needed.
The gate rerun reached the no_std Rust test pass. AUnit remains green at 72 tests in 3.87 seconds. Continue through the gate without source changes.
The cache-adjusted gate passed wasm and reached Go lint, where staticcheck tried another read-only home cache. Redirect XDG_CACHE_HOME, STATICCHECK_CACHE and GOLANGCI_LINT_CACHE to /tmp and rerun the full gate.
Final review kept f64 pass ordering strictly identical to Rust and strengthened the large-longitude check to require a finite wrapped angle. Rebuild AUnit for these assertion changes while the final gate rerun continues.
The final gate uses temporary caches for all known analyzers. Await the gate and final assertion-only AUnit rebuild; no further implementation changes are planned.
Final AUnit verification passes all 72 tests in 2.79 seconds with strict f64 event ordering and large-longitude range checks. The full gate rerun continues with temporary caches.
The gate passed wasm and Go lint with the temporary analyzer caches and reached Go race tests. The two read-only-cache failures are resolved without repository configuration changes.
Go race-test compilation is still in progress; the gate reports no new failure. Ada validation is complete. Keep waiting for the required full-gate result.
The gate passed Go race tests and cross builds and reached the standalone Go-module check. No code changes are needed while the remaining binding checks run.
The gate completed Go checks and moved to Python wheel and extension validation. Ada tests still pass; fixture and library sources remain unchanged.
The gate passed Python and Perl checks and reached MATLAB gateway lint. Waiting for the final MATLAB and Excel binding checks; no failures reported.
MATLAB compilation and Octave tests passed. The gate has reached Excel metadata and TypeScript checks; continue to its final status.
Excel checks passed and the gate reached the final XLL stages. Ada verification is complete, and no implementation or fixture edits remain.
All checks reached the final XLL Wine harness, which failed to create a runtime directory under read-only /run/user/1000. Set XDG_RUNTIME_DIR to a private /tmp directory, verify Wine directly, then rerun the gate with that environment.
Final result: all 72 AUnit tests pass in 2.79 seconds; git diff --check passes; only Ada test bodies and this note changed. The full gate passed every stage before the final XLL Wine harness, which cannot create /run/user/1000/wine on this read-only machine. Temporary runtime environment overrides did not change Wine's path. No source work remains; the factory must rerun the XLL Wine harness and full gate with a writable Wine runtime directory. GATE GREEN was not reached here.
