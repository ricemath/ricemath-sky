Implement the C API positions and frames fixture replay in capi/tests/replay.rs.
Read the repository plan and API contracts before writing the test.
Compare core results, C outputs, error codes, and error details for all 23 functions.
Verify the deliberate refraction mutation, restore it, then run the project gate.
- 2026-12-02T11:09:15Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-d662e32c13834c26bf62b9da3c3bbd9b.md.
Read the API exports, fixture header, helpers, and lint configuration; wrote the independent field snapshots and the 23-function replay table. Next compile and exercise the mutation.
The first compile exposed a table-generation parsing error in documentation containing commas; corrected the parser and macro match guard. Running the focused replay and workspace clippy next.
Mutation verified: routing apparent refraction to true refraction failed with 42 differing rows naming refraction_from_apparent; restored capi/src/lib.rs exactly. Refactoring the test dispatch to meet complexity and helper lint limits without exceptions.
Replay still passes after dispatch refactoring (2800 rows, 202 errors, 0.230323 s). Moved helpers into the test module and removed repeated macro assertions to satisfy the remaining lint checks.
Workspace clippy now passes with warnings denied and no new lint exceptions; replay.rs is 377 lines. The full gate has passed fixture integrity, specs, documentation, formatting, Rust lint, and lint self-tests; continuing through C and runtime checks.
The gate has passed C, JavaScript, Python, and shell lint and is building the workspace tests. git diff --check passes; the replay and required notes total 387 lines.
The full workspace suite passed, including the final replay test in 0.21 s; the validation report matches. The gate is running the no_std host suite and final documentation/C checks.
No failures so far; waiting for the no_std build to finish. The required mutation result and exact replay counts are recorded above for the launcher commit summary.
The no_std host suite and documentation passed. The gate is now building the microcontroller target, followed by generated-header verification and C smoke/static-library checks.
Complete: tools/gate.sh exited 0 with final line GATE GREEN, including 131 C smoke checks and both microcontroller builds. Replay covers all 23 functions, 2800 rows / 202 error rows in 0.21 s; the deliberate refraction mutation failed on 42 rows and was restored. No fixture or production-code changes remain.
