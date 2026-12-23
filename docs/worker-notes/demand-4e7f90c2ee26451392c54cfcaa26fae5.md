I will resolve the retained lint and type-check findings in the existing plain-call implementation.
I will preserve the pinned API data, library behavior, and task acceptance criteria.
I will run focused checks first, then the declared project gate and record its result.
The lint baseline check and three active plain-API tests pass; importing the public mpf alias did not fix Pyright, so I am using the underlying class only for annotations while keeping runtime constructors unchanged.
The first full gate hit a lint regression while annotations were being edited. The public and base mpmath types lack usable static arithmetic declarations; I added a small structural arithmetic protocol and will rerun the gate after static checks pass.
The focused plain-API and lint-regression tests pass. I completed the structural protocol and the nonempty polynomial-sum annotation; the full gate is running again with no further calculation changes planned.
Pyright reports zero errors and Ruff passes without exceptions. The gate has passed the core Rust suite and is checking bindings. The uncertainty page is absent on this head; I preserve that deletion as instructed and keep this repair to the reported type errors.
The generator runs successfully and an in-memory comparison confirms identical seam output with the added type declarations removed. The gate passed standard-mode Rust tests, C and wasm tests, doctests, and validation-report replay; no_std checks are running.
The no_std suite, C smoke and independent-oracle checks, COBOL replay, and Java header/error/callback/thread checks pass. The full gate is still progressing through the remaining language bindings.
The gate reached wasm README package tests and failed because npm's default home cache is read-only. I will rerun with npm_config_cache under the writable temporary directory; this needs no repository or service configuration change.
The final gate rerun uses a temporary npm cache and has passed fixture, page, API-documentation, Rust formatting, Clippy, and baseline checks again. No new code or fixture changes were needed.
The rerun remains green through the repeated Rust suites. I am waiting for the final binding and packaging checks with the writable npm cache.
The writable npm cache fixed the wasm README tests. The next environmental blocker is Staticcheck's home cache; I will set XDG_CACHE_HOME and GOLANGCI_LINT_CACHE to writable temporary paths and rerun the unchanged full gate.
The gate is running with all identified tool caches in temporary storage. The code repair remains limited to static typing in the seam generator; no library source or pinned data changed.
The final rerun passed all standard-mode checks and moved through no_std verification. I am retaining the same repaired source while the remaining gate checks complete.
The temporary cache settings resolved both environmental failures. Go Staticcheck and golangci-lint report zero issues; Rust/no_std, C, COBOL, Java, and WebAssembly checks pass. The gate is checking the remaining bindings.
- 2026-12-23T10:23:45Z launcher: no commit for 60 s; 667 s elapsed. Files changed so far: docs/worker-notes/demand-4e7f90c2ee26451392c54cfcaa26fae5.md, tests/plain_api_unchanged.rs, tests/sverif.rs, tools/oracle/uncertainty_seams.py.
Go race tests and cross builds passed, and Python lint/format checks passed. The full Python binding suite is progressing without failures; I am waiting for the remaining gate steps.
Python completed with 4457 passed and 6 skipped; wheel tests passed 11 and PyO3 tests passed 83 with 1 skipped. Perl syntax, documentation, and lint checks passed, and its test suite is running.
Perl passed 763 repository tests and 543 distribution tests. The gate advanced through R replay and MATLAB generation, style, lint, and gateway checks; Octave replay is running.
MATLAB/Octave replay passed 13094 rows across 53 functions with zero differences. Excel passed all 26 tests, lint, metadata, and build checks. The gate is now on the XLL cross-build and lint checks.
Completed: the full tools/gate.sh run exited 0 with last line GATE GREEN using temporary writable npm/XDG/Go lint caches. Pyright reports 0 errors, Ruff and focused tests pass, and seam output is unchanged by the type declarations. XLL finished 498 checks with 0 failures.
