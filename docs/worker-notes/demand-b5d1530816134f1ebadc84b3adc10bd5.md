Continue the existing batch implementation and resolve the retained review findings.
Read repository rules and inspect the C batch tests and validation-report coverage.
Use focused tests and affected gate checks; the full gate is reserved for factory verification.
Preserve scalar bit equivalence, the public API, and the existing language gap policy.
Initial focused Rust tests passed: all seven api_names checks and both batch bit/error tests. Retained C fixes are present; checking C lint, buffer bindings, and Python lint before deciding whether any source fix remains.
C batch execution, GCC analysis, clang-tidy, cppcheck, Python buffer tests, Ruff, and focused Refurb passed. No source change is needed for the retained findings. mw-test auto-selection added unrelated Python paths to Cargo; retrying with --full and the two named Rust test files.
Final: mw-test --full tests/batch.rs tests/api_names.rs passed all nine tests; no_std batch tests and focused core/C Clippy passed. Expanded Refurb and Ruff checks passed, as did specs, bibliography, header generation, and language coverage. Existing source already resolves the findings; only this required worker record changed. Full gate was not run, as instructed, and remains factory verification.
