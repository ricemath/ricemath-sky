Implement the nine time, Moon and Sun C exports within the named binding files.
Write failing unit tests first, then preserve core result bits and error details.
Extend generated header, C smoke tests, fixture replay and API table.
Run focused C API checks and the declared project gate; leave git writes to the launcher.
Verified nine core signatures; graph index has no symbols, so used direct repository reads. Writing boundary tests before exports.
Nine new boundary tests passed after their missing-symbol failure. Header generation supports all argument forms without changes. Added generated-data replay; correcting a tab escape before running it.
Replay exposed converted-TT errors whose core field has no C input position; fixed replay expectation to retain unpositioned kind 1. Focused tests now pass. Resolving test lint comments and float marker comparison before gate.
Gate passed Rust clippy and lint-standard checks; C lint requested separate integer declarations. Corrected it and removed new replay indexing to follow the boundary row guardrail.
Second gate passed C lint and sanitizer smoke; workspace tests are running. Header generation check passes; checking replay counts and diff whitespace while gate proceeds.
New replay passed 4,646 rows across all nine exports in 0.37 s; 96 unrelated rows counted as skipped. Confirmed 42 numerical C functions and clean diff whitespace. Gate workspace tests continue.
Workspace tests and validation report passed; gate is compiling no_std host tests. Change totals remain within the 400-line limit, including worker notes.
Host no_std tests, documentation, microcontroller core build, generated header and C99 smoke (391 checks) passed. Gate is building the microcontroller C archive and remaining bindings.
Microcontroller C archive and static/shared examples passed; WebAssembly replay passed 3,484 rows. Go build/vet and formatter checks passed; remaining gate stages continue.
Gate stopped at Go staticcheck because its default cache is read-only in the sandbox. Rerunning with XDG_CACHE_HOME in /tmp; all code checks reached so far passed.
- 2026-12-04T05:50:02Z launcher: no commit for 60 s; 518 s elapsed. Files changed so far: capi/include/ricemath_sky.h, capi/src/lib.rs, capi/tests/replay.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-ae7e813bfb5a485c8fe781bb41cbbb40.md.
Temporary cache resolved the sandbox issue; Go staticcheck and golangci-lint report zero issues. Gate continues through Go tests and cross builds.
Go race tests and benchmarks passed. Cross-platform builds are running with the temporary writable cache; no further source changes needed.
Finished: full project gate exited 0 with GATE GREEN using XDG_CACHE_HOME=/tmp/sky-c-export-1-cache. All nine functions exported; none skipped; header, bit/error/null tests, 4,646-row replay, C smoke and docs complete. Launcher owns commits.
