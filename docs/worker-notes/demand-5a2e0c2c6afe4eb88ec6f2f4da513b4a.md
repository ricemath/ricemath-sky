Inspect existing batch APIs and their Rust, C, and Python tests.
Add only missing batch behavior and per-function SIMD decisions.
Run focused checks only; the factory runs the full gate.
Tests written before implementation; selected five scalar-output table calls and documented SIMD decisions.
Rust bitwise tests pass for all required lengths and errors. C boundary and Python buffer adapter written; checking generation and lint next.
C library builds and clippy passes. Added Python buffer regression script, bibliography entries, and number-form exclusions for the f64 batch contract.
- 2027-01-01T03:06:33Z launcher: no commit for 60 s; 365 s elapsed. Files changed so far: CHANGELOG.d/batch.md, capi/include/ricemath_sky_batch.h, capi/src/batch.rs, capi/src/lib.rs, docs/benchmarks.md, docs/bibliography/functions.d/batch.toml, docs/methods/batch.md, docs/number-forms.tsv, docs/number-forms/batch.tsv, docs/worker-notes/demand-5a2e0c2c6afe4eb88ec6f2f4da513b4a.md, python/pyo3/src/keep.rs, python/pyrmathsky/__init__.py.
Python buffer checks pass. Added C ABI regression tests and scoped gate step; documenting other language scalar interfaces explicitly for coverage.
Coverage check requires batch APIs in 12 additional language interfaces. Restored coverage rules unchanged; preparing an owner scope choice after focused checks.
Focused scalar regression tests: 27 passed. C and Python buffer checks pass; no_std checks pass. Normal language coverage still requires owner scope decision.
Bibliography and number-form regression tests pass. Fixed two Python line-length faults found by spec-checker regression tests; rerunning those checks.
New test now uses the repository test filename convention so existing test lint rules apply; no lint exception added.
The gate also uses isolated Python lint. Replaced assertions with explicit failures and made the test directory a package; existing lint policy remains unchanged.
Final: five Rust/C/Python batch calls and SIMD decision page are written. Core tests (27), no_std batch tests (2), bibliography/number-form tests (4), spec/lint regressions (5), C sanitizer check, Python buffers, and workspace clippy pass. Full gate was not run as instructed. Normal language coverage reports 60 absent batch bindings across 12 languages; no coverage or lint exception was retained. Owner choice recorded in NEEDS_OWNER.json.
